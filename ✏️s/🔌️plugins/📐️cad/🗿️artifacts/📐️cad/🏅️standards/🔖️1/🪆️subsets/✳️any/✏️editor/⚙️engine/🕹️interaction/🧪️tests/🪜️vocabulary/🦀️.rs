//! 🪜️ The second vocabulary step against its shared fixture: sloped parts, wires, guarded typed entry, expressions,
//! tools that repeat and the measures of a selection record.
//! @see [`super::super`]

use super::*;
use semio_framework_3d_brep_engine::Brep;
use semio_framework_test_fixtures::fixture_path;
use semio_framework_value::retirement::arc_custody::ArcLease;
use semio_framework_value::FromValue;
use semio_s_artifact_cad_cad_model::geometry::{mesh_from_owned_brep, CadGeometry, CadObject};
use std::sync::Arc;

fn parse(raw: &str) -> DslValue {
    semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::parse(raw, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("json"))
}

fn member<'a>(value: &'a DslValue, key: &str) -> &'a DslValue {
    value.get(key).unwrap_or_else(|| panic!("{key} is missing in {value:?}"))
}

fn text<'a>(value: &'a DslValue, key: &str) -> &'a str {
    member(value, key).as_str().unwrap_or_else(|| panic!("{key} is a text"))
}

fn close(want: &DslValue, got: &DslValue) -> bool {
    match (want, got) {
        (DslValue::Array(want), DslValue::Array(got)) => want.len() == got.len() && want.iter().zip(got).all(|(want, got)| close(want, got)),
        (DslValue::Object(want), DslValue::Object(got)) => want.len() == got.len() && want.iter().all(|(key, want)| got.iter().any(|(other, got)| other == key && close(want, got))),
        (DslValue::Number(_), DslValue::Number(_)) => want.as_f64().zip(got.as_f64()).is_some_and(|(want, got)| (want - got).abs() <= 1e-9 * want.abs().max(1.0)),
        _ => want == got,
    }
}

fn shared() -> DslValue {
    parse(&std::fs::read_to_string(fixture_path!("../../../../../../../../../🎬️interaction-spec/🧪️tests/🧫️fixtures/🪜️second-vocabulary/🔣️.json")).expect("shared fixture"))
}

fn cases<'a>(fixture: &'a DslValue, kind: &'a str) -> impl Iterator<Item = &'a DslValue> {
    let found: Vec<&DslValue> = member(fixture, "cases").as_array().expect("cases").iter().filter(|case| text(case, "kind") == kind).collect();
    assert!(!found.is_empty(), "no {kind} case");
    found.into_iter()
}

fn session_at(id: &str, state: &str, context: &DslValue) -> CadEngagementScratch {
    let context = context.as_object().unwrap_or_default().iter().cloned().collect();
    CadEngagementScratch { interaction_id: id.into(), state: state.into(), context: CadEngagementContext(context), pane: CadPaneId::Building, last_response: None, frames: Vec::new(), confirmed_in: None, scene: AttachedScene::default(), result: Default::default() }
}

#[semio_framework_async_macros::async_test]
async fn a_part_with_rise_is_sheared_along_its_depth() {
    let fixture = shared();
    for case in cases(&fixture, "rise") {
        let name = text(case, "name");
        let want = member(case, "expect");
        let part = display::PartBox::read(member(case, "part"));
        assert_eq!(part.is_none(), want.is_null(), "{name}");
        let Some(part) = part else { continue };
        let heights = DslValue::Array(part.corners().iter().map(|corner| DslValue::float(corner[2])).collect());
        assert!(close(member(want, "cornerHeights"), &heights), "{name}: {heights:?}");
        assert!(close(member(want, "volume"), &DslValue::float(part.volume())), "{name}");
    }
}

