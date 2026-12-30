//! ⚖️ The shared resolution cases against the native resolver.
use super::*;

#[test]
fn the_access_is_resolved_as_the_shared_cases_say() {
    let fixture = parse(include_bytes!("🔣️cases.json"));
    for (index, case) in fixture["resolutions"].as_array().expect("cases").iter().enumerate() {
        let name = case["name"].as_str().expect("name");
        let root = std::env::temp_dir().join(format!("cache-client-{}-{index}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        if let Some(copy) = case["copy"].as_object() {
            let mut copy = copy.clone();
            copy.insert("fetchedAtMs".to_owned(), facts::now_milliseconds().into());
            copy.insert("checkedAtMs".to_owned(), facts::now_milliseconds().into());
            std::fs::create_dir_all(root.join(".cache/f")).expect("directory");
            std::fs::write(root.join(".cache/f/cache-facts.json"), json::to_string(&Value::Object(copy))).expect("copy");
        }
        let environment = case["environment"].as_object().expect("environment").iter().map(|(key, value)| (key.to_owned(), value.as_str().expect("word").to_owned())).collect();
        let found = resolve(&root, &environment, Arc::default()).expect("contract");
        let expected = &case["expect"];
        assert_eq!(found.is_none(), expected.is_null(), "{name}");
        if let Some(found) = found {
            assert_eq!(Some(found.endpoint.as_str()), expected["endpoint"].as_str(), "{name}");
            assert_eq!(Some(found.endpoint_from), expected["endpointFrom"].as_str(), "{name}");
            assert_eq!(Some(found.token_from), expected["tokenFrom"].as_str(), "{name}");
            assert_eq!(found.contract["instance"].as_str(), expected["instance"].as_str(), "{name}");
            assert_eq!(Some(found.instance_from), expected["instanceFrom"].as_str(), "{name}");
            assert_eq!(found.instance_refused.as_deref(), expected["instanceRefused"].as_str(), "{name}");
            assert_eq!(found.generation, expected["generation"].as_u64(), "{name}");
            assert_eq!(Some(found.unidentified), expected["unidentified"].as_bool(), "{name}");
        }
        let _ = std::fs::remove_dir_all(&root);
    }
}
