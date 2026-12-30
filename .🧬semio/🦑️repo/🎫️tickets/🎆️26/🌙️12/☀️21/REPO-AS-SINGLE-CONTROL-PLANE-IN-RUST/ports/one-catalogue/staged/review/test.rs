//! 🧪️ The shared review cases.

use super::*;
use serde_json::Value;

fn files() -> (Value, BTreeMap<String, String>) {
    let fixture: Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    let files = fixture["files"].as_object().unwrap().iter().map(|(path, content)| (path.clone(), content.as_str().unwrap().to_owned())).collect();
    (fixture, files)
}

fn plan(changes: &Value) -> Plan {
    let text = |value: &Value| value.as_str().unwrap().to_owned();
    let changes = changes.as_array().unwrap().iter().map(|change| {
        if let Some(path) = change.get("folder") {
            Change::CreateDirectory { path: text(path) }
        } else if let Some(path) = change.get("delete") {
            Change::Delete { path: text(path) }
        } else if let Some(pair) = change.get("move") {
            Change::Move { from: text(&pair[0]), to: text(&pair[1]) }
        } else {
            Change::Write { path: text(&change["write"][0]), content: text(&change["write"][1]) }
        }
    });
    Plan { changes: changes.collect(), ..Plan::default() }
}

fn free(_: &[String]) -> Result<Option<(String, String)>, String> {
    Ok(None)
}

#[test]
fn shared_cases() {
    let (fixture, files) = files();
    for case in fixture["cases"].as_array().unwrap() {
        let plan = plan(&case["changes"]);
        let bulk = case["bulk"].as_bool().unwrap();
        let list = affected(&plan, &files);
        let expected: Vec<&str> = case["list"].as_array().unwrap().iter().map(|line| line.as_str().unwrap()).collect();
        assert_eq!(listing(&list), expected, "{}", case["name"]);
        assert_eq!(needs_confirmation(&plan, &list, &files, bulk), case["confirm"].as_bool().unwrap(), "{}", case["name"]);
        let token = confirmation(&list);
        assert_eq!(review(&plan, &files, &token, bulk, &[], &free).unwrap(), expected);
        assert_eq!(review(&plan, &files, "", bulk, &[], &free).is_ok(), !case["confirm"].as_bool().unwrap());
        assert!(review(&plan, &files, "1:0000000000000000", bulk, &[], &free).is_err());
    }
}

#[test]
fn a_changed_file_invalidates_the_token_and_a_claim_refuses() {
    let (_, mut files) = files();
    let plan = plan(&serde_json::json!([{ "delete": "a" }]));
    let token = confirmation(&affected(&plan, &files));
    files.insert("a/sub/new.md".into(), "new".into());
    assert!(review(&plan, &files, &token, false, &[], &free).unwrap_err().contains("a/sub/new.md"));
    let token = confirmation(&affected(&plan, &files));
    let held = |paths: &[String]| Ok(paths.iter().find(|path| *path == "a/one.md").map(|path| (path.clone(), "other".to_owned())));
    assert!(review(&plan, &files, &token, false, &[], &held).unwrap_err().contains("claimed by other"));
}

#[test]
fn the_disk_tree_lists_what_is_on_disk() {
    let root = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map_or_else(std::env::temp_dir, std::path::PathBuf::from).join(format!("review-{}", std::process::id()));
    let (_, files) = files();
    for (path, content) in &files {
        std::fs::create_dir_all(root.join(path).parent().unwrap()).unwrap();
        std::fs::write(root.join(path), content).unwrap();
    }
    let plan = plan(&serde_json::json!([{ "delete": "a" }, { "move": ["b.md", "d.md"] }]));
    assert_eq!(affected(&plan, &DiskTree(&root)), affected(&plan, &files));
    std::fs::remove_dir_all(&root).unwrap();
}
