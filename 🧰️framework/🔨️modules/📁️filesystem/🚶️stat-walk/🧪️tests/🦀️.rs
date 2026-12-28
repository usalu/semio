use super::*;
use serde_json::{json, Value};

const CASES: &str = include_str!("🔣️.json");

fn tree(name: &str) -> PathBuf {
    let cases: Value = serde_json::from_str(CASES).unwrap();
    let base = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map_or_else(std::env::temp_dir, PathBuf::from);
    let root = base.join(format!("stat-walk-{}-{name}", std::process::id()));
    fs::create_dir_all(&root).unwrap();
    let root = fs::canonicalize(root).unwrap();
    for (path, content) in cases["files"].as_object().unwrap() {
        fs::create_dir_all(root.join(path).parent().unwrap()).unwrap();
        fs::write(root.join(path), content.as_str().unwrap()).unwrap();
    }
    for path in cases["directories"].as_array().unwrap() {
        fs::create_dir_all(root.join(path.as_str().unwrap())).unwrap();
    }
    for (path, target) in cases["links"].as_object().unwrap() {
        std::os::unix::fs::symlink(target.as_str().unwrap(), root.join(path)).unwrap();
    }
    root
}

fn skipped(prefix: &str, name: &OsStr) -> bool {
    let cases: Value = serde_json::from_str(CASES).unwrap();
    cases["skip"].as_array().unwrap().iter().any(|pair| pair[0] == prefix && pair[1].as_str().map(OsStr::new) == Some(name))
}

#[test]
fn both_routes_see_what_the_independent_walker_sees() {
    let root = tree("routes");
    let python = std::env::var("SEMIO_TEST_PYTHON_BINARY").unwrap_or_else(|_| "python3".to_owned());
    let skip = serde_json::from_str::<Value>(CASES).unwrap()["skip"].to_string();
    let run = std::process::Command::new(python).args(["-I", "-c", include_str!("🐍️.py")]).arg(&root).arg(skip).output().unwrap();
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
    let independent: Value = serde_json::from_slice(&run.stdout).unwrap();
    for route in [Route::Native, Route::Lstat] {
        for threads in [1, 8] {
            let rows = Mutex::new(Vec::new());
            walk(&root, &Walk { threads, route, cancelled: &AtomicBool::new(false) }, skipped, |path, kind, stamp| {
                let kind_text = match kind {
                    Kind::Directory => "directory",
                    Kind::File => "file",
                    Kind::Link => "link",
                    Kind::Other => "other",
                };
                rows.lock().unwrap().push(if kind == Kind::Directory { json!([path, kind_text]) } else { json!([path, kind_text, stamp.size, stamp.mtime, stamp.ctime, stamp.inode, stamp.mode]) });
            })
            .unwrap();
            let mut rows = rows.into_inner().unwrap();
            rows.sort_by(|left, right| left[0].as_str().cmp(&right[0].as_str()));
            assert_eq!(Value::Array(rows), independent, "{route:?} {threads}");
        }
    }
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn cancellation_and_an_unreadable_root_end_the_walk() {
    let root = tree("faults");
    let cancelled = Walk { threads: 4, route: Route::Native, cancelled: &AtomicBool::new(true) };
    assert!(matches!(walk(&root, &cancelled, skipped, |_, _, _| {}), Err(Fault::Cancelled)));
    let open = Walk { threads: 4, route: Route::Native, cancelled: &AtomicBool::new(false) };
    assert!(matches!(walk(&root.join("absent"), &open, skipped, |_, _, _| {}), Err(Fault::Io(..))));
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn a_directory_that_vanishes_under_the_walk_is_left_out() {
    let root = tree("vanishing");
    for route in [Route::Native, Route::Lstat] {
        fs::create_dir_all(root.join("doomed/inside")).unwrap();
        let seen = Mutex::new(Vec::new());
        let skip = |_: &str, name: &OsStr| {
            if name == "doomed" {
                fs::remove_dir_all(root.join("doomed")).unwrap();
            }
            false
        };
        walk(&root, &Walk { threads: 4, route, cancelled: &AtomicBool::new(false) }, skip, |path, _, _| seen.lock().unwrap().push(path.to_owned())).unwrap();
        let seen = seen.into_inner().unwrap();
        assert!(seen.iter().any(|path| path == "doomed") && !seen.iter().any(|path| path.starts_with("doomed/")), "{route:?} {seen:?}");
    }
    fs::remove_dir_all(root).unwrap();
}
