//! 🧪️ Focused transport for the existing worker source when the full CLI cannot run a build.

use semio_framework_repo_dashboard_fleet::{readiness,store};
use std::io::{self,Write};
use std::path::PathBuf;
use std::time::{Duration,Instant};

#[path = "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🩺️workers/🦀️.rs"]
mod workers;

fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let [flag,section,root,time, options @ ..] = args.as_slice() else { std::process::exit(2) };
    if flag != "--read-fleet" || section != "workers" { std::process::exit(2); }
    let Ok(now) = time.parse::<u64>() else { std::process::exit(2) };
    let (details, options) = match options { [flag,rest @ ..] if flag == "--details" => (true,rest), _ => (false,options) };
    let origin = match options { [] => None, [origin] => Some(origin.clone()), _ => std::process::exit(2) };
    let schema: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚢️fleet-status/🧬️schema/🔣️.json")).unwrap();
    let policy = &schema["definitions"]["Policy"]["const"]["readers"];
    let timeout = Duration::from_millis(policy["timeoutMilliseconds"].as_u64().unwrap());
    let root = PathBuf::from(root);
    let base = root.join("v1/origins");
    let enrich = details.then(|| (root, workers::EnrichmentPolicy {
        maximum_bytes: policy["maximumMemoryRecordBytes"].as_u64().unwrap(),
        mapping_fresh_seconds: policy["mappingFreshSeconds"].as_u64().unwrap(),
        deadline: Instant::now()+timeout,
    }));
    let (send, receive) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        std::thread::sleep(timeout);
        std::process::exit(124);
    });
    std::thread::spawn(move || workers::collect(base,now,origin,enrich,send));
    let mut output = io::stdout().lock();
    for frame in receive {
        if writeln!(output,"{frame}").and_then(|_| output.flush()).is_err() { std::process::exit(1); }
        if frame["type"]=="complete" { std::process::exit(if frame["complete"]==true { 0 } else { 1 }); }
    }
    std::process::exit(1);
}
