//! 🧪️ Each materialized buffer and image is charged before the package copies it.
use super::*;
use serde_json::{Value, json};

#[test]
fn shared_sidecars_and_inline_resources_cannot_amplify_the_package_budget() {
    let law: Value = serde_json::from_str(include_str!("expansion.json")).unwrap();
    let mime = law["mime"].as_str().unwrap();
    for case in law["cases"].as_array().unwrap() {
        let bytes: Vec<u8> = case["resource"].as_array().unwrap().iter()
            .map(|value| value.as_u64().unwrap() as u8).collect();
        let name = case["name"].as_str().unwrap();
        let count = case["references"].as_u64().unwrap_or(0) as usize;
        let images = case["images"].as_u64().unwrap_or(0) as usize;
        let inline = case["inline"].as_str();
        let mut buffers = vec![json!({"byteLength": bytes.len(), "uri": "shared.bin"}); count];
        if let Some(uri) = inline {
            buffers.push(json!({"byteLength": 3, "uri": uri}));
        }
        let document = json!({
            "asset": { "version": "2.0" },
            "buffers": buffers,
            "images": vec![json!({"uri": "shared.bin", "mimeType": mime}); images],
        });
        let entries = BTreeMap::from([
            ("scene.gltf".to_string(), document.to_string().into_bytes()),
            ("shared.bin".to_string(), bytes.clone()),
        ]);
        let outcome = assemble(entries, case["limit"].as_u64().unwrap() as usize);
        if case["accepted"].as_bool().unwrap() {
            let snapshot = outcome.expect(name);
            assert!(snapshot.buffers.iter().all(|buffer| *buffer == bytes));
            assert!(snapshot.document.images.iter().all(|image| image.uri.as_deref() == Some(try_encode_data_uri(mime, &bytes).unwrap().as_str())));
        } else {
            assert_eq!(outcome.err().expect(name).code, "package-too-large");
        }
    }
}

#[test]
fn single_allocation_encoding_matches_the_neutral_data_uri_corpus() {
    let law: Value = serde_json::from_str(include_str!("expansion.json")).unwrap();
    let mime = law["mime"].as_str().unwrap();
    let seed: Vec<u8> = law["encodingSeed"].as_array().unwrap().iter()
        .map(|value| value.as_u64().unwrap() as u8).collect();
    for case in law["encodings"].as_array().unwrap() {
        let count = case["bytes"].as_u64().unwrap() as usize;
        let bytes: Vec<u8> = seed.iter().copied().cycle().take(count).collect();
        let uri = try_encode_data_uri(mime, &bytes).unwrap();
        let payload = uri.split_once(',').unwrap().1;
        assert_eq!(uri.len(), case["length"].as_u64().unwrap() as usize);
        assert!(payload.starts_with(case["start"].as_str().unwrap()));
        assert!(payload.ends_with(case["end"].as_str().unwrap()));
        assert_eq!(crate::standards::v2_0::subsets::any::io::decode_data_uri(&uri).unwrap(), bytes);
    }
}


#[test]
fn package_applies_exact_decoded_budget_before_resolving_inline_buffers() {
    let law: Value = serde_json::from_str(include_str!("expansion.json")).unwrap();
    for case in law["inlineBudgets"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let uri = case["uri"].as_str().unwrap();
        let document = json!({
            "asset": { "version": "2.0" },
            "buffers": [{ "byteLength": 3, "uri": uri }],
        });
        let mut bytes: Vec<u8> = serde_json::from_value(law["utf8Bom"].clone()).unwrap();
        bytes.extend_from_slice(document.to_string().as_bytes());
        let ordinary = crate::standards::v2_0::subsets::any::io::import::parse_gltf_document(&bytes).unwrap();
        let entries = BTreeMap::from([("scene.gltf".to_string(), bytes)]);
        let result = assemble(entries, case["resourceLimit"].as_u64().unwrap() as usize);
        if case["accepted"].as_bool().unwrap() {
            let snapshot = result.expect(name);
            let expected: Vec<u8> = serde_json::from_value(case["decoded"].clone()).unwrap();
            assert_eq!(snapshot.buffers, vec![expected], "{name}");
            assert_eq!(snapshot.buffers, ordinary.buffers, "{name}");
            assert_eq!(snapshot.document.buffers[0].uri.as_deref(), Some(uri), "{name}");
        } else {
            assert_eq!(result.err().expect(name).code, "package-too-large");
        }
    }
}


#[test]
fn package_addresses_use_only_the_relative_path_of_a_resource_uri() {
    let law: Value = serde_json::from_str(include_str!("resource-paths.json")).unwrap();
    let base = law["base"].as_str().unwrap();
    let buffer = vec![1, 2, 3];
    for case in law["cases"].as_array().unwrap() {
        let uri = case["uri"].as_str().unwrap();
        let resolved = resource_path(base, uri).unwrap();
        let expected = case["path"].as_str();
        assert_eq!(resolved.as_deref(), expected, "{uri}");
        if let Some(path) = expected {
            let model = json!({
                "asset": { "version": "2.0" },
                "buffers": [{ "byteLength": 3, "uri": uri }],
            });
            let entries = BTreeMap::from([
                (format!("{base}/scene.gltf"), model.to_string().into_bytes()),
                (path.to_owned(), buffer.clone()),
            ]);
            let snapshot = assemble(entries, MAX_UNPACKED_BYTES).unwrap();
            assert_eq!(snapshot.buffers[0], buffer, "{uri}");
            assert!(snapshot.document.buffers[0].uri.is_none(), "{uri}");
        }
    }
}
