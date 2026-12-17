use super::*;
use serde_json::Value;
use std::cell::Cell;

fn none(_: &str) -> Option<String> { None }

fn scratch(label: &str) -> PathBuf {
    let directory = std::env::temp_dir().join(format!("semio-reporting-{label}-{}-{}", std::process::id(), nonce()));
    fs::create_dir_all(directory.join(".cache/b/o/m")).unwrap();
    directory
}

#[test]
fn names_agree_with_the_language_agnostic_corpus() {
    let corpus: Value = serde_json::from_str(include_str!("🧮️names/🔣️.json")).unwrap();
    for row in corpus["names"].as_array().unwrap() {
        let name = row["name"].as_str().unwrap();
        assert_eq!(admit_name(name).is_ok(), row["accepted"].as_bool().unwrap(), "{name:?}");
    }
}

#[test]
fn the_length_bounds_of_a_name_are_exact() {
    let stem = |count: usize| format!("a{}.json", "b".repeat(count - 1));
    assert!(admit_name(&stem(64)).is_ok());
    assert!(admit_name(&stem(65)).is_err());
    assert_eq!(stem(64).len(), 69);
}

#[test]
fn encoding_is_byte_identical_to_the_javascript_reencoding() {
    let vectors: Value = serde_json::from_str(include_str!("🧫️fixtures/📝️encoding/🔣️.json")).unwrap();
    for row in vectors["encoding"].as_array().unwrap() {
        let text = row["text"].as_str().unwrap();
        match (row.get("ok"), row.get("error")) {
            (Some(ok), None) => assert_eq!(encode(text).unwrap(), ok.as_str().unwrap(), "{text:?}"),
            (None, Some(_)) => assert!(encode(text).is_err(), "{text:?}"),
            _ => unreachable!(),
        }
    }
}

