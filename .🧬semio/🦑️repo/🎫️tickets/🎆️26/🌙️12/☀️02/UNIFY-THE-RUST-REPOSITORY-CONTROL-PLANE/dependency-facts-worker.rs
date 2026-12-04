//! 🧪️ Runs the exact optimized dependency observer without relinking the whole frontend.

fn main() {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    std::process::exit(semio_framework_repo_dependency_facts::try_run(&args, &|| false).unwrap_or(2));
}
