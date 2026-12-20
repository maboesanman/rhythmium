fn main() {
    // set up cmake build
    println!("cargo:rerun-if-changed=CMakeLists.txt");
    println!("cargo:rerun-if-changed=wrapper.h");
    println!("cargo:rerun-if-changed=../cmake/CEFVersion.cmake");

    #[cfg(target_os = "linux")]
    {
        println!("cargo:rustc-link-lib=dylib=cef");
        println!("cargo:rustc-link-arg=-Wl,-rpath,$ORIGIN");
    }
}
