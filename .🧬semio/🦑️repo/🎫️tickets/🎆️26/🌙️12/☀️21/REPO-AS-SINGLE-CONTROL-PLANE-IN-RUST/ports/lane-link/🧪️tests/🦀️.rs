use super::{folders, link};
use crate::apply::symlink;
use serde_json::Value;
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;

fn cases() -> Value {
    serde_json::from_str(include_str!("🔣️.json")).expect("cases")
}

fn words(value: &Value) -> Vec<String> {
    value.as_array().expect("list").iter().map(|item| item.as_str().expect("word").to_string()).collect()
}

fn write(at: PathBuf) {
    fs::create_dir_all(at.parent().expect("parent")).expect("folder");
    fs::write(at, "x").expect("file");
}

#[test]
fn the_folders_of_a_closure() {
    let case = &cases()["folders"];
    assert_eq!(folders(&words(&case["paths"])).into_iter().collect::<Vec<_>>(), words(&case["expected"]));
}

#[cfg(unix)]
#[test]
fn every_link_into_the_workspace_leads_into_the_lane() {
    let case = cases();
    let scratch = std::env::temp_dir().join(format!("lane-link-{}", std::process::id()));
    let _ = fs::remove_dir_all(&scratch);
    fs::create_dir_all(&scratch).expect("scratch");
    let scratch = fs::canonicalize(scratch).expect("scratch");
    let (root, lane) = (scratch.join("live"), scratch.join("lane"));
    words(&case["live"]["files"]).iter().for_each(|path| write(root.join(path)));
    words(&case["live"]["external"]).iter().for_each(|path| write(scratch.join(path)));
    words(&case["lane"]).iter().for_each(|path| write(lane.join(path)));
    for row in case["live"]["links"].as_array().expect("links") {
        let [at, kind, to] = [0, 1, 2].map(|index| row[index].as_str().expect("word"));
        let at = root.join(at);
        fs::create_dir_all(at.parent().expect("parent")).expect("folder");
        let destination = match kind {
            "external" => scratch.join(to),
            "absolute" => root.join(to),
            _ => {
                let up = at.parent().expect("parent").strip_prefix(&root).expect("inside").components().count();
                PathBuf::from("../".repeat(up)).join(to)
            }
        };
        symlink(&destination, &at).expect("link");
    }
    let wanted = folders(&words(&case["lane"]));
    let cancelled = AtomicBool::new(false);
    assert!(link(&root, &lane, &wanted, &cancelled, &mut |_, _| {}).expect("link") > 0);
    for (path, expected) in case["expected"].as_object().expect("expected") {
        let at = lane.join(path);
        let Some(kind) = expected[0].as_str() else {
            assert!(fs::symlink_metadata(&at).is_err(), "{path}");
            continue;
        };
        let base = match kind {
            "lane" => &lane,
            "external" => &scratch,
            _ => &root,
        };
        let stored = fs::read_link(&at).expect(path);
        let resolved = stored.components().fold(at.parent().expect("parent").to_path_buf(), |mut path, part| {
            match part {
                std::path::Component::ParentDir => drop(path.pop()),
                other => path.push(other),
            }
            path
        });
        assert_eq!(resolved, base.join(expected[1].as_str().expect("word")), "{path}");
    }
    assert_eq!(link(&root, &lane, &wanted, &cancelled, &mut |_, _| {}).expect("again"), 0);
    fs::remove_dir_all(scratch).expect("cleanup");
}
