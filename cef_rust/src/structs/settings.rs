use cef_sys::cef_capi_sys::cef_settings_t;
use widestring::U16Str;

#[cfg(not(target_os = "macos"))]
use crate::util::cef_string::CefString;
use crate::{
    enums::{log_item::LogItems, log_severity::LogSeverity}, util::wrap::{wrap_arg_optional_str, wrap_boolean},
};

#[derive(Default, Debug, Clone, PartialEq, Eq)]
pub struct Settings<'a> {
    pub accept_languages: Option<&'a U16Str>,
    pub background_color: u32,
    pub browser_subprocess_path: Option<&'a U16Str>,
    pub cache_path: Option<&'a U16Str>,
    #[cfg(target_os = "windows")]
    pub chrome_app_icon_id: Option<usize>,
    pub chrome_policy_id: Option<&'a U16Str>,
    pub command_line_args_disabled: bool,
    pub cookieable_schemes_exclude_defaults: bool,
    pub cookieable_schemes: Option<&'a U16Str>,
    pub external_message_pump: bool,
    #[cfg(target_os = "macos")]
    pub framework_dir_path: Option<&'a U16Str>,
    pub javascript_flags: Option<&'a U16Str>,
    pub locale: Option<&'a U16Str>,
    #[cfg(not(target_os = "macos"))]
    pub locales_dir_path: Option<&'a U16Str>,
    pub log_file: Option<&'a U16Str>,
    pub log_items: LogItems,
    pub log_severity: LogSeverity,
    #[cfg(target_os = "macos")]
    pub main_bundle_path: Option<&'a U16Str>,
    #[cfg(any(target_os = "windows", target_os = "linux"))]
    pub multi_threaded_message_loop: bool,
    // no_sandbox: bool,
    pub persist_session_cookies: bool,
    pub remote_debugging_port: Option<u16>,
    pub resources_dir_path: Option<&'a U16Str>,
    pub root_cache_path: Option<&'a U16Str>,
    pub uncaught_exception_stack_size: Option<u16>,
    pub user_agent: Option<&'a U16Str>,
    pub user_agent_product: Option<&'a U16Str>,
    pub windowless_rendering_enabled: bool,
}

impl<'a> From<Settings<'a>> for cef_settings_t {
    fn from(value: Settings) -> Self {
        cef_settings_t {
            size: std::mem::size_of::<cef_settings_t>(),
            accept_language_list: wrap_arg_optional_str(value.accept_languages),
            background_color: value.background_color,
            browser_subprocess_path: wrap_arg_optional_str(value.browser_subprocess_path),
            cache_path: wrap_arg_optional_str(value.cache_path),
            #[cfg(target_os = "windows")]
            chrome_app_icon_id: value.chrome_app_icon_id,
            #[cfg(not(target_os = "windows"))]
            chrome_app_icon_id: 0,
            chrome_policy_id: wrap_arg_optional_str(value.chrome_policy_id),
            command_line_args_disabled: wrap_boolean(value.command_line_args_disabled),
            cookieable_schemes_exclude_defaults: wrap_boolean(
                value.cookieable_schemes_exclude_defaults,
            ),
            cookieable_schemes_list: wrap_arg_optional_str(value.cookieable_schemes),
            external_message_pump: wrap_boolean(value.external_message_pump),
            #[cfg(target_os = "macos")]
            framework_dir_path: wrap_arg_optional_str(value.framework_dir_path),
            #[cfg(not(target_os = "macos"))]
            framework_dir_path: CefString::EMPTY,
            javascript_flags: wrap_arg_optional_str(value.javascript_flags),
            locale: wrap_arg_optional_str(value.locale),

            #[cfg(target_os = "macos")]
            locales_dir_path: str_into_cef_string_utf16(""),
            #[cfg(not(target_os = "macos"))]
            locales_dir_path: wrap_arg_optional_str(value.locales_dir_path),
            log_file: wrap_arg_optional_str(value.log_file),
            log_items: value.log_items.into(),
            log_severity: value.log_severity.into(),
            #[cfg(target_os = "macos")]
            main_bundle_path: wrap_arg_optional_str(value.main_bundle_path),
            #[cfg(not(target_os = "macos"))]
            main_bundle_path: CefString::EMPTY,
            #[cfg(any(target_os = "windows", target_os = "linux"))]
            multi_threaded_message_loop: wrap_boolean(value.multi_threaded_message_loop),
            #[cfg(not(any(target_os = "windows", target_os = "linux")))]
            multi_threaded_message_loop: 0,
            #[cfg(feature = "sandbox")]
            no_sandbox: 0,
            #[cfg(not(feature = "sandbox"))]
            no_sandbox: 1,
            disable_signal_handlers: 0,
            use_views_default_popup: 0,
            persist_session_cookies: wrap_boolean(value.persist_session_cookies),
            remote_debugging_port: value.remote_debugging_port.unwrap_or(0) as i32,
            resources_dir_path: wrap_arg_optional_str(value.resources_dir_path),
            root_cache_path: wrap_arg_optional_str(value.root_cache_path),
            uncaught_exception_stack_size: value.uncaught_exception_stack_size.unwrap_or(0) as i32,
            user_agent_product: wrap_arg_optional_str(value.user_agent_product),
            user_agent: wrap_arg_optional_str(value.user_agent),
            windowless_rendering_enabled: wrap_boolean(value.windowless_rendering_enabled),
        }
    }
}
