use std::path::PathBuf;

use parking_lot::Mutex;
use cef_rust::{
    c_to_rust::command_line::CommandLine,
    enums::log_severity::LogSeverity,
    rust_to_c::{
        app::{App, AppConfig},
        browser_process_handler::{BrowserProcessHandler, BrowserProcessHandlerConfig},
    },
    structs::settings::Settings,
    util::cef_arc::CefArc,
};
use widestring::{U16Str, U16String, u16str};
use winit::event_loop::EventLoopProxy;

use crate::RhythmiumEvent;

pub struct RhythmiumCefApp {
    browser_process_handler: CefArc<BrowserProcessHandler>,
}

impl RhythmiumCefApp {
    pub fn new(event_loop_proxy: EventLoopProxy<RhythmiumEvent>) -> CefArc<App> {
        App::new(
            Self {
                browser_process_handler: BrowserProcessHandler::new(
                    RhythmiumCefBrowserProcessHandler {
                        event_loop_proxy: Mutex::new(event_loop_proxy),
                    },
                    (),
                ),
            },
            (),
            (),
        )
    }
}

impl AppConfig for RhythmiumCefApp {
    type BrowserProcessState = ();
    type RenderProcessState = ();

    fn on_before_command_line_processing(
        &self,
        process_type: Option<&U16Str>,
        command_line: &mut CommandLine,
    ) {
        if process_type.is_none() {
            #[cfg(target_os = "macos")]
            command_line.append_switch(u16str!("use-mock-keychain"));
            command_line.append_switch_with_value(u16str!("autoplay-policy"), u16str!("no-user-gesture-required"));
        }
    }

    fn get_browser_process_handler(
        &self,
        _browser_process_state: &Self::BrowserProcessState,
    ) -> Option<CefArc<BrowserProcessHandler>> {
        Some(self.browser_process_handler.clone())
    }
}

#[derive(Debug)]
pub struct Paths {
    root_cache_path: U16String,
    #[cfg(all(target_os = "macos", not(feature = "bundled")))]
    framework_dir_path: U16String,
    #[cfg(all(target_os = "macos", not(feature = "bundled")))]
    main_bundle_path: U16String,
    #[cfg(all(not(target_os = "macos"), not(feature = "bundled")))]
    resources_dir_path: U16String,
    #[cfg(all(not(target_os = "macos"), not(feature = "bundled")))]
    locales_dir_path: U16String,
}

impl Paths {
    pub fn new() -> std::io::Result<Self> {
        #[cfg(not(feature = "bundled"))]
        let exec_dir = std::env::current_exe().unwrap();
        #[cfg(not(feature = "bundled"))]
        let parent_dir = exec_dir.parent().unwrap();

        fn resolve(path: PathBuf) -> std::io::Result<U16String> {
            let path = path.canonicalize()?;
            Ok(U16String::from_os_str(path.as_os_str()))
        }

        let cef_dist_dir_path = parent_dir.join(format!("../../third_party/cef/cef_binary_{}_{}/", cef_rust::CEF_VERSION, cef_rust::CEF_PLATFORM));

        Ok(Self {
            root_cache_path: resolve(parent_dir.join("../../cache_root"))?,
            #[cfg(all(target_os = "macos", not(feature = "bundled")))]
            framework_dir_path:  resolve(parent_dir.join("../../build/lib/Frameworks/Chromium Embedded Framework.framework"))?,
            #[cfg(all(target_os = "macos", not(feature = "bundled")))]
            main_bundle_path:  resolve(parent_dir.join("../../build/lib/rhythmium_partial_bundle.app"))?,
            #[cfg(all(not(target_os = "macos"), not(feature = "bundled")))]
            resources_dir_path: resolve(cef_dist_dir_path.join("Resources"))?,
            #[cfg(all(not(target_os = "macos"), not(feature = "bundled")))]
            locales_dir_path: resolve(cef_dist_dir_path.join("Resources/locales"))?,
        })
    }
}

pub fn get_settings(paths: &Paths) -> Settings<'_> {
    Settings {
        windowless_rendering_enabled: true,
        external_message_pump: true,
        log_severity: LogSeverity::Debug,
        // chrome_runtime: true,
        #[cfg(not(feature = "bundled"))]
        root_cache_path: Some(&paths.root_cache_path),
        #[cfg(all(target_os = "macos", not(feature = "bundled")))]
        framework_dir_path: Some(&paths.framework_dir_path),
        #[cfg(all(target_os = "macos", not(feature = "bundled")))]
        main_bundle_path: Some(&paths.main_bundle_path),
        #[cfg(all(not(target_os = "macos"), not(feature = "bundled")))]
        resources_dir_path: Some(&paths.resources_dir_path),
        #[cfg(all(not(target_os = "macos"), not(feature = "bundled")))]
        locales_dir_path: Some(&paths.locales_dir_path),
        ..Default::default()
    }
}

pub struct RhythmiumCefBrowserProcessHandler {
    event_loop_proxy: Mutex<EventLoopProxy<RhythmiumEvent>>,
}

impl BrowserProcessHandlerConfig for RhythmiumCefBrowserProcessHandler {
    type BrowserProcessState = ();

    fn on_schedule_message_pump_work(&self, delay_ms: u64) {
        match delay_ms {
            0 => self
                .event_loop_proxy
                .lock()
                .send_event(RhythmiumEvent::DoCefWorkNow),
            t => self
                .event_loop_proxy
                .lock()
                .send_event(RhythmiumEvent::DoCefWorkLater(t)),
        }
        .unwrap();
    }
}
