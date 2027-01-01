//! 🧪️ The native inventory and delta retain only declared root Cargo configuration.
use super::*;

#[test]
fn cargo_configuration_scan_and_delta() {
    let fixture: Value = serde_json::from_str(include_str!("../../🧪️tests/🦀️root-config/🔣️.json")).unwrap();
    let base = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
    let root = base.join(format!("snapshot-cargo-{}-{}", std::process::id(), std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
    fs::create_dir_all(&root).unwrap();
    let result = std::panic::catch_unwind(|| {
        for (name, value) in fixture["files"].as_object().unwrap() {
            let path = root.join(name); fs::create_dir_all(path.parent().unwrap()).unwrap(); fs::write(path, value.as_str().unwrap()).unwrap();
        }
        assert_eq!(protocol()["argument"], "--inventory-source-snapshot-v2");
        assert_eq!(protocol()["deltaArgument"], "--inventory-source-delta-v2");
        let staging = fixture["inventoryRequests"]["staging"].as_str().unwrap();
        let authored = fixture["inventoryRequests"]["authored"].as_str().unwrap();
        fs::write(root.join(staging), "replica intermediate").unwrap();
        fs::write(root.join(authored), "authored input").unwrap();
        let request = json!({"version":fixture["inventoryRequests"]["current"],"root":root,"roots":["crates"],"rustRoots":[],"rootInputs":fixture["rootInputs"],"excludedSegments":[],"heavyMembers":[]});
        let collect = |baseline: Option<&Baseline<'_>>| {
            let mut output = Vec::new();
            scan(&request, Stream { baseline, output: &mut output, bytes: 0, count: 0, deadline: Instant::now()+Duration::from_secs(30) }, &||false).unwrap();
            String::from_utf8(output).unwrap().lines().skip(1).filter_map(|line|serde_json::from_str::<Value>(line).ok()).filter(|row|row.is_array()).collect::<Vec<_>>()
        };
        assert!(REQUEST.validate_json(&request.to_string()).is_ok());
        let mut previous = request.clone();
        previous["version"] = fixture["inventoryRequests"]["prior"].clone();
        assert!(REQUEST.validate_json(&previous.to_string()).is_err());
        let rows = collect(None);
        let names: HashSet<&str> = rows.iter().filter_map(|row|row[0].as_str()).collect();
        for name in strings(&fixture["rootInputs"]) { assert!(names.contains(name)); }
        assert!(!names.contains(".cargo/credentials.toml"));
        assert!(!names.contains(staging));
        assert!(names.contains(authored));
        let mut entries = serde_json::Map::new();
        for row in &rows {
            let path=row[0].as_str().unwrap();let fingerprint=format!("{}:{}:{}:{}:{}",row[1].as_str().unwrap(),row[2].as_str().unwrap(),row[3].as_str().unwrap(),if row[4].as_bool().unwrap() { 'x' } else { '-' },row[5].as_str().unwrap_or(""));
            entries.insert(path.to_owned(),json!([fingerprint,"hash"]));
        }
        let bytes=serde_json::to_vec(&json!({"version":1,"open":false,"entries":entries})).unwrap();let baseline=Baseline::read(&bytes,None).unwrap();
        fs::remove_file(root.join(".cargo/config")).unwrap();fs::write(root.join(".cargo/config.toml"),"changed-config-bytes").unwrap();
        let delta=collect(Some(&baseline));let changed:HashSet<&str>=delta.iter().filter_map(|row|row[0].as_str()).collect();
        assert!(changed.contains(".cargo/config"));assert!(changed.contains(".cargo/config.toml"));assert!(!changed.contains(".cargo/credentials.toml"));
    });
    fs::remove_dir_all(&root).unwrap(); if let Err(panic)=result { std::panic::resume_unwind(panic); }
}
