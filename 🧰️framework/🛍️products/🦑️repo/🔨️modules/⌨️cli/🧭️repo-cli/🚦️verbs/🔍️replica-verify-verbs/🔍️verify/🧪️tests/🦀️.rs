//! 🧪 Proves the verify twins of the TypeScript replica: summary, sort, loose-object scope and the daemon-cooperative request.

use super::*;
use semio_framework_repo_cli_replica_verbs::{identity::Identity, Context};

fn row(path: &str, kind: &str) -> Value { json!({"path": path, "kind": kind}) }

fn scratch(name: &str) -> PathBuf {
    let directory = std::env::temp_dir().join(format!("verify-twin-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&directory);
    fs::create_dir_all(&directory).unwrap();
    directory
}

#[test]
fn the_summary_counts_every_row_by_kind_and_prefix_with_git_internals_below_their_directory() {
    let rows = [row(".git/objects/00/aa", "missing-local"), row(".git/objects/01/bb", "missing-local"), row(".git/index", "content"), row("src/a.ts", "content"), row("src/b/c.ts", "content"), row("top.txt", "extra-local")];
    assert_eq!(summarize(&rows), vec![
        json!({"kind": "content", "prefix": ".git", "count": 1}), json!({"kind": "content", "prefix": "src", "count": 2}),
        json!({"kind": "extra-local", "prefix": "top.txt", "count": 1}), json!({"kind": "missing-local", "prefix": ".git/objects", "count": 2}),
    ]);
}

#[test]
fn rows_sort_worktree_paths_before_git_paths() {
    let mut rows = vec![row(".git/index", "content"), row("z.txt", "content"), row("a.txt", "content")];
    sort_rows(&mut rows);
    let paths: Vec<&str> = rows.iter().map(|row| row["path"].as_str().unwrap()).collect();
    assert_eq!(paths, ["a.txt", "z.txt", ".git/index"]);
}

#[test]
fn loose_objects_that_git_holds_or_that_are_pruned_are_no_drift_but_other_rows_stay() {
    let worktree = scratch("loose");
    let git = |arguments: &[&str], input: Option<&str>| {
        let mut child = Command::new("git").arg("-C").arg(&worktree).args(arguments).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().unwrap();
        if let Some(text) = input { child.stdin.take().unwrap().write_all(text.as_bytes()).unwrap(); } else { drop(child.stdin.take()); }
        String::from_utf8(child.wait_with_output().unwrap().stdout).unwrap().trim().to_owned()
    };
    git(&["init", "-q"], None);
    let id = git(&["hash-object", "-w", "--stdin"], Some("held"));
    let held = format!(".git/objects/{}/{}", &id[..2], &id[2..]);
    let absent = format!(".git/objects/ff/{}", "e".repeat(38));
    let (kept, pruned) = scope_loose(&worktree, vec![row(&held, "missing-local"), row(&held, "content"), row(&absent, "missing-local"), row(&absent, "content"), row("src/a.ts", "missing-local"), row(".git/index", "content")]);
    let left: Vec<(String, String)> = kept.iter().map(|row| (row["kind"].as_str().unwrap().to_owned(), row["path"].as_str().unwrap().to_owned())).collect();
    assert_eq!(pruned, 1);
    assert_eq!(left, vec![("content".to_owned(), absent), ("missing-local".to_owned(), "src/a.ts".to_owned()), ("content".to_owned(), ".git/index".to_owned())]);
    let _ = fs::remove_dir_all(&worktree);
}

#[test]
fn a_busy_verify_asks_the_daemon_and_takes_only_the_report_that_carries_its_nonce() {
    let worktree = scratch("ask");
    let identity = Identity { worktree: worktree.clone(), store: worktree.join("store"), origin: "o".to_owned(), group: "g".to_owned(), key: String::new() };
    let daemon = {
        let directory = worktree.join(".cache").join("f");
        thread::spawn(move || {
            let request = directory.join("verify-request.json");
            let nonce = loop {
                if let Some(value) = fs::read_to_string(&request).ok().and_then(|text| serde_json::from_str::<Value>(&text).ok()) { break value["nonce"].as_str().unwrap().to_owned(); }
                thread::sleep(Duration::from_millis(10));
            };
            let report = json!({"ok": false, "checked": 7, "total": 1, "drift": [{"path": "a", "kind": "content"}], "summary": [], "refusedTotal": 0, "refused": []});
            fs::write(directory.join("verify-report.json"), json!({"version": 1, "nonce": "stale", "report": {"checked": 1}}).to_string()).unwrap();
            thread::sleep(Duration::from_millis(700));
            fs::write(directory.join("verify-report.json"), json!({"version": 1, "nonce": nonce, "report": report}).to_string()).unwrap();
        })
    };
    let (environment, cancelled) = (|_: &str| None, || false);
    let (mut write, mut notice) = (|_: &str| {}, |_: &str| {});
    let context = Context { root: worktree.clone(), environment: &environment, cancelled: &cancelled, write: &mut write, notice: &mut notice };
    let found = ask_daemon(&identity, &context, Duration::from_secs(20)).unwrap().unwrap();
    daemon.join().unwrap();
    assert_eq!((found.checked, found.total, found.rows.len()), (7, 1, 1));
    assert!(ask_daemon(&identity, &context, Duration::from_millis(600)).is_err());
    assert!(!worktree.join(".cache").join("f").join("verify-request.json").exists());
    let _ = fs::remove_dir_all(&worktree);
}
