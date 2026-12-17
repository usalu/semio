//! 🧪️ The change rate probe against a tree with stated modification times: the independent Python model counts the same files with `os.walk` and `os.stat`.
//! @see ../🦀️.rs

use super::*;
use semio_framework_repo_doctor::analysis;
use std::fs::{create_dir_all, File, FileTimes};

fn tree(name: &str, now: SystemTime, ages: &[(&str, u64)]) -> std::path::PathBuf {
    let root = std::env::temp_dir().join(format!("dc-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    for (path, age) in ages {
        let file = root.join(path);
        create_dir_all(file.parent().unwrap()).unwrap();
        let handle = File::create(&file).unwrap();
        handle.set_times(FileTimes::new().set_modified(now - Duration::from_secs(*age))).unwrap();
    }
    root
}

fn model(root: &Path, now: u64, window: u64, skip: &[&str]) -> u64 {
    let script = "import os,sys,json\nroot,now,window,skip=sys.argv[1],float(sys.argv[2]),float(sys.argv[3]),json.loads(sys.argv[4])\nn=0\nfor d,ds,fs in os.walk(root):\n    ds[:]=[x for x in ds if x not in skip]\n    for f in fs:\n        m=os.stat(os.path.join(d,f)).st_mtime\n        if now-window<=m<=now:n+=1\nprint(n)";
    let skip = format!("[{}]", skip.iter().map(|name| format!("\"{name}\"")).collect::<Vec<_>>().join(","));
    let out = std::process::Command::new("python3").args(["-I", "-c", script]).arg(root).arg(now.to_string()).arg(window.to_string()).arg(skip).output().expect("python3 model");
    String::from_utf8_lossy(&out.stdout).trim().parse().expect("model count")
}

#[test]
fn the_rate_counts_the_files_inside_the_window_like_the_independent_model_and_skips_the_declared_directories() {
    let now = SystemTime::now();
    let at = now.duration_since(SystemTime::UNIX_EPOCH).unwrap().as_secs();
    let root = tree("rate", now, &[("a.ts", 1), ("src/b.rs", 30), ("src/deep/c.rs", 59), ("old.rs", 600), ("src/older.rs", 3600), (".git/objects/x", 2), ("src/d.rs", 5)]);
    let facts = observe(&root, now, &|| false);
    let window = POLICY.g("changeRate").g("windowSeconds").n() as u64;
    let expected = model(&root, at, window, &[".git"]);
    assert_eq!(expected, 4);
    assert_eq!(facts.g("changesPerMinute").n(), expected as f64 * 60.0 / window as f64);
    assert_eq!(facts.g("scanned").n(), 9.0);
    assert_eq!(facts.g("truncated").as_bool(), Some(false));
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn a_fresh_replica_record_states_the_rate_and_a_stale_or_missing_one_makes_the_probe_walk() {
    let record = |wall: u64| Json::obj().with("wallMs", Json::Int(wall as i64)).with("changes", Json::obj().with("eventsPerMinute", Json::Float(42.5)).with("windowMilliseconds", Json::Int(60000)).with("events", Json::Int(900)));
    let facts = from_replica(&record(1_000_000), 1_030_000).expect("fresh");
    assert_eq!(facts.g("changesPerMinute").n(), 42.5);
    assert_eq!(facts.g("source").s(), "replica");
    assert!(from_replica(&record(1_000_000), 1_000_000 + 61_000).is_none());
    assert!(from_replica(&Json::obj().with("wallMs", Json::Int(1)), 2).is_none());
}

#[test]
fn a_cancelled_walk_says_it_is_a_lower_bound() {
    let now = SystemTime::now();
    let root = tree("cancel", now, &[("a", 1), ("b", 1)]);
    assert_eq!(observe(&root, now, &|| true).g("truncated").as_bool(), Some(true));
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn the_finding_reports_the_rate_and_the_daemon_size_and_names_the_restart_in_both_languages() {
    let document = |rate: f64| Json::obj().with("version", Json::Int(1)).with("atMs", Json::Int(0)).with("platform", Json::str("darwin")).with("probes", Json::arr([]))
        .with("changeRate", Json::obj().with("changesPerMinute", Json::Float(rate)).with("windowSeconds", Json::Int(60)).with("scanned", Json::Int(10)).with("truncated", Json::Bool(false)))
        .with("eventDaemons", Json::arr([Json::obj().with("program", Json::str("fseventsd")).with("pid", Json::Int(7)).with("rssMegabytes", Json::Float(3000.0)).with("cpuPercent", Json::Float(1.0))]));
    let rows = |rate: f64| analysis::analyze(&document(rate)).findings.into_iter().filter(|row| row.id == "host.tree-change-rate-high").collect::<Vec<_>>();
    assert!(rows(POLICY.g("changeRate").g("warnChangesPerMinute").n() - 1.0).is_empty());
    let row = rows(POLICY.g("changeRate").g("warnChangesPerMinute").n()).remove(0).json;
    assert_eq!(row.g("severity").s(), "warn");
    for language in ["en", "de"] { assert!(row.g("detail").g(language).s().contains("fseventsd") || row.g("fix").g("note").g(language).s().contains("sudo killall fseventsd"), "{language}"); }
}
