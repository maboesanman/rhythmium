use cef_sys::cef_capi_sys::cef_execute_process;

use crate::structs::main_args::MainArgs;

pub fn execute_process(args: MainArgs) -> i32 {
    let args = args.into();
    unsafe {
        cef_execute_process(
            &args as *const _,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
        )
    }
}
