
pub fn cef_load_library_mac_framework_from_app() {
    #[cfg(feature = "bundled")]
    try_start_subprocess_from_rel_cef_framework_path("../Frameworks");
    #[cfg(not(feature = "bundled"))]
    try_start_subprocess_from_rel_cef_framework_path("../../build/lib/Frameworks");
}


pub fn cef_load_library_mac_framework_from_helper() {
    try_start_subprocess_from_rel_cef_framework_path("../../..");
}


fn cef_load_library_mac_framework(rel_cef_framework_path: &str) {
    let exec_dir = std::env::current_exe().unwrap();
    let parent_dir = exec_dir.parent().unwrap();
    let rel_chromium_framework_path =
        "Chromium Embedded Framework.framework/Chromium Embedded Framework";

    let path = parent_dir
        .join(rel_cef_framework_path)
        .join(rel_chromium_framework_path);

    let arg = std::ffi::CString::new(path.to_str().unwrap()).unwrap();
    let result = unsafe { cef_sys::cef_wrapper_sys::cef_load_library(arg.as_ptr()) };

    if result == 0 {
        panic!("Failed to load the CEF framework");
    }
}
