use super::{REPARSE_POINT, observed_mode};

#[test]
fn windows_descriptor_modes_follow_the_portable_corpus() {
    let rows: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    for row in rows["modes"].as_array().unwrap() {
        let attributes = row["attributes"].as_u64().unwrap() as u32;
        assert_eq!(attributes & REPARSE_POINT != 0, row["reparse"].as_bool().unwrap(), "{row}");
        if let Some(expected) = row["mode"].as_u64() {
            assert_eq!(observed_mode(attributes), expected as u32, "{row}");
        }
    }
}

#[cfg(windows)]
#[test]
fn restored_write_time_cannot_hide_a_changed_physical_record() {
    use crate::{IndexedRead, Workspace};
    use std::{fs, path::PathBuf, thread, time::Duration};

    let scratch = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
    let home = scratch.join(format!("original-windows-stamp-{}", std::process::id()));
    fs::create_dir(&home).unwrap();
    let path = home.join("entry");
    fs::write(&path, b"prior").unwrap();
    let workspace = Workspace::new(&home).unwrap();
    let prior = workspace.entry_facts("entry", &|| false).unwrap().unwrap();
    thread::sleep(Duration::from_millis(20));
    fs::write(&path, b"after").unwrap();
    let writer = fs::File::options().write(true).open(&path).unwrap();
    writer.set_times(fs::FileTimes::new().set_modified(prior.modified.unwrap())).unwrap();
    drop(writer);
    let after = workspace.entry_facts("entry", &|| false).unwrap().unwrap();
    assert_eq!(prior.physical_identity(), after.physical_identity());
    assert_eq!(prior.byte_length(), after.byte_length());
    assert_eq!(prior.modified, after.modified);
    assert_eq!(workspace.observe_entry_bytes("entry", 5, &prior, &|| false, &mut |_| {}).unwrap(), IndexedRead::Stale);
    drop(workspace);
    fs::remove_dir_all(&home).unwrap();
}
