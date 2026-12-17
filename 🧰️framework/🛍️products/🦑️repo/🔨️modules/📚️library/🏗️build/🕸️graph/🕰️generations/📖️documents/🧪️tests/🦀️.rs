use super::*;
use semio_framework_io_base64::base64_standard_decode;
use std::collections::BTreeMap;

#[test]
fn unsupported_reason_comparison_preserves_the_recorded_reason() {
    assert_eq!(unsupported("stale-for-output"),HeadError::Unsupported);
    assert!(unsupported_reason_is("stale-for-output"));
    assert!(!unsupported_reason_is("other"));
    assert_eq!(take_unsupported_reason(),"stale-for-output");
    assert!(!unsupported_reason_is("stale-for-output"));
}

#[test]
fn retained_sealed_current_corpus() {
    let source: serde_json::Value = serde_json::from_str(include_str!("material.json")).unwrap();
    let cases: serde_json::Value = serde_json::from_str(include_str!("cases.json")).unwrap();
    let bytes = |s: &serde_json::Value| base64_standard_decode(s.as_str().unwrap()).unwrap();
    let pointer = bytes(&source["pointer"]);
    let manifest = bytes(&source["manifest"]);
    let fields: serde_json::Value = serde_json::from_slice(&manifest).unwrap();
    let digest = semio_framework_hash::sha256_hex(&manifest);
    let global = fields["global"].as_str().unwrap();
    let unavailable = fields["owners"]["p1"]["fragment"].as_str().unwrap();
    let manifest_path = format!("m/{digest}.json");
    let fragment = |digest:&str| format!("o/{digest}.json.br");
    for case in cases["cases"].as_array().unwrap() {
        let mut files = BTreeMap::from([("current.json".to_owned(),pointer.clone()),(manifest_path.clone(),manifest.clone())]);
        for (hash,row) in source["fragments"].as_object().unwrap() { files.insert(fragment(hash),bytes(row)); }
        let mut identity = source["identity"].as_str().unwrap();
        let mut implementation = fields["implementation"].as_str().unwrap();
        match case["mutation"].as_str().unwrap() {
            "none" => (),
            "missing-pointer" => { files.remove("current.json"); }
            "invalidate-pointer" => { files.insert("current.json".into(),br#"{"version":1,"generation":1,"manifest":null,"parent":null}"#.to_vec()); }
            "missing-manifest" => { files.remove(&manifest_path); }
            "corrupt-manifest" => { files.get_mut(&manifest_path).unwrap().push(b' '); }
            "identity" => identity = "different",
            "implementation" => implementation = "different",
            "missing-global" => {files.remove(&fragment(global));}
            "corrupt-global" => {files.get_mut(&fragment(global)).unwrap().push(0);}
            "missing-unavailable" => {files.remove(&fragment(unavailable));}
            "corrupt-unavailable" => {files.get_mut(&fragment(unavailable)).unwrap().push(0);}
            other => panic!("unknown mutation {other}"),
        }
        let outcome = read_with(identity,implementation,&||false,&mut |path,_,visitor| {
            if let Some(bytes) = files.get(path) { visitor(bytes); Ok(true) } else { Ok(false) }
        });
        let name = match outcome {
            Ok(head) if head.stale => "served-stale", Ok(_) => "served-current",
            Err(HeadError::NoLocalGeneration) => "GENERATION_NONE_SEALED",
            Err(HeadError::Corrupt) => "GENERATION_CORRUPT",
            Err(HeadError::Incomplete) => "GENERATION_INCOMPLETE",
            Err(other) => panic!("unexpected {other:?}"),
        };
        assert_eq!(name,case["expected"].as_str().unwrap(),"{}",case["id"]);
    }
}

#[test]
fn rejects_empty_owner_and_unsorted_edge_reads() {
    let source: serde_json::Value = serde_json::from_str(include_str!("material.json")).unwrap();
    let bytes = base64_standard_decode(source["manifest"].as_str().unwrap()).unwrap();
    let original: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    let mut invalid = original.clone();
    let owners = invalid["owners"].as_object_mut().unwrap();
    let owner = owners.remove("p0").unwrap();
    owners.insert(String::new(), owner);
    assert_eq!(decode_manifest(&serde_json::to_vec(&invalid).unwrap(), &|| false).err(), Some(HeadError::Corrupt));
    invalid = original;
    invalid["owners"]["p0"]["reads"] = serde_json::json!({"paths": ["z", "a"]});
    assert_eq!(decode_manifest(&serde_json::to_vec(&invalid).unwrap(), &|| false).err(), Some(HeadError::Corrupt));
}

#[path = "document-cases.rs"]
mod document_cases;

#[test]
fn reset_plan_uses_shared_inventory_and_pointer_contracts() {
    use serde_json::{json, Value};
    let fixture: Value = serde_json::from_str(include_str!("../../../../🧪️tests/🧫️fixtures/🕸️graph/🔣️.json")).unwrap();
    let reset = &fixture["graphReset"];
    let entries: Vec<Value> = reset["files"].as_array().unwrap().iter().filter(|name| !name.as_str().unwrap().contains('/'))
        .map(|name| json!({"name":name,"kind":"file","links":1,"bytes":0,"device":1})).collect();
    let contract: Value = serde_json::from_str(include_str!("../../../../🧬️schema/🗑️reset.json")).unwrap();
    let mut request = json!({"version":1,"operation":"reset-plan","contract":contract,"inventory":{"device":1,"entries":entries},"pointer":null});
    let run = |value:&Value| project_reset(&value.to_string(),75,&||false);
    let plan: Value = serde_json::from_slice(&run(&request).unwrap()).unwrap();
    assert_eq!(plan["plan"]["selected"],reset["removed"]);
    assert_eq!(plan["plan"]["pointer"],json!({"version":1,"generation":0,"manifest":null,"parent":null,"reason":"reset"}));
    request["pointer"] = json!({"version":1,"generation":7,"manifest":"a".repeat(64),"parent":null});
    let plan: Value = serde_json::from_slice(&run(&request).unwrap()).unwrap();
    assert_eq!(plan["plan"]["pointer"],json!({"version":1,"generation":8,"manifest":null,"parent":"a".repeat(64),"reason":"reset"}));
    for mutation in reset["invalid"].as_array().unwrap() {
        let mut bad = request.clone();
        for (key,value) in mutation.as_object().unwrap() { bad["inventory"]["entries"][0][key] = value.clone(); }
        assert_eq!(run(&bad),Err(75));
    }
    let mut changed = request.clone();
    changed["contract"]["properties"]["device"]["minimum"] = json!(1);
    assert_eq!(run(&changed),Err(75));
    assert_eq!(project_reset(&request.to_string(),75,&||true),Err(130));
}

#[test]
fn a_missing_partition_image_is_named_in_both_languages_and_every_store_refusal_has_a_message() {
    use semio_framework_repo_cache_custody::{GraphReservationError, UnavailableCheck};
    let missing = GraphReservationError::ImageMissing("products").reason();
    assert_eq!(missing, "store-ImageMissing:products");
    assert_eq!(public_catalogue::unsupported_reason("en", &missing), "partition image `products` is missing on this machine");
    assert_eq!(public_catalogue::unsupported_reason("de", &missing), "das Partitions-Image `products` fehlt auf dieser Maschine");
    assert_eq!(GraphReservationError::Unavailable(UnavailableCheck::RecordShape).reason(), "store-Unavailable:record-shape");
    for check in UnavailableCheck::ALL {
        let code = GraphReservationError::Unavailable(check).reason();
        assert_eq!(code, format!("store-Unavailable:{}", check.name()));
        for language in ["en", "de"] {
            let text = public_catalogue::unsupported_reason(language, &code);
            assert!(text != code && text != public_catalogue::unsupported_reason(language, "store-Unavailable"), "{code} {language}");
        }
    }
    assert_eq!(public_catalogue::unsupported_reason("en", "store-Unavailable:record-shape"), "a storage record of the graph partition has an unexpected shape");
    for error in [GraphReservationError::Unavailable(UnavailableCheck::Identity), GraphReservationError::LeaseBusy] {
        for language in ["en", "de"] { assert_ne!(public_catalogue::unsupported_reason(language, &error.reason()), error.reason(), "{error:?} {language}"); }
    }
}
