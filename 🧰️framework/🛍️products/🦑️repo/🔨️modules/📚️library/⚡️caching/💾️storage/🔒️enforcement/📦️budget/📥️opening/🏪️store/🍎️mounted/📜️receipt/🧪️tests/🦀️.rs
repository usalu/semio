use super::*;

#[test]
fn original_mounted_receipt_bindings() {
    let source: serde_json::Value = serde_json::from_str(include_str!("bindings.json")).unwrap();
    for row in source["cases"].as_array().unwrap() {
        let p = &row["physical"];
        let num = |field: &str| p[field].as_u64().unwrap();
        let yes = |field: &str| p[field].as_bool().unwrap();
        let facts = PhysicalBinding {
            folder: yes("folderDirectory").then_some(num("folderDev")),
            backing: (yes("backingRegular") && num("backingLinks") == 1).then_some((num("backingDev"),num("backingIno"),num("backingSize"))),
            mounted: yes("mountDirectory").then_some((num("mountDev"),num("filesystemBytes"))),
            ancestors: p["ancestors"].as_array().unwrap().iter().map(|n| n.as_str().unwrap().parse().unwrap()).collect(),
            receipt_bytes: num("receiptBytes"),
            receipt_stable: yes("receiptSingleLink") && p["receiptStampBefore"] == p["receiptStampAfter"],
        };
        let request = &row["request"];
        let result = facts.validate(&row["receipt"].to_string(), request["filesystemBytes"].as_u64().unwrap(),
            request["maximumPhysicalBytes"].as_u64().unwrap(), &|| yes("cancelled"));
        assert_eq!(result.is_ok(),row["accept"].as_bool().unwrap(),"{}",row["id"]);
    }
}
