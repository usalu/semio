//! 🧪️ The Rust workspace cleaner reproduces the plans the TypeScript implementation (oracle) derives from the shared fixture trees.
//!
//! Destructive behaviour runs only on throwaway trees below the system temporary directory.
//!
//! @see ./🧫️fixtures/🔣️.json

use semio_framework_repo_workspace_cleanup::command::{is_active_build, parse_entry, Mode};
use semio_framework_repo_workspace_cleanup::discovery::Scan;
use semio_framework_repo_workspace_cleanup::protection::{is_native_image_path, is_windows_illegal_name, open_ticket_protection, project_removals, protected_prefixes, removal_protection, select_huge_rust_incremental, IncrementalCrate, Removal};
use semio_framework_repo_workspace_cleanup::removal::{remove_path, run_workspace_clean};
use semio_framework_repo_workspace_cleanup::{Control, SystemTools};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

fn fixture() -> Value {
    serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).expect("fixture")
}

#[test]
fn native_backings_and_containing_ancestors_are_protected() {
    let fixture: Value = serde_json::from_str(include_str!("../🛡️protection/🧪️tests/native-backends.json")).unwrap();
    let root = std::env::temp_dir().join(format!("clean-native-backends-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    for backing in fixture["backings"].as_array().unwrap() {
        let name = backing.as_str().unwrap();
        let container = root.join(format!("outer-{name}"));
        let image = container.join("image");
        std::fs::create_dir_all(image.join("m")).unwrap();
        std::fs::write(image.join(name), b"backing").unwrap();
        std::fs::write(image.join("image.json"), b"{}").unwrap();
        std::fs::create_dir_all(image.join("m/data")).unwrap();
        std::fs::write(image.join("m/data/value"), b"data").unwrap();
        for path in [&image, &image.join(name), &image.join("image.json"), &image.join("m")] { assert!(is_native_image_path(path)); }
        assert_eq!(removal_protection(&root, &container, false), vec![container]);
        let nested = image.join("m/data/value");
        assert_eq!(removal_protection(&root, &nested, false), vec![nested]);
    }
    assert_eq!(is_native_image_path(&root.join("unrelated")), fixture["unrelated"].as_bool().unwrap());
    std::fs::remove_dir_all(root).unwrap();
}

fn real_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().nth(8).unwrap().to_path_buf()
}

fn git(root: &Path, arguments: &[&str]) {
    assert!(std::process::Command::new("git").args(arguments).current_dir(root).env("GIT_CEILING_DIRECTORIES", root.parent().unwrap()).output().unwrap().status.success(), "git {arguments:?}");
}

