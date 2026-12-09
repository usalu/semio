use super::*;

const FIXTURE: &str = include_str!("../🧫️fixtures/🧫️gumball-transient/🔣️.json");

/// 🔣️ The committed language-agnostic transient decodes, re-encodes to the same value, and survives every codec.
#[test]
fn the_committed_transient_is_canonical_and_round_trips_every_codec() {
    let transient: FemGumballTransient = semio_framework_pack_json::from_json_str(&FIXTURE, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("the committed transient decodes");
    let committed: semio_framework_value::DslValue = semio_framework_pack_json::from_json_str(&FIXTURE, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("the committed transient parses");
    assert_eq!(semio_framework_value::ToValue::to_value(&transient), committed, "decode→encode is a fixed point");
    let printed = <FemGumballTransient as pack::snapshot::ArtifactDsl>::print_dsl(&transient);
    assert_eq!(<FemGumballTransient as pack::snapshot::ArtifactDsl>::parse_dsl(&printed).expect("text round trip"), transient);
    let packed = <FemGumballTransient as pack::snapshot::ArtifactPack>::encode_pack(&transient);
    assert_eq!(<FemGumballTransient as pack::snapshot::ArtifactPack>::decode_pack(&packed).expect("pack round trip"), transient);
    let operation = FemGumballTransientMutation::Snapshot { transient: transient.clone() };
    assert_eq!(<FemGumballTransientMutation as protocol::OpBinary>::decode_op(&protocol::OpBinary::encode_op(&operation).expect("encodes")).expect("decodes"), operation);
}

/// 🪟️ A window's gesture is replaced or cleared without touching a sibling window's gesture.
#[test]
fn a_window_gesture_is_keyed_by_its_window_alone() {
    let transient: FemGumballTransient = semio_framework_pack_json::from_json_str(&FIXTURE, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("the committed transient decodes");
    let gesture = transient.gesture("model-left").expect("the left window holds a gesture").clone();
    let both = transient.with_gesture("model-right", Some(gesture.clone()));
    assert_eq!(both.gestures.len(), 2);
    let cleared = both.with_gesture("model-left", None);
    assert_eq!(cleared.windows().collect::<Vec<_>>(), vec!["model-right"], "clearing one window's gesture keeps the sibling's");
    assert_eq!(cleared.gesture("model-right"), Some(&gesture));
}

/// 🔑️ LAW: the preview key follows the base revision and the provisional entries alone, so two windows of one tick agree and any tick or a moved base differs.
#[test]
fn the_preview_key_follows_the_base_and_the_entries_alone() {
    let transient: FemGumballTransient = semio_framework_pack_json::from_json_str(&FIXTURE, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("the committed transient decodes");
    let base = [7u8; 32];
    assert!(transient.preview_key(&base).is_some(), "the committed gesture holds entries");
    assert_eq!(transient.preview_key(&base), transient.clone().preview_key(&base));
    assert_ne!(transient.preview_key(&base), transient.preview_key(&[8u8; 32]), "a moved base is another preview");
    assert_eq!(FemGumballTransient::default().preview_key(&base), None, "no open entry is no preview");
    let moved = FemGumballTransient { gestures: transient.gestures.iter().cloned().map(|mut entry| { entry.gesture.entries.iter_mut().for_each(|provisional| provisional.key.push('x')); entry }).collect() };
    assert_ne!(transient.preview_key(&base), moved.preview_key(&base), "another entry is another preview");
}
