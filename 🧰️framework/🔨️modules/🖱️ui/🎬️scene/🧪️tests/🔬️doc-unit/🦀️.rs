//! 🔬️ Unit proofs of the scene doc contract: the lane hash against published FNV-1a vectors and the fnv crate, the lane reference codecs and the value primitives.

use super::*;
use protocol::value::{DslValue, FromValue, ToValue, ValueError};
use std::hash::Hasher;

#[test]
fn scene_lane_hash_matches_the_published_fnv1a_64_vectors_and_the_fnv_crate() {
    for (payload, expected) in [("", "cbf29ce484222325"), ("a", "af63dc4c8601ec8c"), ("foobar", "85944171f73967e8")] {
        assert_eq!(scene_lane_hash(payload), expected, "published vector {payload:?}");
    }
    for payload in ["", "x", r#"{"lane":"annotations"}"#, "grüße — 世界 🌍", &"0123456789abcdef".repeat(4096)] {
        let mut oracle = fnv::FnvHasher::default();
        oracle.write(payload.as_bytes());
        assert_eq!(scene_lane_hash(payload), format!("{:016x}", oracle.finish()), "fnv crate oracle");
    }
}

#[test]
fn scene_lane_ref_round_trips_through_the_value_codec_and_serde() {
    let reference = SceneLaneRef { lane: "annotations".into(), bytes: 42, hash: scene_lane_hash("payload") };
    assert_eq!(SceneLaneRef::from_value(reference.to_value()), Ok(reference.clone()));
    let json = serde_json::to_value(&reference).unwrap();
    assert_eq!(json, serde_json::json!({"lane": "annotations", "bytes": 42, "hash": reference.hash}));
    assert_eq!(serde_json::from_value::<SceneLaneRef>(json).unwrap(), reference);
}

#[test]
fn value_primitives_follow_serde_optionality() {
    let entries = vec![("present".to_string(), DslValue::String("yes".into())), ("nothing".to_string(), DslValue::Null)];
    assert_eq!(value_decode::<String>(&entries, "present"), Ok("yes".to_string()));
    assert_eq!(value_decode_option::<String>(&entries, "absent"), Ok(None));
    assert_eq!(value_decode_option::<String>(&entries, "nothing"), Ok(None));
    assert_eq!(value_decode_default(&entries, "absent", || 7u32), Ok(7));
    assert_eq!(value_decode::<String>(&entries, "absent"), Err(ValueError::new(protocol::value::ValueRefusalKind::InvalidValue, "missing field `absent`")));
    let mut out = Vec::new();
    value_push(&mut out, "k", &"v".to_string());
    value_push_option(&mut out, "none", &Option::<String>::None);
    value_push_if_nonempty::<String>(&mut out, "empty", &[]);
    assert_eq!(out, vec![("k".to_string(), DslValue::String("v".into()))]);
}

#[test]
fn the_overlay_wire_is_length_prefixed_and_refuses_anything_but_a_complete_canonical_text() {
    for payload in ["", "{}", "grüße — 世界 🌍", "line\nbreak"] {
        let wire = scene_overlay_wire(payload);
        assert_eq!(wire, format!("{}\n{payload}", payload.len()));
        assert_eq!(scene_overlay_unwire(&wire), Some(payload));
        assert_eq!(scene_overlay_unwire(&wire[..wire.len() - 1]), None, "a text one byte short");
    }
    for refused in ["", "0", "2\nabc", "02\nab", "+2\nab", "2 \nab", "ab"] {
        assert_eq!(scene_overlay_unwire(refused), None, "{refused:?}");
    }
}

#[derive(Clone, Default, Serialize, Deserialize)]
struct Probe {
    overlay: String,
    structure: String,
}

impl SceneDoc for Probe {
    const SCHEMA: &'static str = "probe@1";

    fn merge_lane(&mut self, key: &str, payload: String) -> bool {
        match key {
            "probe.overlay" => self.overlay = payload,
            "probe.structure" => self.structure = payload,
            _ => return false,
        }
        true
    }

    fn overlay_lane(key: &str) -> bool {
        key == "probe.overlay"
    }
}

#[test]
fn only_an_overlay_carrier_is_wrapped_and_a_torn_one_leaves_the_scene_unchanged() {
    assert_eq!(Probe::carrier_text("probe.structure", "abc".into()), "abc");
    assert_eq!(Probe::carrier_text("probe.overlay", "abc".into()), "3\nabc");
    let mut scene = Probe::default();
    assert!(scene.merge_carrier("probe.structure", "raw"));
    assert!(scene.merge_carrier("probe.overlay", "3\nabc"));
    assert!(!scene.merge_carrier("probe.overlay", "9\nabc"));
    assert!(!scene.merge_carrier("probe.other", "x"));
    assert_eq!((scene.structure.as_str(), scene.overlay.as_str()), ("raw", "abc"));
    assert!(!Probe::overlay_lane("probe.structure"));
}
