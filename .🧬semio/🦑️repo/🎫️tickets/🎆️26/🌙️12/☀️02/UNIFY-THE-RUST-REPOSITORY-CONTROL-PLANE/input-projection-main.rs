//! 🧪️ Drives the production projection worker separately from the launcher build.
fn main() {
    let arguments = std::env::args_os().skip(1).collect::<Vec<_>>();
    let exit = semio_framework_repo_library_build_graph::worker::try_run(&arguments, &|| false).unwrap_or(2);
    std::process::exit(exit);
}
