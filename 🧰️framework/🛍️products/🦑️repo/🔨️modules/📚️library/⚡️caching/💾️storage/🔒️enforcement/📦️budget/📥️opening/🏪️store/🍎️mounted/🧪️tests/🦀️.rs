use super::*;

#[test]
fn original_kernel_inventory_cases() {
    let corpus: serde_json::Value = serde_json::from_str(include_str!("inventory.json")).unwrap();
    for row in corpus["cases"].as_array().unwrap() {
        let json = row["images"].to_string();
        let response = MountedGraphRoster::read(&json, corpus["root"].as_str().unwrap(), corpus["image"].as_str().unwrap(),
            corpus["device"].as_str().unwrap(), &|| false);
        assert_eq!(response.is_ok(), row["accept"].as_bool().unwrap(), "{}", row["id"]);
        if let Ok(roster) = response {
            assert_eq!(roster.descendants.len(), row["descendants"].as_array().unwrap().len());
            for item in row["descendants"].as_array().unwrap() {
                let mount = &roster.descendants[item["root"].as_str().unwrap()];
                assert_eq!(mount.0, item["image"].as_str().unwrap());
                assert_eq!(mount.1, item["device"].as_str().unwrap());
            }
        }
    }
}
