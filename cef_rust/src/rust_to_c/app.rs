use std::{borrow::Borrow, cell::UnsafeCell};

use cef_sys::cef_capi_sys::{
    cef_app_t, cef_browser_process_handler_t, cef_command_line_t,
    cef_string_t,
};
use widestring::U16Str;

use crate::{
    c_to_rust::command_line::CommandLine,
    util::{
        cef_arc::{CefArc, CefArcFromRust, base_arc_vtable},
        rust_new_type::cef_refcounted_newtype,
        wrap::wrap_callback_arg_str,
    },
};

use super::browser_process_handler::BrowserProcessHandler;

cef_refcounted_newtype!(App, cef_app_t);

impl Borrow<App> for CefArc<App> {
    fn borrow(&self) -> &App {
        self.as_ref()
    }
}

impl App {
    pub fn new<C: AppConfig>(
        config: C,
        browser_process_state: C::BrowserProcessState,
        render_process_state: C::RenderProcessState,
    ) -> CefArc<Self> {
        let v_table = App(cef_app_t {
            base: base_arc_vtable::<cef_app_t, C>(),
            get_browser_process_handler: Some(C::get_browser_process_handler_raw),
            get_render_process_handler: None,
            get_resource_bundle_handler: None,
            on_before_command_line_processing: Some(C::on_before_command_line_processing_raw),
            on_register_custom_schemes: None,
        });

        let browser_process_state = UnsafeCell::new(browser_process_state);
        let render_process_state = UnsafeCell::new(render_process_state);

        CefArc::new(
            v_table,
            AppWrapper {
                shared: config,
                browser_process_state,
                render_process_state,
            },
        )
        .type_erase()
    }
}

#[allow(unused)]
struct AppWrapper<C: AppConfig> {
    shared: C,
    browser_process_state: UnsafeCell<C::BrowserProcessState>,
    render_process_state: UnsafeCell<C::RenderProcessState>,
}

pub trait AppConfig: Sized + Send + Sync {
    type BrowserProcessState: Send;
    type RenderProcessState: Send;

    fn get_browser_process_handler(
        &self,
        _browser_process_state: &Self::BrowserProcessState,
    ) -> Option<CefArc<BrowserProcessHandler>> {
        None
    }

    // fn get_render_process_handler(&self, render_process_state: &mut Self::RenderProcessState) -> Option<()> {
    //     None
    // }

    // fn get_resource_bundle_handler(&self) -> Option<()> {
    //     None
    // }

    fn on_before_command_line_processing(
        &self,
        _process_type: Option<&U16Str>,
        _command_line: &mut CommandLine,
    ) {
    }

    // fn on_register_custom_schemes(&self, process_state: CustomSchemeProcessState<Self>, registrar: ()) {

    // }
}

pub enum CustomSchemeProcessState<'a, C: AppConfig> {
    Browser(&'a mut C::BrowserProcessState),
    Render(&'a mut C::RenderProcessState),
    Other,
}

pub(crate) trait AppConfigExt: AppConfig {
    unsafe extern "C" fn get_browser_process_handler_raw(
        ptr: *mut cef_app_t,
    ) -> *mut cef_browser_process_handler_t {
        unsafe {
            let rust_impl_ptr =
                CefArcFromRust::<App, AppWrapper<Self>>::get_rust_impl_from_ptr(ptr.cast());
            let rust_impl = &*rust_impl_ptr;

            let browser_process_state = &*(rust_impl.browser_process_state.get() as *const _);

            let handler = rust_impl
                .shared
                .get_browser_process_handler(browser_process_state);

            match handler {
                Some(handler) => handler.into_raw().cast(),
                None => std::ptr::null_mut(),
            }
        }
    }

    unsafe extern "C" fn on_before_command_line_processing_raw(
        ptr: *mut cef_app_t,
        process_type: *const cef_string_t,
        command_line: *mut cef_command_line_t,
    ) {
        unsafe {
            let rust_impl_ptr =
                CefArcFromRust::<App, AppWrapper<Self>>::get_rust_impl_from_ptr(ptr.cast());
            let rust_impl = &*rust_impl_ptr;
            let command_line = command_line.cast::<CommandLine>();
            let command_line_mut = command_line.as_mut().unwrap();

            rust_impl.shared.on_before_command_line_processing(
                wrap_callback_arg_str(process_type),
                command_line_mut,
            );

            let _ = command_line_mut;
            let _ = CefArc::from_raw(command_line);
        }
    }
}

impl<T: AppConfig> AppConfigExt for T {}
