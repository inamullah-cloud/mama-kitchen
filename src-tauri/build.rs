fn main() {
    let target = |key: &str| std::env::var(key).unwrap_or_default();
    let mut attributes = tauri_build::Attributes::new();

    // Tauri adds the Windows manifest to the app only, so test programs crash
    // on start. Adding it through the linker covers both.
    if target("CARGO_CFG_TARGET_OS") == "windows" && target("CARGO_CFG_TARGET_ENV") == "msvc" {
        attributes = attributes.windows_attributes(
            tauri_build::WindowsAttributes::new_without_app_manifest(),
        );
        let manifest = std::env::current_dir()
            .expect("no current directory")
            .join("windows/app.manifest");
        println!("cargo:rerun-if-changed={}", manifest.display());
        println!("cargo:rustc-link-arg=/MANIFEST:EMBED");
        println!("cargo:rustc-link-arg=/MANIFESTINPUT:{}", manifest.display());
    }

    tauri_build::try_build(attributes).expect("failed to run the Tauri build script");
}
