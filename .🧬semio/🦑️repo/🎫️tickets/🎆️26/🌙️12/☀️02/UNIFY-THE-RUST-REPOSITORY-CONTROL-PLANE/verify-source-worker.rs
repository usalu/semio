fn main() {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    std::process::exit(semio_framework_repo_source_inventory::try_run(&args, &|| false).unwrap_or(2));
}
