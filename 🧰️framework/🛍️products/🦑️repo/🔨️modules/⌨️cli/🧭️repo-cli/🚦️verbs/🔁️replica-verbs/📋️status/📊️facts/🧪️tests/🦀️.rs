//! 🧪️ Runs the neutral vectors of the incoming count, with git's own ignore verdict as the oracle for the ignore rules.

use super::*;

#[test]
fn the_incoming_count_holds_only_rows_the_follow_pass_applies() {
    let fixture: Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let root = std::env::temp_dir().join(format!("replica-facts-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).unwrap();
    fs::write(root.join(".gitignore"), fixture["ignore"].as_str().unwrap()).unwrap();
    let ignore = ignore_of(&root);
    let git = |arguments: &[&str]| std::process::Command::new("git").args(arguments).current_dir(&root).env("GIT_CONFIG_GLOBAL", "/dev/null").env("GIT_CONFIG_NOSYSTEM", "1").output().unwrap().status;
    assert!(git(&["init", "-q"]).success());
    for case in fixture["cases"].as_array().unwrap() {
        let (name, path, applied) = (case["name"].as_str().unwrap(), case["path"].as_str().unwrap(), case["applies"].as_bool().unwrap());
        let operation = if case["operation"] == "delete" { Operation::Delete } else { Operation::Put { sha256: "0".repeat(64), bytes: 1, executable: false } };
        assert_eq!(applies(path, &operation, &ignore), applied, "{name}");
        if case["operation"] == "put" && !path.starts_with(".git/") && !path.starts_with(".cache/") {
            assert_eq!(git(&["check-ignore", "--no-index", "-q", path]).code(), Some(i32::from(applied)), "git itself: {name}");
        }
    }
    fs::remove_dir_all(&root).unwrap();
}