#[semio_framework_async_macros::async_test]
async fn wires_join_the_selected_curves() {
    let fixture = shared();
    let mut curves: Vec<(&str, scene::Wire)> = Vec::new();
    for object in member(member(&fixture, "scene"), "objects").as_array().expect("objects").iter().filter(|object| object.get("points").is_some()) {
        let points: Vec<[f64; 3]> = member(object, "points").as_array().expect("points").iter().filter_map(parse_vec3).collect();
        let length = points.windows(2).map(|pair| scene::distance_between(pair[0], pair[1])).sum::<f64>();
        let owner = object.get("object").and_then(DslValue::as_str).unwrap_or_else(|| text(object, "id"));
        match curves.last_mut().filter(|(curve, wire)| *curve == owner && wire.points.last() == points.first()) {
            Some((_, wire)) => {
                wire.ids.push(text(object, "id").to_string());
                wire.points.extend_from_slice(&points[1..]);
                wire.length += length;
            }
            None => curves.push((owner, scene::Wire { ids: vec![text(object, "id").to_string()], points, length })),
        }
    }
    let index = SceneIndex::default().with_curves(curves.into_iter().map(|(_, wire)| wire));
    for case in cases(&fixture, "wires") {
        let got = index.wires(member(case, "selection"));
        assert!(close(member(case, "expect"), &got), "{}: {got:?}", text(case, "name"));
    }
}

