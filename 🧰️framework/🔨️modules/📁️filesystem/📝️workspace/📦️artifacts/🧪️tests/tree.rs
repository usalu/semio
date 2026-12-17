use super::*;
use std::fs;

#[test]
fn tree_publication_matches_the_shared_custody_vectors() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("tree.json")).unwrap();
    let files = fixture["files"].as_object().unwrap().iter()
        .map(|(name, body)| (name.as_str(), body.as_str().unwrap().as_bytes())).collect::<Vec<_>>();
    let scratch = std::env::temp_dir().join(format!("artifact-tree-{}", std::process::id()));
    fs::create_dir(&scratch).unwrap();
    for row in fixture["cases"].as_array().unwrap() {
        let name = row["name"].as_str().unwrap();
        let base = scratch.join(name);
        let destination = base.join("overlay");
        let leave_foreign = || {
            fs::create_dir(&destination).unwrap();
            fs::write(destination.join("foreign"), b"keep").unwrap();
        };
        fs::create_dir(&base).unwrap();
        if name == "competing" { leave_foreign(); }
        let during_write = || fs::read_dir(&base).unwrap().filter_map(Result::ok)
            .any(|entry| entry.file_name().to_string_lossy().starts_with(".p") && entry.path().join("Cargo.toml").is_file());
        let stop = row["stop"].as_str().unwrap();
        let workspace = Workspace::new(&base).unwrap();
        let result = workspace.publish_new_tree("overlay", &files, &|| {
            if stop == "compete-after-write" && during_write() && !destination.exists() { leave_foreign(); }
            stop == "during-write" && during_write()
        });
        assert_eq!(result.is_ok(), row["published"].as_bool().unwrap(), "{name}: {:?}", result.err());
        if row["published"] == true {
            for (file, bytes) in &files { assert_eq!(fs::read(destination.join(file)).unwrap(), *bytes); }
        } else if row["foreign"] == true {
            assert_eq!(fs::read(destination.join("foreign")).unwrap(), b"keep");
        } else {
            assert!(!destination.exists());
        }
        assert!(fs::read_dir(&base).unwrap().all(|entry| entry.unwrap().file_name() == "overlay"));
    }
    fs::remove_dir_all(scratch).unwrap();
}
