use super::{native_archive::select_ids, VersionProbe, TABLE};
use serde_json::Value;

#[test]
fn native_version_probes_follow_the_shared_contract_vectors() {
    let contract: Value = serde_json::from_str(include_str!("native-version.json")).unwrap();
    let selected = TABLE["tools"].as_array().unwrap().iter().filter_map(|row| {
        let id = row["id"].as_str().unwrap();
        VersionProbe::select(&TABLE, id).map(|_| id)
    }).collect::<Vec<_>>();
    assert_eq!(serde_json::json!(selected), contract["selected"]);
    for row in contract["requests"].as_array().unwrap() {
        let args: Vec<String> = serde_json::from_value(row["argv"].clone()).unwrap();
        assert_eq!(serde_json::json!(select_ids(&args, "--lang")), row["ids"], "{row}");
    }
    for row in contract["probes"].as_array().unwrap() {
        let probe = VersionProbe::select(&TABLE, row["id"].as_str().unwrap()).unwrap();
        let found = probe.pattern.find(row["output"].as_str().unwrap());
        assert_eq!(serde_json::json!(found), row["found"], "{row}");
    }
    let mut altered = TABLE.clone();
    let uv = altered["tools"].as_array_mut().unwrap().iter_mut().find(|row| row["id"] == "uv").unwrap();
    uv["locate"][0]["tool"] = Value::String("go".into());
    assert!(VersionProbe::select(&altered, "uv").is_none());
}
