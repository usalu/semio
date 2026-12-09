//! 🧪️ Pure package-projection vectors produced by the TypeScript implementation: owner path identity, path budget, the current JCO
//! destination and POSIX path arithmetic. NFC is the identity here, so decomposed paths are outside the vectors.
//! @see ../🧫️fixtures/🔣️.json

use crate::package_contracts::{exact_owner_path, parse_current_jco_package_destination, posix_dirname, posix_relative};
use crate::path_budget::path_budget_codes;
use serde_json::Value;

fn fixture() -> Value { serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap() }

#[test]
fn owner_paths_match_the_typescript_oracle() {
    for row in fixture()["exactOwnerPath"].as_array().unwrap() { assert_eq!(exact_owner_path(row["path"].as_str().unwrap()), row["expected"].as_bool().unwrap(), "{row}"); }
}

#[test]
fn path_budget_matches_the_typescript_oracle() {
    let fixture = fixture();
    for row in fixture["pathBudget"].as_array().unwrap() {
        let expected: Vec<&str> = row["expected"].as_array().unwrap().iter().map(|code| code.as_str().unwrap()).collect();
        assert_eq!(path_budget_codes(row["path"].as_str().unwrap(), &fixture["collisionPolicy"]), expected, "{row}");
    }
}

#[test]
fn current_destination_matches_the_typescript_oracle() {
    for row in fixture()["currentDestination"].as_array().unwrap() {
        let actual = parse_current_jco_package_destination(&row["input"]);
        match (row["expected"]["error"].as_str(), actual) {
            (Some(expected), Err(message)) => assert_eq!(message, expected, "{row}"),
            (None, Ok(current)) => {
                let expected = &row["expected"]["ok"];
                for (key, value) in [("semanticOwnerRoot", &current.semantic_owner_root), ("packageRoot", &current.package_root), ("cargoManifestPath", &current.cargo_manifest_path), ("cargoLockPath", &current.cargo_lock_path), ("componentPath", &current.component_path), ("witPath", &current.wit_path), ("adapterPath", &current.adapter_path)] { assert_eq!(expected[key].as_str(), Some(value.as_str()), "{key}"); }
            }
            (expected, actual) => panic!("{row}: expected {expected:?}, got {actual:?}"),
        }
    }
}

#[test]
fn posix_arithmetic_matches_node() {
    for row in fixture()["posix"].as_array().unwrap() {
        let (from, to) = (row["from"].as_str().unwrap(), row["to"].as_str().unwrap());
        assert_eq!(posix_relative(from, to), row["relative"].as_str().unwrap(), "{row}");
        assert_eq!(posix_dirname(from), row["fromDirname"].as_str().unwrap(), "{row}");
    }
}
