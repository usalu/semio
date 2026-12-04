//! 🧪️ Focused launcher for the new native report and the verified observation worker.

#[path = "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚢️fleet-status/📝️worker-report/🦀️.rs"]
mod report;

fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if let [flag,section,workspace,time] = args.as_slice() {
        if flag=="--read-fleet" && section=="worker-report" {
            let Ok(now) = time.parse::<u64>() else { std::process::exit(2) };
            std::process::exit(report::run(workspace,now));
        }
    }
    let worker = std::env::var_os("SEMIO_TEST_FLEET_COLLECTION_WORKER").expect("verified fixture worker");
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
