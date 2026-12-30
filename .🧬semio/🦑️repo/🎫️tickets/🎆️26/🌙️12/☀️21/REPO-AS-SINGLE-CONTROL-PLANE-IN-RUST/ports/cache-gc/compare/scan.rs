//! ⚖️ The Rust reader's plan of this machine, as the JSON the comparison reads.

use semio_framework_repo_cache_gc_decision::Language;
use semio_framework_repo_cache_gc_reader::{scan, Native, Request, LEDGER};
use serde_json::json;
use std::{collections::BTreeSet, path::PathBuf, sync::atomic::AtomicBool, time::Instant};

fn main() {
    let workspace = PathBuf::from(std::env::args().nth(1).expect("workspace"));
    let home = std::env::home_dir().expect("home");
    let request = Request { workspace, home: home.clone(), ledger: serde_json::from_str(LEDGER).expect("ledger"), only: None, except: BTreeSet::new(), reclaim_bytes: 0, reclaim_files: 0, entry_limit: None, threads: 8, language: Language::En, machine: None };
    let began = Instant::now();
    let found = scan(&request, &Native { home }, &AtomicBool::new(false), &mut |_| {}).expect("plan");
    let plans: Vec<_> = found.plans.iter().map(|plan| json!({"id": plan.id, "total": plan.total_bytes, "removals": plan.removals.iter().map(|row| json!([row.name, row.bytes, row.reason.id()])).collect::<Vec<_>>(), "kept": plan.kept.iter().map(|row| json!([row.name, row.reason.id()])).collect::<Vec<_>>()})).collect();
    println!("{}", json!({"seconds": began.elapsed().as_secs_f64(), "plans": plans, "lines": found.lines}));
}
