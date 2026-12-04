//! 🧪️ Runs the shipped dependency ownership worker with no other frontend components.

fn main() {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    std::process::exit(semio_framework_repo_dependency_ownership::worker::try_run(&args, &|| false).unwrap_or(2));
}
