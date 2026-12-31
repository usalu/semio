//! 🧪️ Draft geometry, opening validation and properties input.

use super::*;
use semio_framework_value::FromValue;

#[test]
fn drawn_solid_preserves_exact_outline_and_opening() {
    let fixture: semio_framework_pack_json::Value = semio_framework_pack_json::parse(include_str!("🔣️.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let ring = |name| -> Ring {
        Ring::from_value(semio_framework_pack_json::to_dsl_value(&fixture[name])).unwrap()
    };
    let mut draft = FootprintDraft::default();
    let axis = FemAxis::Y;
    let offset = 1.5;
    for [u, v] in ring("outline") {
        draft.click(axis, offset, axis.to_world(u, v, offset)).unwrap();
    }
    draft.finish_ring().unwrap();
    for [u, v] in ring("outsideOpening") {
        draft.click(axis, offset, axis.to_world(u, v, offset)).unwrap();
    }
    assert!(draft.finish_ring().is_err());
    assert_eq!(draft.rings().count(), 2);
    draft.open.clear();
    for [u, v] in ring("opening") {
        draft.click(axis, offset, axis.to_world(u, v, offset)).unwrap();
    }
    let args = draft.finish(axis, offset).unwrap();
    assert_eq!(Ring::from_value(args.get("outline").unwrap().clone()).unwrap(), ring("outline"));
    assert_eq!(Vec::<Ring>::from_value(args.get("holes").unwrap().clone()).unwrap(), vec![ring("opening")]);
    assert_eq!(args.get("axis").unwrap().as_str(), Some("y"));
    assert_eq!(f64::from_value(args.get("baseZ").unwrap().clone()).unwrap(), offset);
}

#[test]
fn drawing_plane_is_local_to_its_window_and_frozen_while_authoring() {
    let mut window = transient::DraftWindow::default();
    window.set_plane_field("axis", "x").unwrap();
    window.set_plane_field("coordinate", "-2.5").unwrap();
    assert!(window.set_plane_field("coordinate", "NaN").is_err());
    window.draft.click(window.axis, window.coordinate, [-2.5, 1.0, 4.0]).unwrap();
    assert!(window.set_plane_field("axis", "z").is_err());
    assert!(window.draft.click(window.axis, window.coordinate, [-2.0, 1.0, 4.0]).is_err());
    assert_eq!(window.axis, FemAxis::X);
    assert_eq!(window.coordinate, -2.5);
    assert_eq!(transient::DraftWindow::default().axis, FemAxis::Z);
}

macro_rules! draft_case {
    ($name:literal) => {
        [
            include_str!(concat!("../🫧️transient/🧪️tests/🧫️fixtures/✏️set-footprint-draft/", $name, "/📸️snapshot/⬅️before/🔣️.json")),
            include_str!(concat!("../🫧️transient/🧪️tests/🧫️fixtures/✏️set-footprint-draft/", $name, "/🦠️mutation/🔣️.json")),
            include_str!(concat!("../🫧️transient/🧪️tests/🧫️fixtures/✏️set-footprint-draft/", $name, "/📸️snapshot/➡️after/🔣️.json")),
        ]
    };
}

fn draft_value(text: &str) -> semio_framework_value::DslValue {
    let json = semio_framework_pack_json::parse(text, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    semio_framework_pack_json::to_dsl_value(&json)
}

/// ⚖️ Numbers compare by value, so `3.0` and `3` are one offset.
fn independent(text: &str) -> serde_json::Value {
    fn widen(value: serde_json::Value) -> serde_json::Value {
        match value {
            serde_json::Value::Number(number) => serde_json::json!(number.as_f64()),
            serde_json::Value::Array(items) => items.into_iter().map(widen).collect(),
            serde_json::Value::Object(members) => serde_json::Value::Object(members.into_iter().map(|(key, member)| (key, widen(member))).collect()),
            other => other,
        }
    }
    widen(serde_json::from_str(text).unwrap())
}

#[test]
fn draft_mutation_fixtures_apply_invert_and_round_trip() {
    use protocol::{ColdMutation, OpBinary, OpText};
    let cases = [draft_case!("📐️raise"), draft_case!("🖊️draw"), draft_case!("🧱️commit"), draft_case!("❌️cancel")];
    for [before_text, mutation_text, after_text] in cases {
        let before = transient::DraftWindow::from_value(draft_value(before_text)).unwrap();
        let after = transient::DraftWindow::from_value(draft_value(after_text)).unwrap();
        let operation = transient::DraftMutation::from_value(draft_value(mutation_text)).unwrap();
        assert_eq!(independent(&semio_framework_pack_json::to_json_string(&operation)), independent(mutation_text));
        let applied = protocol::apply_diff_cold(operation.diff(&before).diff(), &before).unwrap();
        assert_eq!(applied, after);
        assert_eq!(independent(&semio_framework_pack_json::to_json_string(&applied)), independent(after_text));
        let inverse = operation.inverse(&before).unwrap();
        assert_eq!(inverse.len(), 1);
        assert_eq!(protocol::apply_diff_cold(inverse[0].diff(&applied).diff(), &applied).unwrap(), before);
        assert_eq!(transient::DraftMutation::parse_op(&operation.print_op()).unwrap(), operation);
        assert_eq!(transient::DraftMutation::decode_op(&operation.encode_op().unwrap()).unwrap(), operation);
    }
}

#[test]
fn drawing_gestures_reach_the_fixture_windows() {
    let window = |text| transient::DraftWindow::from_value(draft_value(text)).unwrap();
    let [start, _, raised] = draft_case!("📐️raise");
    let [_, _, drawn] = draft_case!("🖊️draw");
    let [_, _, committed] = draft_case!("🧱️commit");
    let mut draft = window(start);
    draft.set_plane_field("coordinate", "3").unwrap();
    assert_eq!(draft, window(raised));
    for [u, v] in window(drawn).draft.rings().next().unwrap().0 {
        draft.draft.click(draft.axis, draft.coordinate, draft.axis.to_world(*u, *v, draft.coordinate)).unwrap();
    }
    draft.draft.finish_ring().unwrap();
    assert_eq!(draft, window(drawn));
    std::mem::take(&mut draft.draft).finish(draft.axis, draft.coordinate).unwrap();
    assert_eq!(draft, window(committed));
}

#[test]
fn drawing_controls_wrap_without_gaps_and_preserve_localized_actions() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../../../../🧪️tests/🎛️transport.json")).unwrap();
    for (locale, language) in [(semio_ui_locale::Locale::En, "en"), (semio_ui_locale::Locale::De, "de")] {
        let node = render::controls(&transient::DraftWindow::default(), locale).expect("drawing controls");
        let semio_ui_contract::LayoutSpec::Stack(layout) = &node.layout else { panic!("drawing controls must be a stack"); };
        assert_eq!(layout.wrap, fixture["wrap"].as_bool().unwrap());
        assert_eq!(layout.gap, semio_ui_contract::SpaceToken::None);
        assert_eq!(node.children.len(), 4);
        let json = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).expect("fixture projection");
        for label in ["normal", "offset", "finishRing", "finishSolid"] {
            assert!(json.contains(fixture["solid"][language][label].as_str().unwrap()), "missing {label}: {json}");
        }
        for action in ["setSolidDraftPlane", "finishSolidRing", "finishDrawnSolid"] {
            assert!(json.contains(action), "missing {action}: {json}");
        }
    }
}
