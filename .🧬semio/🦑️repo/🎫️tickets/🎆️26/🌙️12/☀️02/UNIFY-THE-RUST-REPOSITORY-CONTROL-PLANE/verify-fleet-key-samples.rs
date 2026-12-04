#[path = "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚢️fleet-status/📝️worker-report/🦀️.rs"]
mod report;

fn main() {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if let [flag,section,workspace,time] = args.as_slice() {
        if flag=="--read-fleet" {
            if section=="key-samples" {
                std::process::exit(report::run_key_samples(semio_framework_hash::sha256_hex));
            }
            if section=="worker-report" {
                std::process::exit(report::run(&workspace.to_string_lossy(),time.to_string_lossy().parse().unwrap()));
            }
        }
    }
    let Some(worker) = std::env::var_os("SEMIO_TEST_FLEET_COLLECTION_WORKER") else { std::process::exit(2); };
    let mut command = std::process::Command::new(worker);
    command.args(&args);
    #[cfg(unix)] {
        use std::os::unix::process::CommandExt;
        eprintln!("{}",command.exec());
        std::process::exit(1);
    }
    #[cfg(not(unix))]
    std::process::exit(command.status().ok().and_then(|status|status.code()).unwrap_or(1));
}
