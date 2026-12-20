use std::ffi::CStr;

use cef_sys::{
    CEF_API_HASH_PLATFORM, CEF_API_VERSION_VALUE, cef_capi_sys::{cef_api_hash, cef_initialize, cef_main_args_t},
};

use crate::{
    rust_to_c::app::App,
    structs::{main_args::MainArgs, settings::Settings},
    util::cef_arc::CefArc,
};

pub fn initialize<F>(main_args: &MainArgs, settings: Settings, app_factory: F) -> Result<(), i32>
where
    F: FnOnce() -> CefArc<App>,
{
    unsafe {
        let library_hash_ptr = cef_api_hash(CEF_API_VERSION_VALUE, 0);
        if library_hash_ptr.is_null() {
            panic!(
                "CEF library does not support API version {} (or the API version was already configured)",
                CEF_API_VERSION_VALUE
            );
        }
        let library_hash = CStr::from_ptr(library_hash_ptr).to_str().unwrap_or("");
        assert_eq!(
            library_hash,
            CEF_API_HASH_PLATFORM,
            "CEF binary hash mismatch: built against API version {} but library returned a different hash",
            CEF_API_VERSION_VALUE,
        );
    }

    #[cfg(target_os = "macos")]
    super::cef_load_library_mac::cef_load_library_mac_framework_from_app();

    let main_args: cef_main_args_t = main_args.into();

    unsafe {
        cef_initialize(
            &main_args,
            &settings.into(),
            app_factory().into_raw().cast(),
            std::ptr::null_mut(),
        );
    }
    Ok(())
}

pub fn initialize_from_env<F>(settings: Settings, app_factory: F) -> Result<(), i32>
where
    F: FnOnce() -> CefArc<App>,
{
    let main_args = MainArgs::from_env();
    initialize(&main_args, settings, app_factory)
}
