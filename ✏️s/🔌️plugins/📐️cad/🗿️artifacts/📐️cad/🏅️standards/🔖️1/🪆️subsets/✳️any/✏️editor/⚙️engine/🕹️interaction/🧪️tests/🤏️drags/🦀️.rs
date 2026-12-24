//! 🤏️ Press, drag and release against the shared fixture (`🎬️interaction-spec/🧪️tests/🧫️fixtures/🤏️drags`): one gesture
//! draws what two clicks draw, a short way stays a click, and the snap reach follows the zoom.
//! @see [`super::super::release`]

use super::*;
use semio_framework_test_fixtures::fixture_path;

fn fixture() -> DslValue {
    let raw = std::fs::read_to_string(fixture_path!("../../../../../../../../../🎬️interaction-spec/🧪️tests/🧫️fixtures/🤏️drags/🔣️.json")).expect("shared fixture");
    semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::parse(&raw, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("json"))
}

fn rows<'a>(value: &'a DslValue, key: &str) -> &'a [DslValue] {
    value.get(key).and_then(DslValue::as_array).unwrap_or_default()
}

fn text<'a>(value: &'a DslValue, key: &str) -> &'a str {
    value.get(key).and_then(DslValue::as_str).unwrap_or_else(|| panic!("no {key} in {value:?}"))
}

fn pointer(row: &DslValue, key: &str) -> Pointer {
    let held = |key: &str| row.get(key).and_then(DslValue::as_bool) == Some(true);
    Pointer { point: row.get(key).and_then(as_point), units_per_pixel: row.get("unitsPerPixel").and_then(DslValue::as_f64), shift: held("shift"), ctrl: held("ctrl"), alt: held("alt"), meta: held("meta") }
}

fn begun(row: &DslValue) -> CadEngagementScratch {
    let mut session = start_session(text(row, "interaction"), CadPaneId::Shape).expect("session");
    attach_scene(&mut session, Arc::new(SceneIndex::default()));
    assert!(apply_event(&mut session, "start", None));
    for event in rows(row, "prelude").iter().filter_map(DslValue::as_str) {
        assert!(apply_event(&mut session, event, None), "{event}");
    }
    session
}

fn moved(session: &mut CadEngagementScratch, pointer: &Pointer) {
    apply_event(session, "pointer.move", pointer.payload().as_ref());
}

#[semio_framework_async_macros::async_test]
async fn one_gesture_draws_what_two_clicks_draw() {
    let fixture = fixture();
    for row in rows(&fixture, "drags") {
        let name = text(row, "name");
        let (from, to) = (pointer(row, "from"), pointer(row, "to"));
        let (mut dragged, mut clicked) = (begun(row), begun(row));
        assert!(takes_release(&dragged), "{name}: the viewport must report the release");
        press(&mut dragged, &from);
        moved(&mut dragged, &to);
        assert!(release(&mut dragged, &to), "{name}: the release acts");
        for point in [&from, &to] {
            press(&mut clicked, point);
            release(&mut clicked, point);
            moved(&mut clicked, &to);
        }
        moved(&mut dragged, &to);
        assert_eq!(dragged.state, text(row, "state"), "{name}");
        assert_eq!((&dragged.state, &dragged.context), (&clicked.state, &clicked.context), "{name}: the same session as two clicks");
    }
}

#[semio_framework_async_macros::async_test]
async fn a_short_way_is_a_click_and_a_lone_release_is_nothing() {
    let fixture = fixture();
    for row in rows(&fixture, "clicks") {
        let mut session = begun(row);
        if row.get("from").is_some_and(|from| !from.is_null()) {
            press(&mut session, &pointer(row, "from"));
        }
        release(&mut session, &pointer(row, "to"));
        assert_eq!(session.state, text(row, "state"), "{}", text(row, "name"));
    }
}

#[semio_framework_async_macros::async_test]
async fn the_snap_reach_follows_the_zoom_and_alt_frees_the_pointer() {
    let fixture = fixture();
    let snaps = fixture.get("snaps").expect("snaps");
    let points: Vec<[f64; 3]> = rows(snaps, "wire").iter().filter_map(as_point).collect();
    let created = wires::curve_object(wires::LINE_TYPOLOGY, CadObjectName::literal("w"), &wires::line_run(&points, false), &|_| "w".to_string()).expect("curve");
    let index = Arc::new(SceneIndex::build(&CommitScene::default().with_created(&[created])).with_grid(None));
    for row in rows(snaps, "rows") {
        let mut session = start_session("curve.line", CadPaneId::Shape).expect("session");
        attach_scene(&mut session, Arc::clone(&index));
        assert!(apply_event(&mut session, "start", None));
        moved(&mut session, &pointer(row, "point"));
        let (snap, expect) = (session.context.0.get("snap").expect("snap"), row.get("expect").expect("expect"));
        assert_eq!(snap.get("kind").and_then(DslValue::as_str), expect.get("kind").and_then(DslValue::as_str), "{}", text(row, "name"));
        assert_eq!(snap.get("point").and_then(as_point), expect.get("point").and_then(as_point), "{}", text(row, "name"));
    }
}
