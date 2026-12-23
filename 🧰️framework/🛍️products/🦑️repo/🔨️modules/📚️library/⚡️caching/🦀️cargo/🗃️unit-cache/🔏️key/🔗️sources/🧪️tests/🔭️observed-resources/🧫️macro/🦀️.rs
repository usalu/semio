//! 🧫️ The smallest proc-macro that reads one resource through the recorder, as the framework derives do.
#![feature(proc_macro_tracked_path, proc_macro_tracked_env)]
extern crate proc_macro;

use semio_framework_native_build_compiler_resources as compiler_resources;

/// 📏️ Expands to the byte length of `resource.txt` beside the caller's manifest.
#[proc_macro]
pub fn resource_length(_input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    compiler_resources::with_compiler_resources_v1(file!(), ".", proc_macro::Span::call_site().local_file(), proc_macro::tracked::env_var("SEMIO_COMPILER_RESOURCE_ROOT").ok(), |path| proc_macro::tracked::path(path), || {
        let manifest = std::env::var("CARGO_MANIFEST_DIR").expect("caller manifest directory");
        compiler_resources::read(std::path::Path::new(&manifest).join("resource.txt")).expect("resource").len().to_string().parse().expect("literal")
    })
}
