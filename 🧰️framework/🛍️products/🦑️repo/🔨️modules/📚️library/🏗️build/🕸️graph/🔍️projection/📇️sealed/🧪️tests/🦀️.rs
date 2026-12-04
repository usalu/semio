//! 📜️ Native manifest validation and cancellation tests.

use super::{hex_lower, verify, Sha256, Value};

#[test]
fn cancel_during_manifest_schema_validation() {
    let fixture: Value = serde_json::from_str(include_str!("../../🧪️tests/🔣️.json")).unwrap();
    let document = &fixture["sealed"]["document"];
    let case = &fixture["sealed"]["cancelValidation"];
    let source = document.to_string();
    let mut hash = Sha256::new();
    hash.update(source.as_bytes());
    let digest = hex_lower(&hash.finalize());
    let checks = std::cell::Cell::new(0);
    let cancel_at = source.len().div_ceil(65_536) + case["afterChecks"].as_u64().unwrap() as usize;
    let cancelled = || { checks.set(checks.get() + 1); checks.get() >= cancel_at };
    let result = verify(&source, &digest, document["identity"].as_str().unwrap(), document["generation"].as_u64().unwrap(), &cancelled);
    assert_eq!(result.err(), Some(case["exitCode"].as_i64().unwrap() as i32));
}

#[test]
fn validated_manifest_presentations() {
    let fixture: Value = serde_json::from_str(include_str!("../../🧪️tests/🔣️.json")).unwrap();
    let sealed = &fixture["sealed"];
    let document = &sealed["document"];
    let encoded = document.to_string();
    let digest = semio_framework_hash::sha256_hex(encoded.as_bytes());
    for subject in ["projects", "targets"] {
        for presentation in ["names", "text", "json"] {
            let mut header = serde_json::json!({
                "version": 1, "subject": subject, "sha256": digest,
                "generation": document["generation"], "identity": document["identity"]
            });
            if presentation != "names" {
                header["presentation"] = presentation.into();
            }
            let request = format!("{header}\n{encoded}");
            let result = super::project(&request, 4096, &|| false).unwrap();
            let expected = &sealed["expected"];
            assert_eq!(result["unavailable"], expected["unavailable"]);
            if presentation == "names" {
                assert_eq!(result["names"], expected[subject]);
            } else {
                assert_eq!(result["document"], expected["documents"][subject][presentation]);
            }
        }
    }
}
