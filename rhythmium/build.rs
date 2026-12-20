fn main() {

    #[cfg(target_os = "linux")]
    {
        // set up cmake build
        println!("cargo:rerun-if-changed=wrapper.h");
        println!("cargo:rerun-if-changed=../cmake/CEFVersion.cmake");

        // if bundled, look for archives next to the binary
        #[cfg(feature = "bundled")]
        println!("cargo:rustc-link-arg=-Wl,-rpath,$ORIGIN");

        // if bundled, look for archives in the build folders
        #[cfg(not(feature = "bundled"))]
        println!(
            "cargo:rustc-link-arg=-Wl,-rpath,{}",
            std::env::current_dir().unwrap().join(format!(
            "../build/lib/rhythmium_partial_bundle"
            )).to_string_lossy()
        );
    }
}
