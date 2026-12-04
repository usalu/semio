//! 🧪️ Hosts the installed catalogue worker protocol for independent storage interoperability tests.
fn main() {
    let code = std::env::args_os().nth(1).and_then(|arg| semio_framework_repo_graph_generation_reader::worker::try_run(&arg,&||false)).unwrap_or(2);
    std::process::exit(code);
}
