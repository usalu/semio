//! 🧭️ The runner of the private `--read-fleet` worker protocol of the native fleet status readers: it streams the bounded read-only projections the readers of this and of the other crates own, shared by the status command.
//!
//! @see ../🔌️context/🧭️native/🦀️.rs the light part the readers share

use semio_framework_repo_dashboard_fleet::workers;
use serde_json::{json, Value};
use std::fs;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

pub use context::native::*;
pub use replica::native::backlog;
pub use signals::native::{broken, rates, scheduler, sealed_drift};

/// 🔌️ Runs a private fleet observation task before CLI dispatch.
pub fn run_reader(args: &[std::ffi::OsString]) -> Option<i32> {
    if let Some(code) = semio_framework_repo_fleet_output::try_run(args) { return Some(code); }
    if let Some(code) = semio_framework_repo_dashboard_fleet::remote_arguments::try_run(args) { return Some(code); }
    if let Some(code) = semio_framework_repo_dashboard_fleet::remote_placement::try_run(args) { return Some(code); }
    if let Some(code) = semio_framework_repo_test_runner::direct_test_file::fleet_receipt::try_run(args) { return Some(code); }
    let [flag, section, store, now, options @ ..] = args else { return None };
    if flag != "--read-fleet" { return None; }
    let section = section.to_str()?;
    let Some(now) = now.to_str().and_then(|value| value.parse::<u64>().ok()) else { return Some(2) };
    if section == "replica-cut" { let root = PathBuf::from(store); return Some(if options.is_empty() { stream_reader(move |send| crate::replica_cut::collect(&root, now, send)) } else {2}); }
    if section == "worker-report" { return Some(if options.is_empty() { semio_framework_repo_fleet_worker_report::run(store.to_str()?, now) } else {2}); }
    if section == "key-samples" { return Some(if options.is_empty() { semio_framework_repo_fleet_worker_report::run_key_samples(semio_framework_hash::sha256_hex) } else {2}); }
    if section == "memory" {
        let [origin, local] = options else { return Some(2) };
        let selected = |value: &std::ffi::OsStr| value.to_str().filter(|value| !value.is_empty()).map(str::to_owned);
        let (root, origin, local) = (PathBuf::from(store), selected(origin), selected(local));
        let readers = &policy()["readers"];
        return Some(stream_reader(move |send| semio_framework_repo_fleet_worker_memory::collect(&root, now, origin, local, readers["maximumMemoryRecordBytes"].as_u64().unwrap(), std::time::Instant::now() + std::time::Duration::from_millis(readers["timeoutMilliseconds"].as_u64().unwrap()), send)));
    }
    let base = Path::new(store).join("v1").join("origins");
    if section == "workers" {
        let (heads, options) = match options {
            [flag, rest @ ..] if flag == "--published-heads" => (true, rest),
            _ => (false, options),
        };
        let Some((details, origin, origin_only)) = worker_options(options) else { return Some(2) };
        if heads && origin_only { return Some(2); }
        let enrich = details.then(|| {
            let readers = &policy()["readers"];
            (PathBuf::from(store), workers::EnrichmentPolicy { maximum_bytes: readers["maximumMemoryRecordBytes"].as_u64().unwrap(), mapping_fresh_seconds: readers["mappingFreshSeconds"].as_u64().unwrap(), deadline: std::time::Instant::now() + std::time::Duration::from_millis(readers["timeoutMilliseconds"].as_u64().unwrap()) })
        });
        let root = PathBuf::from(store);
        return Some(stream_reader(move |send| {
            if !heads { return workers::collect(base, now, origin, origin_only, enrich, send); }
            stream_with_published_heads(root, io::stdin(), &send, move |frames| {
                workers::collect(base, now, origin, origin_only, enrich, frames)
            })
        }));
    }
    if section == "backlog" {
        if !options.is_empty() { return Some(2); }
        let store = PathBuf::from(store);
        return Some(stream_reader(move |send| {
            let cache = (|| {
                let workspace = local_workspace()?;
                let env = |name: &str| std::env::var(name).ok();
                let file = machine_state::path(&workspace, [".cache", "f", "backlog-observation.json"], &env);
                let parent = fs::canonicalize(file.parent()?).ok()?;
                let store_dir = fs::canonicalize(store).ok()?;
                (!parent.starts_with(&store_dir)).then(|| (store_dir.join("v1").join("origins"),parent.join("backlog-observation.json")))
            })();
            let (base,cache_file) = cache.map_or_else(|| (base,None), |(base,file)| (base,Some(file)));
            replica::native::collect::backlog(base, now, cache_file, send)
        }));
    }
    if section == "replica-lag" {
        let (share, witness) = match options {
            [] => (false,false), [flag] if flag == "--attestations" => (true,false), [flag] if flag == "--witness" => (false,true),
            [share, witness] if share == "--attestations" && witness == "--witness" => (true,true), _ => return Some(2),
        };
        return Some(stream_reader(move |send| replica::native::collect::lag(base, share, witness.then(local_workspace).flatten(), send)));
    }
    if !options.is_empty() { return Some(2); }
    if section == "replica-views" {
        let store = PathBuf::from(store);
        return Some(stream_reader(move |send| collect_replica_views(store, io::stdin().lock(), send)));
    }
    if section == "replica-gaps" {
        return Some(stream_reader(move |send| replica::native::collect::gaps(base, io::stdin().lock(), send)));
    }
    if section == "replica-tail" {
        return Some(stream_reader(move |send| replica::native::collect::tail(&base, io::stdin().lock(), send)));
    }
    if section == "sealed" {
        let root = PathBuf::from(store);
        return Some(stream_reader(move |send| sealed_drift::collect(root, io::stdin().lock(), send, None)));
    }
    if section == "rates" {
        let store = PathBuf::from(store);
        return Some(stream_reader(move |send| rates::collect(store, now, local_workspace(), send)));
    }
    None
}

