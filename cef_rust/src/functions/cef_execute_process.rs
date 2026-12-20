use cef_sys::cef_capi_sys::cef_execute_process;

use crate::structs::main_args::MainArgs;

pub fn execute_process(args: &MainArgs) -> std::process::ExitCode {
    let args = args.into();

    let exit_code = unsafe {
        cef_execute_process(
            &args as *const _,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
        )
    };

    if exit_code >= 0 {
        std::process::ExitCode::from(exit_code as u8)
    } else {
        std::process::ExitCode::SUCCESS
    }
}
