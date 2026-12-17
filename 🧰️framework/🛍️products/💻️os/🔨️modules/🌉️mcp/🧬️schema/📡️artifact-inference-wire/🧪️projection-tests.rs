//! 🧪️ Portable exact-frontier identity laws.

use super::*;

#[test]
fn projection_capture_corpus_matches_wire_contract() {
    let corpus: serde_json::Value = serde_json::from_str(include_str!("../../🏠️workspace/🧩️artifact-app-frames/🧪️tests/projection-capture.json")).unwrap();
    let rows = corpus["cases"].as_array().unwrap();
    for row in rows {
        let parsed = parse_projection_capture(&row["capture"]);
        assert_eq!(parsed.is_ok(), row["valid"].as_bool().unwrap(), "{}", row["name"]);
    }
    for comparison in corpus["comparisons"].as_array().unwrap() {
        let capture = |name: &str| {
            let row = rows.iter().find(|row| row["name"] == name).unwrap();
            parse_projection_capture(&row["capture"]).unwrap()
        };
        let left = capture(comparison["left"].as_str().unwrap());
        let right = capture(comparison["right"].as_str().unwrap());
        assert_eq!(left.identity() == right.identity(), comparison["same"].as_bool().unwrap());
        let asserted = ArtifactProjectionIdentityWire { owner_session: right.owner_session.clone(), receipt: right.receipt };
        assert_eq!(left.matches_identity(&asserted), comparison["same"].as_bool().unwrap());
        let json = serde_json::to_value(&left).unwrap();
        assert_eq!(parse_projection_capture(&json).unwrap(), left);
    }
}

#[test]
fn projection_identity_rejects_untrusted_fields() {
    let raw = serde_json::json!({"owner-session":"owner", "receipt":vec![1u8; 32]});
    assert!(parse_projection_identity(&raw).is_ok());
    let mut invalid = raw.clone();
    invalid["receipt"] = serde_json::json!([1]);
    assert!(parse_projection_identity(&invalid).is_err());
    invalid = raw;
    invalid["extra"] = serde_json::json!(true);
    assert!(parse_projection_identity(&invalid).is_err());
}