fn materialise(case: &Value, name: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!("clean-fixture-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    for directory in case["dirs"].as_array().into_iter().flatten() { std::fs::create_dir_all(root.join(directory.as_str().unwrap())).unwrap(); }
    let now = std::time::SystemTime::now();
    for file in case["files"].as_array().into_iter().flatten() {
        let path = root.join(file["path"].as_str().unwrap());
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        let handle = std::fs::File::create(&path).unwrap();
        match file["text"].as_str() {
            Some(text) => std::io::Write::write_all(&mut &handle, text.as_bytes()).unwrap(),
            None => {
                let size = file["size"].as_u64().unwrap_or(0);
                if file["sparse"] == true { handle.set_len(size).unwrap(); } else { std::io::Write::write_all(&mut &handle, &vec![b'a'; size as usize]).unwrap(); }
            }
        }
        handle.set_modified(now - std::time::Duration::from_secs(file["ageSeconds"].as_u64().unwrap_or(86_400))).unwrap();
    }
    git(&root, &["init", "-q"]);
    for path in case["tracked"].as_array().into_iter().flatten() { git(&root, &["add", "-f", "--", path.as_str().unwrap()]); }
    root
}

fn rows(removals: &[Removal]) -> Value {
    let mut rows: Vec<String> = removals.iter().map(|row| json!([row.kind.as_str(), row.path, row.bytes]).to_string()).collect();
    rows.sort();
    Value::Array(rows.iter().map(|row| serde_json::from_str(row).unwrap()).collect())
}

fn plan(case: &Value, root: &Path) -> (Vec<Removal>, Vec<String>) {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() as i128;
    let tools = SystemTools;
    let never = || false;
    let quiet = |_: &str| {};
    let control = Control { cancelled: &never, progress: &quiet };
    let scan = Scan { root, tools: &tools, control: &control, now_ms: now };
    let mut blocked: Vec<String> = Vec::new();
    let removals = match case["mode"].as_str().unwrap() {
        "workspace" => {
            let report = run_workspace_clean(&scan, true, 1 << 30).unwrap();
            blocked = report.skipped_protected;
            report.removals
        }
        mode => {
            let prefixes = protected_prefixes(root);
            let pending = if mode == "empty-folders" {
                semio_framework_repo_workspace_cleanup::empty_folders::collect_empty_folder_removals(&scan, &prefixes).unwrap()
            } else {
                let names = semio_framework_repo_workspace_cleanup::marker_only_folders::load_marker_filenames(&real_root()).unwrap();
                semio_framework_repo_workspace_cleanup::marker_only_folders::collect_marker_only_folder_removals(&scan, &prefixes, &names).unwrap()
            };
            project_removals(root, pending, &prefixes, &mut |path| blocked.push(path.to_string_lossy().into_owned()))
        }
    };
    let prefix = format!("{}/", root.display());
    let mut blocked: Vec<String> = blocked.iter().map(|path| path.strip_prefix(&prefix).unwrap_or(path).to_owned()).collect();
    blocked.sort();
    blocked.dedup();
    (removals, blocked)
}

#[test]
fn plans_equal_the_oracle_plans() {
    let fixture = fixture();
    for case in fixture["cases"].as_array().unwrap() {
        let id = case["id"].as_str().unwrap();
        let root = materialise(case, id);
        let (removals, blocked) = plan(case, &root);
        assert_eq!(rows(&removals), case["expected"]["removals"], "{id} removals");
        assert_eq!(json!(blocked), case["expected"]["protected"], "{id} protected");
        std::fs::remove_dir_all(&root).unwrap();
    }
}

#[test]
fn applying_the_plan_removes_exactly_what_the_dry_run_listed_and_nothing_else() {
    let fixture = fixture();
    let case = &fixture["cases"][0];
    let root = materialise(case, "apply");
    let (removals, _) = plan(case, &root);
    let tools = SystemTools;
    let never = || false;
    let quiet = |_: &str| {};
    let control = Control { cancelled: &never, progress: &quiet };
    let scan = Scan { root: &root, tools: &tools, control: &control, now_ms: 0 };
    let prefixes = protected_prefixes(&root);
    let survivors_before: Vec<PathBuf> = ["plain/file.txt", "crate/dist/small.js", "junk/small.log"].iter().map(|path| root.join(path)).collect();
    for row in &removals {
        assert!(remove_path(&scan, &root.join(&row.path), false, &prefixes, false, false).unwrap(), "{}", row.path);
        assert!(!root.join(&row.path).exists(), "{}", row.path);
    }
    assert!(survivors_before.iter().all(|path| path.exists()));
    let ticket = root.join(Path::new(case["files"][5]["path"].as_str().unwrap()).parent().unwrap().parent().unwrap());
    assert!(ticket.join("OPEN-ONE").join("\u{1F9FE}\u{FE0F}runs/live.txt").exists());
    assert!(ticket.join("CLOSED-ONE/\u{1F9FE}\u{FE0F}runs/kept.txt").exists());
    assert!(ticket.join("CLOSED-ONE/\u{1F5D1}\u{FE0F}generated/local.txt").exists());
    assert!(ticket.join("CLOSED-YOUNG/\u{1F9FE}\u{FE0F}runs/fresh.txt").exists());
    std::fs::remove_dir_all(&root).unwrap();
}

#[test]
fn cancellation_stops_before_anything_is_removed() {
    let fixture = fixture();
    let case = &fixture["cases"][0];
    let root = materialise(case, "cancel");
    let tools = SystemTools;
    let always = || true;
    let quiet = |_: &str| {};
    let control = Control { cancelled: &always, progress: &quiet };
    let scan = Scan { root: &root, tools: &tools, control: &control, now_ms: 0 };
    assert!(run_workspace_clean(&scan, false, 1 << 30).is_err());
    assert!(root.join("aux.txt").exists() && root.join("crate/target").exists());
    std::fs::remove_dir_all(&root).unwrap();
}

#[test]
fn the_command_is_decoded_like_the_oracle() {
    for row in fixture()["entries"].as_array().unwrap() {
        let segments: Vec<String> = serde_json::from_value(row["segments"].clone()).unwrap();
        match parse_entry(&segments, "en") {
            Ok(entry) => {
                let mode = match entry.mode { Mode::Workspace => "workspace", Mode::Taxonomy => "taxonomy", Mode::Test => "test", Mode::Coverage => "coverage", Mode::EmptyFolders => "empty-folders", Mode::MarkerOnlyFolders => "marker-only-folders" };
                assert_eq!(json!({"mode": mode, "dry": entry.dry, "arguments": entry.arguments}), row["expected"], "{segments:?}");
            }
            Err(_) => assert_eq!(row["expected"], json!({"error": true}), "{segments:?}"),
        }
    }
}

#[test]
fn active_builds_windows_names_and_incremental_selection_follow_the_oracle() {
    let fixture = fixture();
    for row in fixture["activeBuilds"].as_array().unwrap() { assert_eq!(json!(is_active_build(row["command"].as_str().unwrap())), row["expected"], "{}", row["command"]); }
    for row in fixture["windowsNames"].as_array().unwrap() { assert_eq!(json!(is_windows_illegal_name(row["name"].as_str().unwrap())), row["expected"], "{:?}", row["name"]); }
    for row in fixture["incremental"].as_array().unwrap() {
        let crates: Vec<IncrementalCrate> = row["crates"].as_array().unwrap().iter().map(|krate| IncrementalCrate { name: krate["name"].as_str().unwrap().to_owned(), bytes: krate["bytes"].as_u64().unwrap(), working: krate["working"] == true }).collect();
        assert_eq!(json!(select_huge_rust_incremental(row["path"].as_str().unwrap(), &crates, row["max"].as_u64().unwrap())), row["expected"], "{row}");
    }
}

#[test]
fn nothing_inside_an_open_ticket_is_removed_and_every_refusal_is_audited() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/🔒️open-ticket/🔣️.json")).expect("open ticket fixture");
    let root = std::env::temp_dir().join(format!("clean-open-ticket-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    for file in fixture["files"].as_array().unwrap() {
        let path = root.join(file["path"].as_str().unwrap());
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, file["text"].as_str().unwrap()).unwrap();
    }
    std::fs::create_dir_all(root.join(".cargo")).unwrap();
    std::fs::write(root.join(fixture["cargoConfig"].as_str().unwrap()), format!("[build]\ntarget-dir = \"{}\"\n", fixture["targetDirectory"].as_str().unwrap())).unwrap();
    git(&root, &["init", "-q"]);
    let (tools, never, quiet) = (SystemTools, || false, |_: &str| {});
    let control = Control { cancelled: &never, progress: &quiet };
    let scan = Scan { root: &root, tools: &tools, control: &control, now_ms: 0 };
    let prefixes = protected_prefixes(&root);
    for dry in [true, false] {
        for candidate in fixture["candidates"].as_array().unwrap() {
            let path = root.join(candidate["path"].as_str().unwrap());
            assert!(!open_ticket_protection(&root, &path).is_empty(), "{}", path.display());
            assert!(!remove_path(&scan, &path, dry, &prefixes, false, candidate["cargoIncremental"] == true).unwrap(), "{}", path.display());
        }
    }
    for file in fixture["files"].as_array().unwrap() { assert!(root.join(file["path"].as_str().unwrap()).exists(), "{}", file["path"]); }
    let log = std::fs::read_to_string(root.join(".cache/f/local-outputs/audit.jsonl")).unwrap_or_default();
    let rows: Vec<Value> = log.lines().map(|line| serde_json::from_str(line).unwrap()).collect();
    let refused: Vec<&Value> = rows.iter().filter(|row| row["outcome"] == "refused" && row["actor"] == "workspace-cleanup").collect();
    let reasons: Vec<&str> = fixture["expect"]["reasons"].as_array().unwrap().iter().map(|reason| reason.as_str().unwrap()).collect();
    assert!(!rows.iter().any(|row| row["outcome"] == "removed" || row["outcome"] == "would-remove"));
    assert_eq!(refused.len() as u64, fixture["expect"]["refusedRowsPerRun"].as_u64().unwrap() * fixture["expect"]["runs"].as_u64().unwrap(), "{rows:?}");
    assert!(refused.iter().all(|row| reasons.contains(&row["reason"].as_str().unwrap()) && row["text"]["en"] != row["text"]["de"]));
    std::fs::remove_dir_all(&root).unwrap();
}

#[cfg(not(windows))]
#[test]
fn cleanup_preserves_indexed_windows_illegal_paths(){
    use semio_framework_repo_workspace_cleanup::tools::Tools;
    let corpus: Value = serde_json::from_str(include_str!("../🗑️removal/🧪️tests/🔣️.json")).unwrap();
    let relative = corpus["indexedIllegalPath"].as_str().unwrap();
    let root = materialise(&json!({"files": [{"path": relative, "text": "source"}], "tracked": [relative]}), "indexed-illegal");
    let (tools, never, quiet) = (SystemTools, || false, |_: &str| {});
    let control = Control { cancelled: &never, progress: &quiet };
    let scan = Scan { root: &root, tools: &tools, control: &control, now_ms: 0 };
    let path = root.join(relative);
    for dry in [true, false] { assert!(!remove_path(&scan, &path, dry, &[], true, false).unwrap()); }
    assert_eq!(std::fs::read(path).unwrap(), b"source");
    assert_eq!(tools.git_paths(&root, &["--cached", "--", relative], std::time::Duration::from_secs(5), &never), Some(vec![relative.to_owned()]));
    std::fs::remove_dir_all(root).unwrap();
}
