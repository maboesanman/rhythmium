use cef_rust::{functions::cef_execute_process::execute_process, structs::main_args::MainArgs};

fn main() -> std::process::ExitCode {
    #[cfg(target_os = "macos")]
    cef_rust::functions::cef_load_library_mac::cef_load_library_mac_framework_from_helper();

    execute_process(&MainArgs::from_env())
}
