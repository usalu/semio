//! 🧪 Checks closed retained Cargo admission against the shared vectors.

use super::*;

#[test]
fn retained_cargo_test_form_is_closed() {
    let rows: Vec<Value> = serde_json::from_str(include_str!("retained-test.json")).unwrap();
    let root = std::env::temp_dir();
    for row in rows {
        let cargo: Vec<_> = row["cargo"].as_array().unwrap().iter().map(|word| word.as_str().unwrap()).collect();
        let request = Request {
            store: row["store"].as_str().unwrap_or("isolated"),
            configuration: row["configuration"].as_str().unwrap_or("prototype"),
            parallelism: None,
            kind: "compile",
            fresh_lane: false,
            capture: (row["capture"] == true).then_some("result.json"),
            source_root: (row["sourceRoot"] != false).then(|| root.to_str().unwrap()),
            source_digest: Some("0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef"),
            release_transaction: row["releaseTransaction"] == true,
            hold: row["hold"] == true,
            offload: Some(row["offload"].as_str().unwrap_or("never")),
            cargo: &cargo,
        };
        let observed = read(&request);
        assert_eq!(observed.is_some(), row["allowed"].as_bool().unwrap(), "{}", row["name"]);
        if let Some(observed) = observed {
            assert_eq!(observed.source, root);
            assert_eq!(observed.manifest, "Cargo.toml");
            assert!(!observed.packages.is_empty());
            assert!(!observed.filters.is_empty());
            let target = match observed.target {
                Target::Library => None,
                Target::Integration(name) => Some(name),
            };
            let rendered = arguments(observed.source, observed.digest, &observed.packages, target, observed.filters).unwrap();
            let boundary = rendered.iter().position(|word| word == "--").unwrap();
            assert_eq!(rendered[0], "cargo");
            assert_eq!(rendered[boundary + 1..].iter().map(String::as_str).collect::<Vec<_>>(), cargo);
        }
    }
}