#[semio_framework_async_macros::async_test]
async fn typed_entry_offers_only_the_rows_whose_guard_holds() {
    let fixture = shared();
    for case in cases(&fixture, "when") {
        let name = text(case, "name");
        let mut value = parse(r#"{"id":"t","version":"1","machine":{"initial":"size","states":[{"name":"size"},{"name":"other"}]},"commit":{"operation":{"action":"construct.parts"}}}"#);
        if let DslValue::Object(entries) = &mut value {
            entries.push(("guards".to_string(), member(case, "guards").clone()));
            entries.push(("interaction".to_string(), DslValue::object([("scalarEntry".to_string(), member(case, "rows").clone())])));
        }
        let spec = InteractionSpec::from_value(value).expect("spec");
        let compiled = Compiled::new(&spec);
        let session = session_at("t", text(case, "state"), member(case, "context"));
        let offered = DslValue::Array(offered_scalar_entries(&compiled, &session).iter().map(|row| DslValue::String(row.event.clone())).collect());
        let want = member(case, "expect");
        assert_eq!(member(want, "offered"), &offered, "{name}");
        let bare = match typed_entry(&compiled, &session) {
            TypedEntry::Event(event) => DslValue::String(event),
            _ => DslValue::Null,
        };
        assert_eq!(member(want, "bare"), &bare, "{name}");
    }
}

#[semio_framework_async_macros::async_test]
async fn field_exists_truth_and_equality_read_as_the_fixture_says() {
    let fixture = shared();
    for case in cases(&fixture, "expression") {
        let expr = Expr::from_value(member(case, "expr").clone()).expect("expression");
        let context = member(case, "context").as_object().unwrap_or_default().iter().cloned().collect();
        let got = evaluate_expr(&expr, &ExprEnv { context: &context, event: None, definitions: None, result: None }, &HashMap::new());
        assert!(close(member(case, "expect"), &got), "{}: {got:?}", text(case, "name"));
    }
}

#[semio_framework_async_macros::async_test]
async fn a_repeating_tool_starts_again_with_its_carried_fields() {
    let fixture = shared();
    for case in cases(&fixture, "repeat") {
        let name = text(case, "name");
        let spec = InteractionSpec::from_value(member(case, "spec").clone()).expect("spec");
        let session = session_at(&spec.id, "done", member(case, "context"));
        let next = restarted(&Compiled::new(&spec), &session).expect("repeats");
        let want = member(case, "expect");
        assert_eq!(next.state, text(want, "state"), "{name}");
        let context = DslValue::Object(next.context.0.into_iter().collect());
        assert!(close(member(want, "context"), &context), "{name}: {context:?}");
    }
}

#[semio_framework_async_macros::async_test]
async fn a_sloped_part_is_previewed_by_its_twelve_edges() {
    let spec = InteractionSpec::from_value(parse(
        r#"{"id":"t","version":"1","machine":{"initial":"s","states":[{"name":"s"}]},"display":{"states":[{"state":"s","items":[{"kind":"parts","id":"p","parts":{"kind":"const","value":[{"origin":[0,0,0],"extent":[2,4,0.2],"rise":1}]}}]}]},"commit":{"operation":{"action":"construct.parts"}}}"#,
    ))
    .expect("spec");
    let preview = display::viewport(&Compiled::new(&spec), &session_at("t", "s", &DslValue::Null), Terminology::Native);
    assert_eq!(preview.items.len(), 12);
    assert!(preview.items.iter().all(|item| text(item, "kind") == "segment"));
}

#[semio_framework_async_macros::async_test]
async fn selection_records_carry_the_measures_their_operand_defines() {
    let mut kernel = Brep::new();
    let edge = curve("edge", &[[0.0, 0.0, 0.0], [0.0, 3.0, 4.0]], false);
    let solid = solid_object(&mut kernel, "spatial.shape.primitive.box", CadObjectName::literal("box".to_string()), [0.0; 3], [2.0, 3.0, 4.0], [0.0, 0.0, 0.0, 1.0], &|_: &str| "box".to_string()).expect("box");
    let scene = CommitScene::new(vec![solid], None).with_created(&[edge]);
    let line = selection_record(&scene, None, "edge");
    assert_eq!(text(&line, "kind"), "edge");
    assert!(close(&DslValue::float(5.0), member(&line, "length")));
    assert!(close(&parse("[0,0.6,0.8]"), member(&line, "direction")));
    assert!(close(&parse("[0,3,4]"), member(&line, "end")));
    assert!(close(&DslValue::float(24.0), member(&selection_record(&scene, None, "box"), "volume")));
}

/// 〰️ A curve object through `points` as a construction creates it.
fn curve(id: &str, points: &[[f64; 3]], closed: bool) -> CreatedObject {
    wires::curve_object(wires::POLYLINE_TYPOLOGY, CadObjectName::literal(id.to_string()), &wires::line_run(points, closed), &|_: &str| id.to_string()).expect("curve")
}

fn committed(action: &str, produces: &str, params: &str, scene: &CommitScene) -> CommitOutcome {
    let spec = InteractionSpec::from_value(parse(&format!(
        r#"{{"id":"t","version":"1","produces":{{"typology":"{produces}"}},"machine":{{"initial":"s","states":[{{"name":"s","final":true}}]}},"commit":{{"operation":{{"action":"{action}","params":{params}}}}}}}"#
    )))
    .expect("spec");
    commit_compiled(&mut Brep::new(), &Compiled::new(&spec), &session_at("t", "s", &DslValue::Null), scene, 0, |_| "made".to_string()).expect("outcome")
}

/// 🧱️ The created object of a replacement as the document holds it: its topology owned under its own handle.
fn persisted(outcome: CommitOutcome, id: &str, geometry: &mut CadGeometry) -> CadObject {
    let CommitOutcome::Replace(replacement) = outcome else { panic!("{id}: {outcome:?}") };
    let created = replacement.created.into_iter().next().expect("created");
    let mut object = created.object;
    object.id = id.to_string();
    let snapshot = created.geometry.expect("owned topology");
    let handle = format!("owned-{id}");
    object.solid_handle = Some(handle.clone());
    geometry.owned_meshes.insert(handle.clone(), ArcLease::new(Arc::new(mesh_from_owned_brep(&snapshot).expect("tessellation"))));
    geometry.owned_breps.insert(handle, ArcLease::new(Arc::new(snapshot)));
    object
}

#[semio_framework_async_macros::async_test]
async fn selection_volumes_are_exact_computed_once_and_equal_to_the_committed_measure() {
    let mut kernel = Brep::new();
    let next = |name: &'static str| move |_: &str| name.to_string();
    let wall = solid_object(&mut kernel, "building.building.wall", CadObjectName::literal("wall".to_string()), [0.0; 3], [4.0, 0.2, 2.7], [0.0, 0.0, 0.0, 1.0], &next("wall")).expect("wall");
    let cylinder = solid_object(&mut kernel, "spatial.shape.solid.cylinder", CadObjectName::literal("cylinder".to_string()), [10.0, 0.0, 0.0], [1.0, 1.0, 2.0], [0.0, 0.0, 0.0, 1.0], &next("cylinder")).expect("cylinder");
    let mut geometry = CadGeometry::default();
    let openings = r#"{"hostId":{"kind":"const","value":"wall"},"openings":{"kind":"const","value":[{"origin":[1.5,-0.05,0],"extent":[1,0.3,2]}]},"parts":{"kind":"const","value":[]}}"#;
    let cut = persisted(committed("construct.hosted", "building.building.wall", openings, &CommitScene::new(vec![wall], None)), "wall", &mut geometry);
    let slope = r#"{"parts":{"kind":"const","value":[{"origin":[20,0,3],"extent":[2,4,0.2],"rise":1}]}}"#;
    let roof = persisted(committed("construct.parts", "building.building.roof", slope, &CommitScene::default()), "roof", &mut geometry);
    let scene = CommitScene::new(vec![cut, cylinder, roof], Some(geometry));
    let ids: Vec<String> = ["wall", "cylinder", "roof"].map(str::to_string).to_vec();
    let mut session = start_session("transform.move", CadPaneId::Building).expect("session");
    assert!(apply_event(&mut session, "start", None));
    let index = Arc::new(SceneIndex::build(&scene));
    attach_scene(&mut session, Arc::clone(&index));
    assert!(inject_selection(&mut session, &scene, &ids));
    let records = session.context.0.get("targets").and_then(DslValue::as_array).expect("targets").to_vec();
    for (record, expected) in records.iter().zip([4.0 * 0.2 * 2.7 - 1.0 * 0.2 * 2.0, std::f64::consts::PI * 0.25 * 2.0, 2.0 * 4.0 * 0.2]) {
        let id = text(record, "id");
        let volume = member(record, "volume").as_f64().expect("volume");
        assert!((volume - expected).abs() <= 1e-6 * expected, "{id}: {volume} against {expected}");
        let outcome = committed("measure.solidVolume", "", &format!(r#"{{"solidId":{{"kind":"const","value":"{id}"}}}}"#), &scene);
        let CommitOutcome::Measured(measurement) = outcome else { panic!("{id}: {outcome:?}") };
        assert!((measurement.value - volume).abs() <= 1e-9, "{id}: {} committed, {volume} selected", measurement.value);
    }
    assert_eq!(index.computed(), 3);
    inject_selection(&mut session, &scene, &ids);
    apply_event(&mut session, "pointer.move", Some(&vec3_json([1.0, 1.0, 0.0])));
    assert_eq!(index.computed(), 3, "measures are computed once per object and scene revision, never by a move");
}

#[semio_framework_async_macros::async_test]
async fn a_typed_length_places_the_point_along_the_cursor_direction() {
    let spec = InteractionSpec::from_value(parse(
        r#"{"id":"t","version":"1","machine":{"initial":"s","states":[{"name":"s","on":[
            {"event":"pointer.move","transitions":[{"effects":[{"mutation":"assign","target":{"root":"context","segments":[{"kind":"field","name":"cursor"}]},"value":{"kind":"path","root":"event","segments":[{"kind":"field","name":"point"}]}}]}]},
            {"event":"pointer.down","transitions":[{"effects":[{"mutation":"append","target":{"root":"context","segments":[{"kind":"field","name":"points"}]},"value":{"kind":"path","root":"event","segments":[{"kind":"field","name":"point"}]}}]}]}]}]},
            "interaction":{"lengthEntry":[{"state":"s","anchor":"points.@last","field":"cursor","unit":"m","min":0,"max":8}]},"commit":{"operation":{"action":"construct.parts"}}}"#,
    ))
    .expect("spec");
    let compiled = Compiled::new(&spec);
    let mut session = session_at("t", "s", &parse(r#"{"points":[[1,1,0]],"cursor":[4,5,0]}"#));
    assert!(matches!(typed_entry(&compiled, &session), TypedEntry::Event(event) if event == "set.length"));
    assert!(apply_event_compiled(&compiled, &mut session, "set.length", Some(&DslValue::float(2.0)), 0));
    assert!(close(&parse("[[1,1,0],[2.2,2.6,0]]"), session.context.0.get("points").expect("points")));
    session.context.0.insert("cursor".to_string(), parse("[12.2,2.6,0]"));
    assert!(apply_event_compiled(&compiled, &mut session, "set.length", Some(&DslValue::float(50.0)), 0));
    assert!(close(&parse("[10.2,2.6,0]"), &session.context.0.get("points").and_then(DslValue::as_array).expect("points")[2]), "clamped to the row's maximum");
}

#[semio_framework_async_macros::async_test]
async fn offered_values_show_label_unit_and_range_in_both_languages() {
    let mut session = start_session("curve.line", CadPaneId::Shape).expect("session");
    assert!(apply_event(&mut session, "start", None));
    assert!(apply_event(&mut session, "pointer.down", Some(&vec3_json([0.0, 0.0, 0.0]))));
    assert!(apply_event(&mut session, "pointer.move", Some(&vec3_json([2.5, 0.0, 0.0]))));
    let length = offered_values(&session).into_iter().find(|value| value.event == "set.length").expect("length row");
    assert_eq!(length.text(Terminology::Native, Locale::En), "Length: 2.5 m (≥ 0 m)");
    assert_eq!(length.text(Terminology::Native, Locale::De), "Länge: 2,5 m (≥ 0 m)");
}

#[semio_framework_async_macros::async_test]
async fn every_typed_value_of_the_catalog_has_a_name_in_both_languages() {
    for entry in catalog() {
        let spec = spec_by_id(&entry.id).expect("spec");
        let rows = spec.interaction.scalar_entry.iter().map(|row| (row.field.clone(), row.event.clone()));
        let handlers = spec.machine.states.iter().flat_map(|state| state.on.iter()).filter(|handler| handler.event.starts_with("set.")).map(|handler| (String::new(), handler.event.clone()));
        for (field, event) in rows.chain(handlers) {
            let suffix = event.trim_start_matches("set.").to_string();
            assert_ne!(typed::value_label(&field, &event), LocalizedLabel::data(suffix), "{}: {event} has no name", entry.id);
        }
    }
}

#[semio_framework_async_macros::async_test]
async fn a_picked_curve_is_one_whole_wire_measured_exactly() {
    let square = curve("loop", &[[0.0, 0.0, 0.0], [2.0, 0.0, 0.0], [2.0, 2.0, 0.0]], true);
    let scene = CommitScene::default().with_created(&[square]);
    let got = SceneIndex::build(&scene).wires(&parse(r#"["loop","loop"]"#));
    let row = got.as_array().and_then(|rows| rows.first().filter(|_| rows.len() == 1)).expect("one wire");
    assert_eq!(member(row, "closed"), &DslValue::Bool(true));
    assert!(close(&DslValue::float(4.0 + 8.0_f64.sqrt()), member(row, "length")));
    let record = selection_record(&scene, None, "loop");
    assert!(close(&DslValue::float(2.0), member(&record, "area")));
}

#[semio_framework_async_macros::async_test]
async fn a_tool_repeats_only_while_its_repeat_expression_holds() {
    let spec = InteractionSpec::from_value(parse(
        r#"{"id":"t","version":"1","definitions":[{"name":"chain","value":{"kind":"path","root":"context","segments":[{"kind":"field","name":"chain"}]}}],"machine":{"initial":"s","states":[{"name":"s","final":true}]},"commit":{"repeat":{"kind":"definition","name":"chain"},"carry":["chain"],"operation":{"action":"curve.line"}}}"#,
    ))
    .expect("spec");
    let compiled = Compiled::new(&spec);
    assert!(restarted(&compiled, &session_at("t", "s", &parse(r#"{"chain":false}"#))).is_none());
    let next = restarted(&compiled, &session_at("t", "s", &parse(r#"{"chain":true,"points":[1]}"#))).expect("restart");
    assert_eq!(next.context.0.len(), 1);
    let flag = semio_s_artifact_cad_cad_interaction_spec::Repeat::from_value(DslValue::Bool(true)).expect("repeat");
    assert_eq!(semio_framework_value::ToValue::to_value(&flag), DslValue::Bool(true));
}

#[semio_framework_async_macros::async_test]
async fn markers_are_numbered_tags_and_rows_with_a_null_member_are_skipped() {
    let spec = InteractionSpec::from_value(parse(
        r#"{"id":"t","version":"1","machine":{"initial":"s","states":[{"name":"s","final":true}]},"display":{"states":[{"state":"s","items":[{"kind":"markers","id":"order","items":{"kind":"path","root":"context","segments":[{"kind":"field","name":"rows"}]}}]}]},"commit":{"operation":{"action":"curve.line"}}}"#,
    ))
    .expect("spec");
    let compiled = Compiled::new(&spec);
    let session = session_at("t", "s", &parse(r#"{"rows":[{"position":[1,2,0],"value":1},{"position":null,"value":2},{"position":[3,2,0],"value":null},{"position":[5,2,0],"value":3}]}"#));
    let values = display::display_values(&compiled, &session, Terminology::Native, Locale::En);
    assert!(close(&parse(r#"[{"position":[1,2,0],"value":1,"text":"1"},{"position":[5,2,0],"value":3,"text":"3"}]"#), member(&values[0], "items")));
    let tags = display::viewport(&compiled, &session, Terminology::Native).annotations;
    assert!(matches!(tags.as_slice(), [PreviewAnnotation::Label { text: first, .. }, PreviewAnnotation::Label { text: second, .. }] if first[0] == "1" && second[1] == "3"), "{tags:?}");
    assert!(display::viewport(&compiled, &session_at("t", "s", &parse(r#"{"rows":[]}"#)), Terminology::Native).annotations.is_empty());
}

#[semio_framework_async_macros::async_test]
async fn every_listed_entity_is_highlighted_by_its_outline() {
    let spec = InteractionSpec::from_value(parse(
        r#"{"id":"t","version":"1","machine":{"initial":"s","states":[{"name":"s","final":true}]},"display":{"states":[{"state":"s","items":[{"kind":"entity-highlight","id":"h","geometryEntityKind":"solid","entityId":{"kind":"const","value":["a",null,"b#2"]}}]}]},"commit":{"operation":{"action":"curve.line"}}}"#,
    ))
    .expect("spec");
    let mut kernel = Brep::new();
    let objects = ["a", "b", "c"].iter().enumerate().map(|(at, id)| solid_object(&mut kernel, "building.building.wall", CadObjectName::literal(id.to_string()), [at as f64 * 10.0, 0.0, 0.0], [4.0, 0.2, 2.7], [0.0, 0.0, 0.0, 1.0], &|_: &str| id.to_string()).expect("box")).collect();
    let compiled = Compiled::new(&spec);
    assert!(compiled.uses_scene);
    let mut session = session_at("t", "s", &DslValue::Null);
    attach_scene(&mut session, Arc::new(SceneIndex::build(&CommitScene::new(objects, None))));
    let items = display::viewport(&compiled, &session, Terminology::Native).items;
    assert_eq!(items.len(), 10, "four ring edges and a centre line for each listed wall");
    assert!(items.iter().all(|item| member(item, "from").as_array().is_some_and(|from| from[0].as_f64() < Some(15.0))));
}

#[semio_framework_async_macros::async_test]
async fn a_circle_measures_its_closed_forms_not_its_samples() {
    let run = vec![semio_framework_3d_brep_engine::CurvePiece::Arc { center: [1.0, 1.0, 0.0], normal: [0.0, 0.0, 1.0], from: [3.0, 1.0, 0.0], sweep: std::f64::consts::TAU }];
    let circle = wires::curve_object(wires::CIRCLE_TYPOLOGY, CadObjectName::literal("circle".to_string()), &run, &|_: &str| "circle".to_string()).expect("circle");
    let record = selection_record(&CommitScene::default().with_created(&[circle]), None, "circle");
    assert!(close(&DslValue::float(4.0 * std::f64::consts::PI), member(&record, "length")));
    assert!(close(&DslValue::float(4.0 * std::f64::consts::PI), member(&record, "area")));
}