#[test]
fn a_report_is_published_atomically_and_replaces_its_predecessor() {
    let root = scratch("publish");
    let first = publish(&root, "one.json", "{\"b\":1,\"a\":[]}", &none, &|| false).unwrap();
    assert_eq!(first, root.join(".cache/b/o/m/reports/one.json"));
    assert_eq!(fs::read_to_string(&first).unwrap(), "{\n  \"b\": 1,\n  \"a\": []\n}\n");
    publish(&root, "one.json", "[1]", &none, &|| false).unwrap();
    assert_eq!(fs::read_to_string(&first).unwrap(), "[\n  1\n]\n");
    let names: Vec<String> = fs::read_dir(root.join(".cache/b/o/m/reports")).unwrap().map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned()).collect();
    assert_eq!(names, ["one.json"]);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn retention_keeps_the_newest_reports_and_removes_stale_temporaries() {
    let root = scratch("retention");
    let directory = root.join(".cache/b/o/m/reports");
    fs::create_dir_all(&directory).unwrap();
    for index in 0..MAXIMUM_REPORTS + 2 {
        fs::write(directory.join(format!("old-{index:03}.json")), "{}\n").unwrap();
        std::thread::sleep(std::time::Duration::from_millis(2));
    }
    fs::write(directory.join("torn.json~0123abcd"), "partial").unwrap();
    publish(&root, "new.json", "{}", &none, &|| false).unwrap();
    let mut names: Vec<String> = fs::read_dir(&directory).unwrap().map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned()).collect();
    names.sort();
    assert_eq!(names.len(), MAXIMUM_REPORTS);
    assert!(names.contains(&"new.json".to_owned()) && !names.contains(&"old-000.json".to_owned()) && !names.contains(&"old-001.json".to_owned()) && !names.contains(&"old-002.json".to_owned()));
    assert!(names.contains(&"old-003.json".to_owned()) && !names.iter().any(|name| name.contains('~')));
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn refusals_leave_the_store_untouched() {
    let root = scratch("refusals");
    assert!(publish(&root, "bad/name.json", "{}", &none, &|| false).is_err());
    assert!(publish(&root, "ok.json", "{", &none, &|| false).is_err());
    assert!(!root.join(".cache/b/o/m/reports").exists());
    let unprovisioned = std::env::temp_dir().join(format!("semio-reporting-bare-{}", std::process::id()));
    fs::create_dir_all(&unprovisioned).unwrap();
    let refusal = publish(&unprovisioned, "ok.json", "{}", &none, &|| false).unwrap_err();
    assert!(refusal.render(Some("de")).contains("nicht eingerichtet") && refusal.render(None).contains(" / "));
    fs::remove_dir_all(unprovisioned).unwrap();
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn cancellation_stops_before_removing_a_report() {
    let root = scratch("cancel");
    let directory = root.join(".cache/b/o/m/reports");
    fs::create_dir_all(&directory).unwrap();
    for index in 0..MAXIMUM_REPORTS { fs::write(directory.join(format!("old-{index:03}.json")), "{}\n").unwrap(); }
    let asked = Cell::new(0);
    let result = publish(&root, "new.json", "{}", &none, &|| { asked.set(asked.get() + 1); true });
    assert!(result.is_err() && asked.get() == 1);
    assert_eq!(fs::read_dir(&directory).unwrap().count(), MAXIMUM_REPORTS);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn the_declared_limits_are_the_authored_policy() {
    let policy: Value = serde_json::from_str(include_str!("../🔣️policy.json")).unwrap();
    let schema: Value = serde_json::from_str(include_str!("../🧬️schema/🔣️.json")).unwrap();
    assert_eq!(schema["definitions"]["Publication"]["const"]["maximumDirectoryEntries"], MAXIMUM_DIRECTORY_ENTRIES);
    assert_eq!(schema["definitions"]["Publication"]["const"]["maximumPathUnits"], MAXIMUM_PATH_UNITS);
    let absolute = if cfg!(windows) { "C:\\" } else { "/" };
    let path = |length| PathBuf::from(format!("{absolute}{}.json", "a".repeat(length - absolute.len() - 5)));
    assert!(fits_path(&path(256)) && !fits_path(&path(257)));
    assert_eq!(schema["definitions"]["Publication"]["const"]["writerFile"], WRITER_FILE);
    assert_eq!(schema["definitions"]["Publication"]["const"]["busy"]["en"], WRITER_BUSY.0);
    assert_eq!(schema["definitions"]["Publication"]["const"]["busy"]["de"], WRITER_BUSY.1);
    assert_eq!((policy["maximumReportBytes"].as_u64(), policy["maximumRetainedBytes"].as_u64(), policy["maximumReports"].as_u64()), (Some(MAXIMUM_REPORT_BYTES as u64), Some(MAXIMUM_RETAINED_BYTES), Some(MAXIMUM_REPORTS as u64)));
}


#[test]
fn a_cancelled_publication_keeps_the_shared_report_fixture() {
    let source: Value = serde_json::from_str(include_str!("cancellation.json")).unwrap();
    for row in source["cases"].as_array().unwrap() {
        let root = scratch(row["name"].as_str().unwrap());
        let directory = root.join(".cache/b/o/m/reports");
        let initial = row["initial"].as_array().unwrap();
        if !initial.is_empty() { fs::create_dir(&directory).unwrap(); }
        for name in initial { fs::write(directory.join(name.as_str().unwrap()), b"prior").unwrap(); }
        let cancelled = row["cancelled"].as_bool().unwrap();
        let result = publish(&root, "new.json", "{}", &none, &|| cancelled && (row["duringWrite"] != true
            || fs::read_dir(&directory).unwrap().filter_map(Result::ok)
                .any(|entry| entry.file_name().to_string_lossy().starts_with("new.json~"))));
        assert_eq!(result.is_err(), cancelled, "{row}");
        let mut files = fs::read_dir(&directory).into_iter().flatten()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned()).collect::<Vec<_>>();
        files.sort();
        assert_eq!(serde_json::to_value(&files).unwrap(), row["remaining"]);
        if cancelled {
            for name in files { assert_eq!(fs::read(directory.join(name)).unwrap(), b"prior"); }
        }
        fs::remove_dir_all(root).unwrap();
    }
}

#[cfg(unix)]
#[test]
fn report_publisher_refuses_a_directory_link() {
    let root = scratch("link");
    let other = root.join("other");
    fs::create_dir(&other).unwrap();
    std::os::unix::fs::symlink(&other, root.join(".cache/b/o/m/reports")).unwrap();
    let result = publish(&root, "new.json", "{}", &none, &|| false);
    assert!(result.unwrap_err().en.contains("Physical report directory"));
    assert_eq!(fs::read_dir(&other).unwrap().count(), 0);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn the_shared_report_writer_keeps_an_active_publication() {
    let root = scratch("busy-writer");
    let store = root.join(".cache/b/o/m");
    let directory = store.join("reports");
    fs::create_dir(&directory).unwrap();
    let pending = directory.join("active.json~0123abcd");
    fs::write(&pending, "active").unwrap();
    let held = OpenOptions::new().read(true).write(true).create_new(true).open(store.join(WRITER_FILE)).unwrap();
    held.try_lock().unwrap();
    assert_eq!(publish(&root, "new.json", "{}", &none, &|| false).unwrap_err().en, WRITER_BUSY.0);
    assert_eq!(fs::read_to_string(&pending).unwrap(), "active");
    assert!(!directory.join("new.json").exists());
    drop(held);
    publish(&root, "new.json", "{}", &none, &|| false).unwrap();
    assert!(directory.join("new.json").is_file() && !pending.exists());
    fs::remove_dir_all(root).unwrap();
}

#[test]
#[ignore = "requires an independently held script writer lock"]
fn external_report_writer_excludes_native_publication() {
    let root = PathBuf::from(std::env::var_os("SEMIO_REPORT_TEST_EXTERNAL_LOCK_ROOT").unwrap());
    let directory = root.join(".cache/b/o/m/reports");
    let pending = directory.join("active.json~0123abcd");
    assert_eq!(publish(&root, "new.json", "{}", &none, &|| false).unwrap_err().en, WRITER_BUSY.0);
    assert_eq!(fs::read_to_string(pending).unwrap(), "script-writer");
    assert!(!directory.join("new.json").exists());
}
