use super::*;
use std::cell::Cell;
use std::fs;
use std::path::PathBuf;

#[test]
fn task_cache_counts_physical_files_and_interrupts_scans() {
    let contract: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../../🏗️build/🔧️tools/🐙️semio/🧪️tests/task-status.json")).unwrap();
    let artifacts = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
    let root = artifacts.join(format!("task-usage-{}", std::process::id()));
    fs::create_dir_all(&root).unwrap();
    for case in contract["cases"].as_array().unwrap() {
        let path = root.join(case["id"].as_str().unwrap());
        fs::create_dir(&path).unwrap();
        for row in case["files"].as_array().unwrap() {
            let item = path.join(row["path"].as_str().unwrap());
            fs::create_dir_all(item.parent().unwrap()).unwrap();
            fs::write(item, row["content"].as_str().unwrap()).unwrap();
        }
        let workspace = Workspace::new(&path).unwrap();
        if let Some(links) = case["links"].as_array() {
            #[cfg(unix)]
            for link in links {
                std::os::unix::fs::symlink(link["target"].as_str().unwrap(), path.join(link["path"].as_str().unwrap())).unwrap();
                assert!(directory_usage(&workspace, "ac", 0, &|| false, &|_| {}).is_err());
            }
            #[cfg(not(unix))]
            let _ = links;
            continue;
        }
        let (entries, records) = directory_usage(&workspace, "ac", 0, &|| false, &|_| {}).unwrap();
        let (_, blobs) = directory_usage(&workspace, "cas", entries, &|| false, &|_| {}).unwrap();
        assert_eq!(entries, case["expected"]["entries"].as_u64().unwrap());
        assert_eq!(records + blobs, case["expected"]["bytes"].as_u64().unwrap());
        assert_eq!(directory_usage(&workspace, "ac", 0, &|| true, &|_| {}), Err(GraphReservationError::Cancelled));
    }
    let scan = root.join("scan");
    fs::create_dir(&scan).unwrap();
    for i in 0..270 { fs::write(scan.join(i.to_string()), []).unwrap(); }
    let stopped = Cell::new(false);
    assert_eq!(directory_usage(&Workspace::new(&root).unwrap(), "scan", 0, &|| stopped.get(), &|count| stopped.set(count >= 256)), Err(GraphReservationError::Cancelled));
    fs::remove_dir_all(root).unwrap();
}
