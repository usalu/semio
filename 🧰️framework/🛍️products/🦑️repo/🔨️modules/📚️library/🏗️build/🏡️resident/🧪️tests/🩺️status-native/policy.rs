//! 🪪️ Checks that selecting the live host and hashing its policy share one observation.

use super::*;
use std::io::{Error, ErrorKind};

#[test]
fn live_identity_uses_the_checked_policy_bytes() {
    let root = std::env::temp_dir();
    let schema = root.join(LIBRARY).join("🏡️resident/🧬️schema/🔣️.json");
    let cases: Value = serde_json::from_str(include_str!("policy.json")).unwrap();
    let env = |name: &str| (name == SEALED["modeVariable"].as_str().unwrap()).then(|| "live".into());
    for case in cases.as_array().unwrap() {
        let bytes = match case["schema"].as_str().unwrap() {
            "as-authored" => include_bytes!("../../🧬️schema/🔣️.json").to_vec(),
            "reformatted" => serde_json::to_vec(&*super::super::SCHEMA).unwrap(),
            "changed" => b"{}".to_vec(),
            _ => unreachable!(),
        };
        let mut reads = 0;
        let result = implementation_from(&root, &env, |path| {
            if path != schema { return Err(Error::from(ErrorKind::NotFound)); }
            reads += 1;
            Ok(if reads == 1 { bytes.clone() } else { b"{}".to_vec() })
        });
        assert_eq!(result.is_some(), case["live"].as_bool().unwrap());
        assert_eq!(reads, case["reads"].as_u64().unwrap());
    }
}
