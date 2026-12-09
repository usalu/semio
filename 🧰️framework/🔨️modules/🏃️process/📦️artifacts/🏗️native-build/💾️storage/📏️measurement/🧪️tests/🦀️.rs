use super::*;
use serde_json::Value;

const FIXTURE: &str = include_str!("🧫️fixtures/🔣️.json");

fn sandbox(name: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!("semio-measurement-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&path);
    std::fs::create_dir_all(&path).unwrap();
    std::fs::canonicalize(path).unwrap()
}

fn options(fixture: &Value) -> Options { Options { maximum_bytes: 1_048_576, receipt_bytes: fixture["receiptBytes"].as_u64().unwrap(), copies: fixture["copies"].as_u64().unwrap() } }

#[test]
fn the_fixture_tree_measures_to_the_authored_totals() {
    let fixture: Value = serde_json::from_str(FIXTURE).unwrap();
    let root = sandbox("fixture");
    for row in fixture["files"].as_array().unwrap() {
        let file = root.join(row["path"].as_str().unwrap());
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(&file, vec![0u8; row["bytes"].as_u64().unwrap() as usize]).unwrap();
    }
    let result = measure(&root, options(&fixture), &mut || {}, &|| false).unwrap();
    assert_eq!((result.logical_bytes, result.files, result.directories, result.reservation_bytes), (fixture["logicalBytes"].as_u64().unwrap(), fixture["filesCount"].as_u64().unwrap(), fixture["directories"].as_u64().unwrap(), fixture["reservationBytes"].as_u64().unwrap()));
    let independent: u64 = fixture["files"].as_array().unwrap().iter().map(|row| row["bytes"].as_u64().unwrap()).sum();
    assert_eq!(result.logical_bytes, independent);
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn many_entries_publish_progress_once_per_interval_and_cancellation_is_honoured() {
    let root = sandbox("many");
    for index in 0..1000 { std::fs::write(root.join(format!("f{index}")), "x").unwrap(); }
    let mut published = 0;
    let result = measure(&root, Options { maximum_bytes: 64 << 20, receipt_bytes: 0, copies: 1 }, &mut || published += 1, &|| false).unwrap();
    assert_eq!((result.files, result.directories), (1000, 1));
    assert_eq!(published, 1001 / PROGRESS_INTERVAL);
    assert_eq!(measure(&root, Options { maximum_bytes: 64 << 20, receipt_bytes: 0, copies: 1 }, &mut || {}, &|| true).unwrap_err(), "cancelled");
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn capacity_overflow_aliases_and_invalid_options_are_refused() {
    let root = sandbox("refuse");
    std::fs::write(root.join("a"), vec![0u8; 200_000]).unwrap();
    let tight = Options { maximum_bytes: 262_144, receipt_bytes: 0, copies: 1 };
    assert!(measure(&root, tight, &mut || {}, &|| false).unwrap_err().contains("capacity exceeded"));
    assert!(measure(&root, Options { maximum_bytes: 0, receipt_bytes: 0, copies: 1 }, &mut || {}, &|| false).unwrap_err().contains("Invalid"));
    assert!(measure(&root, Options { maximum_bytes: 1 << 20, receipt_bytes: 0, copies: 3 }, &mut || {}, &|| false).unwrap_err().contains("Invalid"));
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink("a", root.join("alias")).unwrap();
        assert_eq!(measure(&root, Options { maximum_bytes: 1 << 24, receipt_bytes: 0, copies: 1 }, &mut || {}, &|| false).unwrap_err(), "Artifact physical owned tree required");
        std::fs::remove_file(root.join("alias")).unwrap();
        std::fs::hard_link(root.join("a"), root.join("b")).unwrap();
        assert_eq!(measure(&root, Options { maximum_bytes: 1 << 24, receipt_bytes: 0, copies: 1 }, &mut || {}, &|| false).unwrap_err(), "Artifact physical owned tree required");
    }
    let _ = std::fs::remove_dir_all(root);
}