pub fn stream_with_published_heads(
    root: PathBuf,
    input: impl Read + Send,
    send: &std::sync::mpsc::Sender<Value>,
    workers: impl FnOnce(std::sync::mpsc::Sender<Value>) -> io::Result<()> + Send,
) -> io::Result<()> {
    std::thread::scope(|scope| {
        let heads = scope.spawn(|| send.send(replica::native::collect::published_heads(root, input)?).map_err(io::Error::other));
        let (frames, receive) = std::sync::mpsc::channel();
        let readiness = scope.spawn(|| workers(frames));
        let mut complete = false;
        for frame in receive {
            if frame["type"] == "complete" { complete = frame["complete"] == true; }
            else { send.send(frame).map_err(io::Error::other)?; }
        }
        let readiness_result = readiness.join().map_err(|_| io::Error::other("native readiness failed"))?;
        let heads_result = heads.join().map_err(|_| io::Error::other("native published head observation failed"))?;
        readiness_result?;
        heads_result?;
        send.send(json!({"type":"complete","complete":complete})).map_err(io::Error::other)
    })
}

pub fn stream_reader(collect: impl FnOnce(std::sync::mpsc::Sender<Value>) -> io::Result<()> + Send + 'static) -> i32 {
    use std::{sync::mpsc, time::Duration};
    let duration = Duration::from_millis(policy()["readers"]["timeoutMilliseconds"].as_u64().expect("fleet reader timeout"));
    let (send, receive) = mpsc::channel();
    std::thread::spawn(move || {
        std::thread::sleep(duration);
        std::process::exit(124);
    });
    std::thread::spawn(move || {
        if collect(send.clone()).is_err() { let _ = send.send(json!({"type":"complete","complete":false})); }
    });
    let mut stdout = io::stdout().lock();
    for message in receive {
        if writeln!(stdout, "{message}").and_then(|()| stdout.flush()).is_err() { return 1; }
        if message["type"] == "complete" { return if message["complete"] == true {0} else {1}; }
    }
    1
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_status_form_is_routed_natively() {
        let route = |args: &[&str]| crate::status::route(&args.iter().map(|value| value.to_string()).collect::<Vec<_>>(), &|_| None, &[]);
        let all = route(&["fleet", "status", "--section=scheduler", "--json"]).expect("section");
        assert_eq!((all.section.as_deref(), all.json, all.detail), (Some("scheduler"), true, false));
        assert_eq!(route(&["fleet", "status"]).expect("summary").limit, 20);
        assert_eq!(route(&["fleet", "status", "--origin", "worker-1", "--limit=5"]).expect("origin").origin.as_deref(), Some("worker-1"));
        assert!(route(&["fleet", "status", "--section=nonsense"]).is_none());
        assert!(route(&["fleet", "status", "--section=hosts"]).is_none(), "the delegated section is answered by the TypeScript command");
        assert!(route(&["fleet", "status", "--section=hosts", "--state=free"]).is_none());
        assert!(route(&["fleet", "status", "--json", "--json"]).is_none());
        assert!(route(&["fleet", "status", "--limit=0"]).is_none());
    }
}
