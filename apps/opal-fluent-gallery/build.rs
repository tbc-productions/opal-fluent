//! Compiles the gallery's window, with the shared Fluent controls as the
//! `opal-fluent` library. Debug builds (the tests' included) keep Slint's
//! debug information, so tests can find controls by accessible label.

fn main() {
    let debug = std::env::var("PROFILE").is_ok_and(|profile| profile == "debug");
    let config = slint_build::CompilerConfiguration::new()
        .with_library_paths(opal_fluent::library_paths())
        .with_debug_info(debug);
    slint_build::compile_with_config("ui/gallery.slint", config)
        .expect("the gallery's Slint files should compile");
}
