fn main() {

    #[cfg(target_os = "linux")]
    {
        // set up cmake build
        println!("cargo:rerun-if-changed=wrapper.h");
        println!("cargo:rerun-if-changed=../cmake/CEFVersion.cmake");

        let CefVersionFile {
            version,
        } = read_cef_version_file();
        let platform = get_platform();

        let cef_dir = std::env::current_dir().unwrap().join(format!(
            "../third_party/cef/cef_binary_{version}_{platform}"
        ));

        let profile = std::env::var("PROFILE").unwrap();
        let cef_target_dir = if profile == "debug" {
            cef_dir.join("Debug")
        } else {
            cef_dir.join("Release")
        };

        println!(
            "cargo:rustc-link-arg=-Wl,-rpath,{}",
            cef_target_dir.display()
        );
    }
}

fn read_cef_version_file() -> CefVersionFile {
    let current_dir = std::env::current_dir().unwrap();
    let path = current_dir.join("../cmake/CEFVersion.cmake");
    let contents = std::fs::read_to_string(&path).unwrap();

    let re = regex::Regex::new(r#"set\(CEF_VERSION "([a-z0-9-\.\+]+)"\)"#).unwrap();
    let version = re
        .captures(&contents)
        .unwrap()
        .get(1)
        .unwrap()
        .as_str()
        .to_string();

    CefVersionFile {
        version,
    }
}

struct CefVersionFile {
    version: String,
}

fn get_platform() -> &'static str {
    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    let platform = "macosarm64";
    #[cfg(all(target_os = "macos", target_arch = "x86_64"))]
    let platform = "macosx64";
    #[cfg(all(target_os = "windows", target_arch = "x86_64"))]
    let platform = "windows64";
    #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
    let platform = "linux64";

    platform
}
