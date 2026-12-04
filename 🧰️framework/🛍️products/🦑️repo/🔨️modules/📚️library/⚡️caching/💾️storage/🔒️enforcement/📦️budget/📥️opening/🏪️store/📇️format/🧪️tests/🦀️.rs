use crate::{GraphFormatPlan, StoreIdentity};

#[test]
fn format_decisions_follow_the_portable_corpus() {
    let corpus: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    for row in corpus["cases"].as_array().unwrap() {
        let kind = row["marker"].as_str().unwrap();
        let image = StoreIdentity { root: (1, 2), backing: (if kind == "reboot" { 7 } else { 1 }, 3), backing_bytes: 9 };
        let mut marker = serde_json::json!({"version":1,"partition":"graph","format":"graph-records-v3","snapshotVersion":2,"recordEncoding":"gzip","backing":"3:9"});
        match kind {
            "missing" | "current" | "reboot" => (),
            "old" => marker["snapshotVersion"] = 1.into(),
            "foreign-format" => marker["format"] = "other".into(),
            "foreign-backing" => marker["backing"] = "4:9".into(),
            "extra" => marker["extra"] = true.into(),
            other => panic!("unknown graph marker {other}"),
        }
        let text = marker.to_string();
        let names: Vec<_> = row["entries"].as_array().unwrap().iter().map(|name| name.as_str().unwrap()).collect();
        let plan = image.graph_format((kind != "missing").then_some(text.as_str()), row["allocationCount"].as_u64().unwrap(), &names, &|| false).unwrap();
        assert_eq!(plan == GraphFormatPlan::Discard, row["discard"].as_bool().unwrap(), "{row}");
        assert_eq!(plan == GraphFormatPlan::Initialize, row["initialize"].as_bool().unwrap(), "{row}");
    }
}

#[test]
fn bounded_marker_reads_recheck_the_original_store() {
    use crate::{GraphMarker, StoreIdentityError};
    use std::{fs, path::PathBuf};
    let rows: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/marker-read.json")).unwrap();
    let scratch = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
    let home = scratch.join(format!("graph-marker-{}", std::process::id()));
    fs::create_dir(&home).unwrap();
    let backing = home.join("fixed.img");
    fs::write(&backing, [1; 16]).unwrap();
    for row in rows.as_array().unwrap() {
        let case = row["case"].as_str().unwrap();
        let root = home.join(case);
        fs::create_dir(&root).unwrap();
        let marker = root.join("format.json");
        let original = StoreIdentity::observe(&root, &backing, &|| false).unwrap();
        let data = serde_json::json!({"version":1,"partition":"graph","format":"graph-records-v3","snapshotVersion":2,"recordEncoding":"gzip","backing":format!("{}:16",original.backing.1)}).to_string();
        match case {
            "absent" | "cancelled" => (),
            "current" => fs::write(&marker, data).unwrap(),
            "foreign" => fs::write(&marker, "{}").unwrap(),
            "malformed" => fs::write(&marker, "{").unwrap(),
            "invalid-utf8" => fs::write(&marker, [255]).unwrap(),
            "oversize" => fs::write(&marker, [32; 2049]).unwrap(),
            "directory" => fs::create_dir(&marker).unwrap(),
            "hardlink" => { fs::write(&marker, data).unwrap(); fs::hard_link(&marker, root.join("alias")).unwrap(); }
            other => panic!("unknown marker case {other}"),
        }
        let outcome = match original.read_graph_marker(&root, &backing, &|| case == "cancelled") {
            Ok(GraphMarker::Current) => "current",
            Ok(GraphMarker::Missing) => "missing",
            Ok(GraphMarker::Discard) => "discard",
            Err(StoreIdentityError::Cancelled) => "cancelled",
            Err(_) => "refused",
        };
        assert_eq!(outcome, row["outcome"].as_str().unwrap(), "{case}");
    }
    fs::remove_dir_all(home).unwrap();
}
