use super::{status_contract, status_route};
use serde_json::Value;

#[test]
fn native_scheduler_consumes_only_supported_status_selectors() {
    let rows: Vec<Value> = serde_json::from_str(include_str!("🔣️routes.json")).unwrap();
    let registry: Value = serde_json::from_str(include_str!("../../../🔌️backends/📋️registry/🔣️.json")).unwrap();
    let backends = registry["backends"].as_array().unwrap();
    for row in rows {
        let argv = row["args"].as_array().unwrap().iter().map(|arg| arg.as_str().unwrap().to_owned()).collect::<Vec<_>>();
        let env = |key: &str| row["environment"][key].as_str().map(str::to_owned);
        let actual = status_route::arguments(&argv, env, |id| backends.iter().any(|entry| entry["id"] == id));
        assert_eq!(actual, row["expected"].as_bool(), "{argv:?}");
        if let Some(subcommand) = row.get("subcommand") {
            assert_eq!(super::build_options::subcommand(&argv[1..]), subcommand.as_str(), "{argv:?}");
        }
    }
}

#[test]
fn native_scheduler_read_only_contract_admits_equivalent_json() {
    let rows: Vec<Value> = serde_json::from_str(include_str!("🔣️contracts.json")).unwrap();
    for row in rows {
        let authored = row["authored"].as_str().unwrap();
        assert_eq!(status_contract::equivalent(authored.as_bytes(), &row["compiled"]).is_some(),
            row["expected"].as_bool().unwrap(), "{authored}");
    }
}

#[test]
fn native_scheduler_caps_policy_file_reads() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../🧪️tests/🔣️contracts.json");
    let bytes = include_bytes!("🔣️contracts.json");
    assert_eq!(status_contract::read(&path, bytes.len()).as_deref(), Some(bytes.as_slice()));
    assert!(status_contract::read(&path, bytes.len() - 1).is_none());
    assert!(status_contract::read(path.parent().unwrap(), bytes.len()).is_none());
}
