use cef_rust::{
    functions::{
        cef_execute_process::execute_process,
        try_start_subprocess,
    },
    structs::main_args::MainArgs,
};

fn main() -> std::process::ExitCode {
    #[cfg(target_os = "macos")]
    return inner();

    #[cfg(not(target_os = "macos"))]
    panic!("This helper program can only be built for macOS.");
}

#[cfg(target_os = "macos")]
fn inner() -> std::process::ExitCode {
    try_start_subprocess::try_start_subprocess_from_rel_cef_framework_path("../../..");
    let exit_code = execute_process(MainArgs::from_env());
    if exit_code >= 0 {
        std::process::ExitCode::from(exit_code as u8)
    } else {
        std::process::ExitCode::SUCCESS
    }
}
