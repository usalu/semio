//! 🧪️ Runs the authored head observer with the public worker framing contract.
#![allow(dead_code)]

#[path = "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🌊️backlog/🦀️.rs"]
mod backlog;
pub(crate) use fleet::SCHEMA;

mod fleet {
    pub use semio_framework_repo_dashboard_fleet::store::read_parallel;
    use serde_json::Value;
    use std::{path::{Path, PathBuf}, sync::LazyLock};

    pub static SCHEMA: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚢️fleet-status/🧬️schema/🔣️.json")).unwrap());
    pub fn observation_directory(_: &Path, _: &Path, _: &str, _: usize) -> Option<PathBuf> { None }
}
pub(crate) use fleet::{observation_directory, read_parallel};

fn main() {
    use serde_json::json;
    use std::{io::{self,Write}, path::PathBuf, sync::mpsc, time::Duration};
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let [flag,section,store,_] = args.as_slice() else { std::process::exit(2) };
    if flag != "--read-fleet" || section != "replica-heads" { std::process::exit(2); }
    let root = PathBuf::from(store);
    let (send, receive) = mpsc::channel();
    let duration = Duration::from_millis(SCHEMA["definitions"]["Policy"]["const"]["readers"]["timeoutMilliseconds"].as_u64().unwrap());
    std::thread::spawn(move || {
        std::thread::sleep(duration);
        std::process::exit(124)
    });
    std::thread::spawn(move || {
        let complete = match backlog::lag::read_published_heads(root,io::stdin().lock()) {
            Ok(frame) => send.send(frame).is_ok(),
            Err(_) => false,
        };
        let _ = send.send(json!({"type":"complete","complete":complete}));
    });
    let mut output = io::stdout().lock();
    for frame in receive {
        writeln!(output,"{frame}").and_then(|_| output.flush()).unwrap();
        if frame["type"]=="complete" { std::process::exit(if frame["complete"]==true { 0 } else { 1 }); }
    }
    std::process::exit(1)
}
