//! ⏱️ Read-only timing of the gate inputs and the stat walk on a live checkout: `<checkout> <base> <rounds>`.

use semio_framework_repo_snapshot_lane::rules::Closure;
use semio_framework_repo_snapshot_lane::{compare, feed, journal, seal};
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::time::Instant;

fn timed<T>(label: &str, rounds: usize, mut work: impl FnMut() -> T) -> T {
    let mut times = Vec::new();
    let mut last = None;
    for _ in 0..rounds {
        let started = Instant::now();
        last = Some(work());
        times.push(started.elapsed().as_secs_f64() * 1000.0);
    }
    times.sort_by(f64::total_cmp);
    println!("{label}: min {:.0} ms, median {:.0} ms, {rounds} rounds", times[0], times[times.len() / 2]);
    last.expect("one round")
}

fn main() {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let [checkout, base, rounds] = arguments.as_slice() else { std::process::exit(2) };
    let (root, rounds) = (PathBuf::from(checkout), rounds.parse().expect("rounds"));
    let files = seal::Files::new(&PathBuf::from(base), "main");
    let state = timed("state", rounds, || seal::read_state(&files.state).expect("state"));
    let entries = timed("manifest load", rounds, || seal::read_manifest(&files.manifest).expect("manifest"));
    let closure = Closure::new(vec!["node_modules".to_string()]).with_roots(state.workspace_roots.as_deref().unwrap_or_default());
    println!("closure key equals the saved one: {}", state.closure.as_deref() == Some(closure.key().as_str()));
    let heard = timed("feed ask", rounds, || feed::ask(&root, state.feed.as_deref().unwrap_or_default()));
    println!("feed: {}", heard.as_ref().map_or("no answer".to_string(), |heard| heard.paths.as_ref().map_or("must scan".to_string(), |paths| format!("{} paths", paths.len()))));
    match journal::store_of(&root, std::env::var("SEMIO_FLEET_STORE_ROOT").ok()) {
        Some(store) => {
            let read = timed("journal read", rounds, || journal::read(&store, &state.cursor));
            println!("journal: {} events, complete {}", read.events.len(), read.complete);
        }
        None => println!("journal: no store"),
    }
    let threads = std::thread::available_parallelism().map_or(4, |count| count.get());
    let belongs = |path: &str| closure.holds(path);
    let found = timed("compare walk", rounds, || compare::differences(&root, &entries, &belongs, threads, &AtomicBool::new(false), &|_| {}).expect("walk"));
    println!("entries {}, differing {}, threads {threads}", entries.len(), found.len());
    let mut digest = None;
    timed("manifest digest", rounds, || digest = seal::digest(&entries).ok());
    println!("digest equals the saved one: {}", digest.is_some_and(|(digest, _)| digest == state.digest));
}
