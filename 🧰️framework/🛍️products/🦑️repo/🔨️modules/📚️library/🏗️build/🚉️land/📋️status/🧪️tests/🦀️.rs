//! 🧪️ Runs the neutral holder vectors through the physical Rust status projection.

use super::*;
use serde_json::json;

#[test]
fn physical_door_matches_the_neutral_holder_status() {
    let fixture: Value = serde_json::from_str(include_str!("../../🚦️admission/🧪️tests/status-holders.json")).unwrap();
    let base = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map(std::path::PathBuf::from).unwrap_or_else(std::env::temp_dir);
    let root = base.join(format!("land-status-{}", std::process::id()));
    let publication = root.join(semio_framework_repo_library_build_graph::graph_file());
    let directory = door_board::directory(&publication);
    std::fs::create_dir_all(&directory).unwrap();
    for (index, row) in fixture["rows"].as_array().unwrap().iter().enumerate().rev() {
        let token = format!("{:024x}", index);
        let mut holder = row["holder"].clone();
        if holder.is_object() { holder["digest"] = json!(""); }
        let claim = json!({"token":token,"state":"held","ticket":index + 1,"holder":holder});
        std::fs::write(directory.join(format!("{token}.json")), claim.to_string()).unwrap();
        if let Some(progress) = row.get("progress") {
            let progress = json!({"phase":"read","done":progress["done"],"total":progress["total"],"advancedMs":0,"beatMs":0,"beats":0,"finishDone":0,"finishTotal":0});
            std::fs::write(directory.join(format!("{token}.progress.json")), progress.to_string()).unwrap();
        }
    }
    let actual = status(&root, fixture["now"].as_u64().unwrap(), |_, _| true).unwrap();
    assert_eq!(json!(actual)["reads"], fixture["reads"]);
    let gone = status(&root, fixture["now"].as_u64().unwrap(), |_, _| false).unwrap();
    assert_eq!(json!(gone)["reads"], json!([]));
    std::fs::remove_dir_all(&directory).unwrap();
    assert!(door_board::read(&publication, |_, _| false).unwrap().is_empty());
    std::fs::write(&directory, "unreadable as a directory").unwrap();
    assert!(status(&root, fixture["now"].as_u64().unwrap(), |_, _| true).unwrap().reads.is_none());
    std::fs::remove_dir_all(&root).unwrap();
}

#[test]
fn next_window_uses_local_time_at_the_opening() {
    let clock = |ms: i64| {
        let minutes = ms / 60_000;
        let local = if minutes < 60 { minutes } else { minutes + 60 };
        Some(((local / 60) as u8, (local % 60) as u8))
    };
    for (minute, is_open, next) in [(0, true, "00:00"), (4, true, "00:04"), (5, false, "00:15"), (59, false, "02:00")] {
        let observed = fixed(minute * 60_000 + 35_200, clock).unwrap();
        assert_eq!((observed.open, observed.next.as_str()), (is_open, next));
    }
}
