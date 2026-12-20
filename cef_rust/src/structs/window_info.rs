use cef_sys::cef_capi_sys::{cef_runtime_style_t_CEF_RUNTIME_STYLE_ALLOY, cef_window_info_t};
use widestring::U16Str;

use crate::util::{wrap::{wrap_arg_optional_str, wrap_boolean}};

use super::geometry::Rect;

pub struct WindowInfo<'a> {
    pub window_name: Option<&'a U16Str>,
    pub bounds: Rect,
    pub hidden: bool,
    pub windowless_rendering_enabled: bool,
    pub external_begin_frame_enabled: bool,
    // TODO:
    // parent_view (platform specific)
    // view (platform specific)
    // shared_texture_enabled (windows only)
}

impl<'a> From<WindowInfo<'a>> for cef_window_info_t {
    fn from(val: WindowInfo) -> Self {
        cef_window_info_t {
            size: std::mem::size_of::<cef_window_info_t>(),
            window_name: wrap_arg_optional_str(val.window_name),
            bounds: val.bounds.into(),
            #[cfg(target_os = "linux")]
            parent_window: 0,
            windowless_rendering_enabled: wrap_boolean(val.windowless_rendering_enabled),
            shared_texture_enabled: wrap_boolean(false),
            external_begin_frame_enabled: wrap_boolean(val.external_begin_frame_enabled),
            #[cfg(target_os = "linux")]
            window: 0,
            runtime_style: cef_runtime_style_t_CEF_RUNTIME_STYLE_ALLOY,
            #[cfg(target_os = "macos")]
            hidden: wrap_boolean(val.hidden),
            #[cfg(target_os = "macos")]
            parent_view: core::ptr::null_mut(),
            #[cfg(target_os = "macos")]
            view: core::ptr::null_mut(),
        }
    }
}
