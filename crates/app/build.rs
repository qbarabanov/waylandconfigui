fn main() {
    // Translations (lang/<code>/LC_MESSAGES/waylandconfigui.po) are compiled into the binary.
    let config = slint_build::CompilerConfiguration::new().with_bundled_translations("lang");
    slint_build::compile_with_config("ui/main.slint", config)
        .expect("failed to compile the Slint UI");
    println!("cargo:rerun-if-changed=lang");
}
