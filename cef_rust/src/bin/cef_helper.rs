use cef_rust::{
    functions::cef_execute_process::execute_process, structs::main_args::MainArgs,
};

fn main() -> std::process::ExitCode {
    execute_process(&MainArgs::from_env())
}
