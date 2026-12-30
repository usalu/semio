//! 🧪️ The indexed listing answers what the walk answers and what git lists, for the shared case, and a second run does not walk the tree again.

use super::*;

fn texts(value: &serde_json::Value) -> Vec<&str> {
    value.as_array().unwrap().iter().map(|item| item.as_str().unwrap()).collect()
}

fn write(root: &Path, path: &str, content: &str) {
    let path = root.join(path);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, content).unwrap();
}

fn git(root: &Path, arguments: &[&str]) -> String {
    let output = std::process::Command::new("git").args(["-c", "core.excludesFile=absent-excludes", "-c", "core.quotepath=false"]).args(arguments).current_dir(root).env_remove("GIT_DIR").env_remove("GIT_WORK_TREE").output().unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    String::from_utf8(output.stdout).unwrap()
}

#[test]
fn the_indexed_listing_agrees_with_the_walk_and_git() {
    let case: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let root = std::env::temp_dir().canonicalize().expect("temporary folder").join(format!("semio-repo-indexed-listing-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    write(&root, ".gitignore", case["gitignore"].as_str().unwrap());
    for (path, content) in case["nested"].as_object().unwrap() { write(&root, path, content.as_str().unwrap()); }
    for path in texts(&case["files"]) { write(&root, path, "x"); }
    git(&root, &["init", "-q"]);
    let excluded = texts(&case["excluded"]);
    let expected: BTreeSet<PathBuf> = git(&root, &["ls-files", "--others", "--exclude-standard"]).lines().filter(|path| !excluded.contains(path)).chain(texts(&case["rootOnly"])).map(PathBuf::from).collect();
    let parents: BTreeSet<PathBuf> = expected.iter().filter_map(|path| path.parent()).filter(|path| !path.as_os_str().is_empty()).map(Path::to_path_buf).collect();
    let codebase = Codebase::new(&root);
    assert!(matches!(codebase.listing(&|_| false), Err(IndexError::Cancelled)));
    let first = codebase.listing(&|_| true).unwrap();
    assert_eq!(first.mode(), Mode::Cold);
    let rows = |listed: &Listed<'_>, scope: &str, after: &str, folders: bool| {
        let mut rows = Vec::new();
        listed.visit_after(scope, after, !folders, folders, &mut || true, &mut |path, _| { rows.push(path.to_owned()); true });
        rows
    };
    for (folders, oracle) in [(false, &expected), (true, &parents)] {
        assert_eq!(rows(&first, "", "", folders).iter().map(PathBuf::from).collect::<Vec<_>>(), oracle.iter().cloned().collect::<Vec<_>>(), "git, folders {folders}");
        for scope in texts(&case["scopes"]) {
            for after in texts(&case["cursors"]) {
                let mut walked = Vec::new();
                let visit = &mut |path: &str| { walked.push(path.to_owned()); true };
                if folders { codebase.visit_scope_folders_after(scope, after, &mut || true, visit); } else { codebase.visit_scope_files_after(scope, after, &mut || true, visit); }
                assert_eq!(rows(&first, scope, after, folders), walked, "scope {scope:?} after {after:?} folders {folders}");
            }
        }
    }
    let again = codebase.listing(&|_| true).unwrap();
    assert_ne!(again.mode(), Mode::Cold);
    assert!(again.mode() != Mode::Journal || again.visited() < first.visited(), "{} of {} folders", again.visited(), first.visited());
    assert_eq!(rows(&again, "", "", false), rows(&first, "", "", false));
    let added = case["added"].as_str().unwrap();
    write(&root, added, "x");
    assert!(rows(&codebase.listing(&|_| true).unwrap(), "", "", false).iter().any(|path| path == added), "a listing is current");
    let _ = std::fs::remove_dir_all(&root);
}
