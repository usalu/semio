//! 🖼️ Canvas, guide and clipping events match their committed vectors, undo exactly and survive both wire formats.
use crate::RasterMutation;
use protocol::{ColdMutation, Mutation, MutationDiff, OpBinary, OpText};
use semio_s_artifact_raster_raster_model::snapshot::{retire_raster_snapshot, RasterSnapshot};

const CASES: [[&str; 5]; 3] = [
    [
        include_str!("../../../../🧪️tests/🧫️fixtures/🧬️mutations/🖼️change-canvas/🖼️resizes/📸️snapshot/⬅️before/🔣️.json"),
        include_str!("../../../../🧪️tests/🧫️fixtures/🧬️mutations/🖼️change-canvas/🖼️resizes/🦠️mutation/🔣️.json"),
        include_str!("../../../../🧪️tests/🧫️fixtures/🧬️mutations/🖼️change-canvas/🖼️resizes/📸️snapshot/➡️after/🔣️.json"),
        include_str!("../../../../🧪️tests/🧫️fixtures/🧬️mutations/🖼️change-canvas/🖼️resizes/🔺️diff/🔣️.json"),
        "Change canvas",
    ],
    [
        include_str!("../../../../🧪️tests/🧫️fixtures/🧬️mutations/📏️change-guides/📏️replaces/📸️snapshot/⬅️before/🔣️.json"),
        include_str!("../../../../🧪️tests/🧫️fixtures/🧬️mutations/📏️change-guides/📏️replaces/🦠️mutation/🔣️.json"),
        include_str!("../../../../🧪️tests/🧫️fixtures/🧬️mutations/📏️change-guides/📏️replaces/📸️snapshot/➡️after/🔣️.json"),
        include_str!("../../../../🧪️tests/🧫️fixtures/🧬️mutations/📏️change-guides/📏️replaces/🔺️diff/🔣️.json"),
        "Change guides",
    ],
    [
        include_str!("../../../../🧪️tests/🧫️fixtures/🧬️mutations/✂️change-layer-clipping/✂️clips/📸️snapshot/⬅️before/🔣️.json"),
        include_str!("../../../../🧪️tests/🧫️fixtures/🧬️mutations/✂️change-layer-clipping/✂️clips/🦠️mutation/🔣️.json"),
        include_str!("../../../../🧪️tests/🧫️fixtures/🧬️mutations/✂️change-layer-clipping/✂️clips/📸️snapshot/➡️after/🔣️.json"),
        include_str!("../../../../🧪️tests/🧫️fixtures/🧬️mutations/✂️change-layer-clipping/✂️clips/🔺️diff/🔣️.json"),
        "Change clipping mask",
    ],
];

fn decode<T: semio_framework_value::FromValue>(text: &str) -> T {
    semio_framework_pack_json::from_json_str(text, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("the committed JSON decodes")
}

fn normalized(value: serde_json::Value) -> serde_json::Value {
    match value {
        serde_json::Value::Number(value) => serde_json::Value::from(value.as_f64().unwrap()),
        serde_json::Value::Array(value) => serde_json::Value::Array(value.into_iter().map(normalized).collect()),
        serde_json::Value::Object(value) => serde_json::Value::Object(value.into_iter().map(|(key, value)| (key, normalized(value))).collect()),
        value => value,
    }
}

fn json(value: &impl semio_framework_value::ToValue) -> serde_json::Value {
    normalized(serde_json::from_str(&semio_framework_pack_json::to_json_string(value)).expect("a value prints as JSON"))
}

fn committed(text: &str) -> serde_json::Value {
    normalized(serde_json::from_str(text).expect("the committed file is JSON"))
}

#[test]
fn document_field_mutations_match_their_vectors_and_undo_exactly() {
    for [before, mutation, after, diff, label] in CASES {
        let base: RasterSnapshot = decode(before);
        let mutation: RasterMutation = decode(mutation);
        assert_eq!(protocol::SemanticMutation::label(&mutation).resolve(semio_ui_locale::Terminology::Native, semio_ui_locale::Locale::En), label);
        let inverse = mutation.inverse(&base).expect("a retained inverse");
        let (forward, messages) = mutation.diff(&base).into_parts();
        assert!(messages.is_empty(), "{label}");
        assert_eq!(json(&forward), committed(diff), "{label}");
        let actual = protocol::apply_diff_cold(&forward, &base).expect("the diff applies");
        assert_eq!(json(&actual), committed(after), "{label}");
        assert_eq!(RasterMutation::parse_op(&mutation.print_op()).unwrap(), mutation);
        assert_eq!(RasterMutation::decode_op(&mutation.encode_op().unwrap()).unwrap(), mutation);
        let (stale, messages) = mutation.diff(&actual).into_parts();
        assert!(!messages.is_empty(), "{label}: a repeated edit is refused or warned");
        assert_eq!(stale, Default::default(), "{label}");
        assert_eq!(inverse.len(), 1, "{label}");
        let (undo, messages) = inverse[0].diff(&actual).into_parts();
        assert!(messages.is_empty(), "{label}");
        let restored = protocol::apply_diff_cold(&undo, &actual).expect("the undo applies");
        assert_eq!(restored, base, "{label}");
        MutationDiff::retire_cold(forward);
        MutationDiff::retire_cold(undo);
        for document in [base, actual, restored] {
            retire_raster_snapshot(document);
        }
    }
}

#[test]
fn an_unusable_canvas_or_guide_is_an_invariant_breach() {
    let base: RasterSnapshot = decode(CASES[0][0]);
    for payload in [
        r#"{"mutation":"changeCanvas","expected":{"x":-256,"y":-256,"width":512,"height":512},"canvas":{"x":0,"y":0,"width":0,"height":1}}"#,
        r#"{"mutation":"changeGuides","expected":[],"guides":[{"axis":"vertical","position":2000000}]}"#,
    ] {
        let mutation: RasterMutation = decode(payload);
        let (diff, messages) = mutation.diff(&base).into_parts();
        assert_eq!(messages.first().map(|message| message.code.0.as_str()), Some("mutation.invariant"));
        assert_eq!(diff, Default::default());
        assert!(mutation.inverse(&base).expect("a retained inverse").is_empty());
    }
    retire_raster_snapshot(base);
}
