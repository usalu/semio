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

#[test]
fn original_kernel_inventory_respects_mapping_limit() {
    use serde_json::{json, Value};

    let corpus: Value = serde_json::from_str(include_str!("inventory.json")).unwrap();
    let root = corpus["root"].as_str().unwrap();
    let image = corpus["image"].as_str().unwrap();
    let device = corpus["device"].as_str().unwrap();
    for row in corpus["descendantBoundary"].as_array().unwrap() {
        let count = row["count"].as_u64().unwrap() as usize;
        let mut images = vec![json!({
            "image-path": image,
            "system-entities": [{ "mount-point": root, "dev-entry": device }],
        })];
        images.extend((0..count).map(|child| json!({
            "image-path": format!("/g/child-{child}/fixed.dmg"),
            "system-entities": [{
                "mount-point": format!("{root}/child-{child}"),
                "dev-entry": format!("/dev/disk{}", child + 100),
            }],
        })));
        let observed = MountedGraphRoster::read(&Value::Array(images).to_string(), root, image, device, &|| false);
        assert_eq!(observed.is_ok(), row["accept"].as_bool().unwrap(), "{count}");
        if let Ok(roster) = observed {
            assert_eq!(roster.descendants(), count);
        }
    }
}

#[test]
fn image_inventory_uses_fresh_bounded_windows() {
    use std::time::{Duration,Instant};
    let rows:serde_json::Value=serde_json::from_str(include_str!("window.json")).unwrap();
    let start=Instant::now();
    let bound:u64=serde_json::from_str::<serde_json::Value>(include_str!("../../../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧹️cleanup/🎛️command/🧬️schema/🔣️.json")).unwrap()["definitions"]["Protocol"]["const"]["maximumInventoryMilliseconds"].as_u64().unwrap();
    for row in rows.as_array().unwrap(){
        let at=|value:u64|start+Duration::from_millis(value);
        let actual=inventory_window(at(row["now"].as_u64().unwrap()),row["lifetime"].as_u64().map(at),bound).map(|time|time.duration_since(start).as_millis() as u64);
        assert_eq!(actual,row["expected"].as_u64(),"{}",row["id"]);
    }
}
