//! 🧲️ The interaction-richness laws: the shared display, scene and commit fixtures, named definitions, the click
//! without a preceding move and the speed budgets of one pointer move.
//! @see [`super::super`]

use super::*;
use semio_framework_3d_brep_engine::{Brep, BrepKernel};
use semio_framework_test_fixtures::fixture_path;
use semio_s_artifact_cad_cad_model::geometry::CadObject;
use semio_s_artifact_stdio_semio_brep::schema::snapshot::body::body_from_snapshot;

fn parse(raw: &str) -> DslValue {
    semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::parse(raw, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("json"))
}

fn fixture(raw: std::io::Result<String>) -> DslValue {
    parse(&raw.expect("shared fixture"))
}

fn member<'a>(value: &'a DslValue, key: &str) -> &'a DslValue {
    value.get(key).unwrap_or_else(|| panic!("{key} is missing in {value:?}"))
}

fn list<'a>(value: &'a DslValue, key: &str) -> &'a [DslValue] {
    member(value, key).as_array().unwrap_or_else(|| panic!("{key} is a list"))
}

fn name_of(case: &DslValue) -> &str {
    member(case, "name").as_str().expect("case name")
}

fn close(want: &DslValue, got: &DslValue) -> bool {
    match (want, got) {
        (DslValue::Array(want), DslValue::Array(got)) => want.len() == got.len() && want.iter().zip(got).all(|(want, got)| close(want, got)),
        (DslValue::Object(want), DslValue::Object(got)) => want.len() == got.len() && want.iter().all(|(key, want)| got.iter().any(|(other, got)| other == key && close(want, got))),
        (DslValue::Number(_), DslValue::Number(_)) => want.as_f64().zip(got.as_f64()).is_some_and(|(want, got)| (want - got).abs() <= 1e-9 * want.abs().max(1.0)),
        _ => want == got,
    }
}

fn spec_of(raw: &str) -> InteractionSpec {
    semio_framework_pack_json::from_json_str(raw, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("test spec")
}

fn synthetic(states: &str, display: &str, guards: &str, definitions: &str) -> InteractionSpec {
    spec_of(&format!(
        r#"{{"id":"t","version":"1","definitions":{definitions},"guards":{guards},"machine":{{"initial":"s","states":{states}}},"display":{{"states":{display}}},"commit":{{"operation":{{"kind":"action","action":"construct.parts"}}}}}}"#
    ))
}

fn blank(state: &str, context: &DslValue) -> CadEngagementScratch {
    let context = context.as_object().unwrap_or_default().iter().cloned().collect();
    CadEngagementScratch { interaction_id: "t".into(), state: state.into(), context: CadEngagementContext(context), pane: CadPaneId::Building, last_response: None, frames: Vec::new(), confirmed_in: None, scene: AttachedScene::default(), result: Default::default() }
}

#[semio_framework_async_macros::async_test]
async fn display_item_fixture_evaluates_every_case_in_both_languages() {
    let fixture = fixture(std::fs::read_to_string(fixture_path!("../../../../../../../../../🎬️interaction-spec/🧪️tests/🧫️fixtures/🖼️display-items/🔣️.json")));
    for case in list(&fixture, "cases") {
        let name = name_of(case);
        let item = semio_framework_pack_json::to_json_string(member(case, "item"));
        let spec = synthetic(r#"[{"name":"s"}]"#, &format!(r#"[{{"state":"s","items":[{item}]}}]"#), "[]", "[]");
        let compiled = Compiled::new(&spec);
        let session = blank("s", case.get("context").unwrap_or(&DslValue::Null));
        let shown: Vec<Vec<DslValue>> = [Locale::En, Locale::De].into_iter().map(|locale| display::display_values(&compiled, &session, Terminology::Native, locale)).collect();
        let expect = member(case, "expect");
        if member(expect, "visible") == &DslValue::Bool(false) {
            assert!(shown[0].is_empty(), "{name}: hidden, got {:?}", shown[0]);
            continue;
        }
        let got = shown[0].first().unwrap_or_else(|| panic!("{name}: visible"));
        for (key, want) in expect.as_object().expect("expect") {
            match key.as_str() {
                "visible" => {}
                "text" => {
                    for (language, values) in ["en", "de"].into_iter().zip(&shown) {
                        assert_eq!(values[0].get("text"), want.get(language), "{name} {language}");
                    }
                }
                "rows" | "items" => {
                    let rows = list(got, key);
                    let wanted = want.as_array().expect("rows");
                    assert_eq!(rows.len(), wanted.len(), "{name}: rows");
                    for (index, (row, want)) in rows.iter().zip(wanted).enumerate() {
                        for (key, want) in want.as_object().expect("row") {
                            if key == "text" {
                                for (language, values) in ["en", "de"].into_iter().zip(&shown) {
                                    assert_eq!(list(&values[0], if rows.iter().any(|row| row.get("position").is_some()) { "items" } else { "rows" })[index].get("text"), want.get(language), "{name} {language}");
                                }
                            } else {
                                assert!(close(want, member(row, key)), "{name}: row {key}");
                            }
                        }
                    }
                }
                _ if want.is_null() => assert!(got.get(key).is_none(), "{name}: {key} is absent"),
                _ => assert!(close(want, member(got, key)), "{name}: {key} want {want:?}, got {got:?}"),
            }
        }
    }
}

#[semio_framework_async_macros::async_test]
async fn an_angle_with_a_sweep_turns_as_far_as_it_says() {
    use std::f64::consts::{FRAC_PI_2, PI};
    for (sweep, text, drawn_as_annotation) in [(1.5 * PI, Some("270.0°"), false), (-FRAC_PI_2, Some("90.0°"), true), (7.0, None, false)] {
        let spec = synthetic(
            r#"[{"name":"s"}]"#,
            &format!(r#"[{{"state":"s","items":[{{"kind":"angle","id":"a","center":{{"kind":"const","value":[1,1,2]}},"from":{{"kind":"const","value":[3,1,2]}},"to":{{"kind":"const","value":[1,3,2]}},"sweep":{{"kind":"const","value":{sweep}}}}}]}}]"#),
            "[]",
            "[]",
        );
        let compiled = Compiled::new(&spec);
        let session = blank("s", &DslValue::Null);
        let shown = display::display_values(&compiled, &session, Terminology::Native, Locale::En);
        let Some(text) = text else {
            assert!(shown.is_empty(), "a turn beyond a full circle is hidden");
            continue;
        };
        assert_eq!(member(&shown[0], "text").as_str(), Some(text));
        assert!(close(&vec3_json([1.0, -1.0, 2.0]), member(&shown[0], "to")), "{:?}", shown[0]);
        assert!((member(&shown[0], "value").as_f64().expect("value") - sweep).abs() < 1e-12);
        let preview = display::viewport(&compiled, &session, Terminology::Native);
        assert_eq!(preview.annotations.iter().any(|annotation| matches!(annotation, PreviewAnnotation::Angle { .. })), drawn_as_annotation);
        assert_eq!(preview.items.is_empty(), drawn_as_annotation);
    }
}

#[semio_framework_async_macros::async_test]
async fn closed_flat_curves_and_planes_carry_their_normal() {
    let mut kernel = Brep::new();
    for (object, normal) in [
        (r#"{"id":"o","typology":"spatial.shape.curve.polyline","points":[[0,0,0],[4,0,0],[4,3,0],[0,3,0],[0,0,0]]}"#, Some([0.0, 0.0, 1.0])),
        (r#"{"id":"o","typology":"spatial.shape.curve.polyline","points":[[0,0,0],[0,3,0],[4,3,0],[4,0,0],[0,0,0]]}"#, Some([0.0, 0.0, -1.0])),
        (r#"{"id":"o","typology":"spatial.shape.curve.polyline","points":[[0,0,0],[4,0,0],[4,0,3],[0,0,3],[0,0,0]]}"#, Some([0.0, -1.0, 0.0])),
        (r#"{"id":"o","typology":"spatial.shape.surface.plane","origin":[0,0,1],"extent":[4,3,0.02]}"#, Some([0.0, 0.0, 1.0])),
        (r#"{"id":"o","typology":"spatial.shape.curve.polyline","points":[[0,0,0],[4,0,0],[4,3,1],[0,3,0],[0,0,0]]}"#, None),
        (r#"{"id":"o","typology":"spatial.shape.curve.polyline","points":[[0,0,0],[4,0,0],[4,0,3]]}"#, None),
    ] {
        let scene = CommitScene::default().with_created(&[object_of(&parse(object), &mut kernel)]);
        let record = selection_record(&scene, None, "o");
        match normal {
            Some(normal) => assert!(close(&vec3_json(normal), member(&record, "normal")), "{object}: {record:?}"),
            None => assert!(record.get("normal").is_none(), "{object}: {record:?}"),
        }
    }
}

#[semio_framework_async_macros::async_test]
async fn a_dragged_extrusion_is_the_signed_share_along_the_direction() {
    let spec = synthetic(r#"[{"name":"s","on":[{"event":"go","transitions":[{"effects":[{"mutation":"action","action":"command.assignExtrusionDistance"}]}]}]}]"#, "[]", "[]", "[]");
    for (point, distance) in [("[2,3,1.5]", 1.5), ("[1,1,-2.5]", -2.5), ("[4,5,0]", 0.0)] {
        let context = parse(&format!(r#"{{"origin":[1,1,0],"direction":[0,0,1],"points":{{"distancePoint":{point}}}}}"#));
        let mut session = blank("s", &context);
        assert!(apply_event_compiled(&Compiled::new(&spec), &mut session, "go", None, 0));
        assert_eq!(session.context.0.get("distance").and_then(DslValue::as_f64), Some(distance), "{point}");
    }
}

#[semio_framework_async_macros::async_test]
async fn a_mitred_part_shifts_its_far_corners_along_the_width() {
    let part = display::PartBox::read(&parse(r#"{"origin":[1,2,0],"extent":[4,0.3,3],"mitre":[0.3,-0.3]}"#)).expect("part");
    let corners = part.corners();
    for (at, corner) in [[1.0, 2.0, 0.0], [5.0, 2.0, 0.0], [4.7, 2.3, 0.0], [1.3, 2.3, 0.0]].into_iter().enumerate() {
        assert!(close(&vec3_json(corner), &vec3_json(corners[at])), "{at}: {:?}", corners[at]);
        assert!(close(&vec3_json([corner[0], corner[1], 3.0]), &vec3_json(corners[at + 4])), "{at} top: {:?}", corners[at + 4]);
    }
    assert!(display::PartBox::read(&parse(r#"{"origin":[0,0,0],"extent":[0.5,0.3,3],"mitre":[0.3,-0.3]}"#)).is_none());
    assert!(display::PartBox::read(&parse(r#"{"origin":[0,0,0],"extent":[4,0.3,3],"mitre":["a",0]}"#)).is_none());
    let spec = synthetic(r#"[{"name":"s"}]"#, r#"[{"state":"s","items":[{"kind":"parts","id":"p","parts":{"kind":"const","value":[{"origin":[1,2,0],"extent":[4,0.3,3],"mitre":[0.3,-0.3]}]}}]}]"#, "[]", "[]");
    assert_eq!(display::viewport(&Compiled::new(&spec), &blank("s", &DslValue::Null), Terminology::Native).items.len(), 12);
}

#[semio_framework_async_macros::async_test]
async fn the_host_line_of_a_mitred_wall_is_its_own_axis() {
    for (mitre, start, end) in [("[0.3,-0.3]", 0.15, 3.85), ("[-0.3,0.3]", -0.15, 4.15), ("[0.3,0.3]", 0.15, 4.15)] {
        let params = HashMap::from([("parts".to_string(), parse(&format!(r#"[{{"origin":[0,0,0],"extent":[4,0.3,3],"mitre":{mitre}}}]"#)))]);
        let context = HashMap::new();
        let next_id = |_: &str| "wall".to_string();
        let outcome = construct::parts(&mut Brep::new(), &Request { scene: &CommitScene::default(), context: &context, params: &params, typology: "building.building.wall", name: &CadObjectName::literal("Wall"), next_id: &next_id }).expect("a wall");
        let CommitOutcome::Replace(replacement) = outcome else { panic!("a replacement") };
        let index = SceneIndex::build(&CommitScene::default().with_created(&replacement.created));
        let host = index.host_at([2.0, 0.15, 0.0], &["building.building.wall".to_string()], 0.5);
        assert!(close(&vec3_json([start, 0.15, 0.0]), member(&host, "start")), "{mitre}: {host:?}");
        assert!(close(&vec3_json([end, 0.15, 0.0]), member(&host, "end")), "{mitre}: {host:?}");
        assert!(close(&DslValue::float(0.3), member(&host, "thickness")), "{mitre}: {host:?}");
    }
}

fn piece_of(piece: &DslValue) -> CurvePiece {
    let point = |key: &str| parse_vec3(member(piece, key)).expect("point");
    let numbers = |key: &str| list(piece, key).iter().map(|value| value.as_f64().expect("number")).collect::<Vec<_>>();
    match member(piece, "kind").as_str() {
        Some("line") => CurvePiece::Line { from: point("from"), to: point("to") },
        Some("arc") => CurvePiece::Arc { center: point("center"), normal: point("normal"), from: point("from"), sweep: member(piece, "sweep").as_f64().expect("sweep") },
        _ => CurvePiece::Spline { degree: member(piece, "degree").as_f64().expect("degree") as usize, knots: numbers("knots"), controls: list(piece, "controls").iter().map(|control| parse_vec3(control).expect("control")).collect(), weights: numbers("weights") },
    }
}

#[semio_framework_async_macros::async_test]
async fn selection_measures_fixture_matches_every_record() {
    let fixture = fixture(std::fs::read_to_string(fixture_path!("../../../../../../../../../🎬️interaction-spec/🧪️tests/🧫️fixtures/📏️selection-measures/🔣️.json")));
    let tolerance = member(&fixture, "tolerance").as_f64().expect("tolerance");
    let mut kernel = Brep::new();
    for case in list(&fixture, "cases") {
        let name = name_of(case);
        let row = member(case, "object");
        let id = member(row, "id").as_str().expect("id");
        let created = match row.get("pieces").and_then(DslValue::as_array) {
            Some(pieces) => wires::curve_object(member(row, "typology").as_str().expect("typology"), CadObjectName::literal(id), &pieces.iter().map(piece_of).collect::<Vec<_>>(), &|_: &str| id.to_string()).expect("curve"),
            None => object_of(row, &mut kernel),
        };
        let record = selection_record(&CommitScene::default().with_created(&[created]), None, id);
        let expect = member(case, "expect");
        assert_eq!(member(&record, "kind").as_str(), member(expect, "kind").as_str(), "{name}");
        for measure in ["length", "area", "volume"] {
            match member(expect, measure).as_f64() {
                Some(want) => assert!(record.get(measure).and_then(DslValue::as_f64).is_some_and(|got| (got - want).abs() <= tolerance * want.abs().max(1.0)), "{name}: {measure} want {want}, got {record:?}"),
                None => assert!(record.get(measure).is_none(), "{name}: no {measure}, got {record:?}"),
            }
        }
    }
}

#[semio_framework_async_macros::async_test]
async fn a_state_with_a_pointer_axis_publishes_it_and_keeps_snaps_on_it() {
    let spec = synthetic(
        r#"[{"name":"s","pointerAxis":{"origin":{"kind":"const","value":[1,2,0]},"direction":{"kind":"const","value":[0,0,2]}},"on":[{"event":"go","transitions":[{"effects":[{"mutation":"scene.snap","point":{"kind":"const","value":[1,2,2.9]},"tolerance":{"kind":"const","value":0.5},"assignTo":{"root":"context","segments":[{"kind":"field","name":"result"}]}}]}]}]}]"#,
        "[]",
        "[]",
        "[]",
    );
    let compiled = Compiled::new(&spec);
    let mut session = blank("s", &DslValue::Null);
    let preview = display::viewport(&compiled, &session, Terminology::Native);
    assert_eq!(preview.items[0].get("kind").and_then(DslValue::as_str), Some("pointer-axis"));
    assert!(close(&vec3_json([0.0, 0.0, 1.0]), member(&preview.items[0], "axis")));
    let ledge = object_of(&parse(r#"{"id":"o","typology":"spatial.shape.curve.polyline","points":[[1.3,2,3],[4,2,3]]}"#), &mut Brep::new());
    attach_scene(&mut session, Arc::new(SceneIndex::build(&CommitScene::default().with_created(&[ledge]))));
    assert!(apply_event_compiled(&compiled, &mut session, "go", None, 0));
    let result = session.context.0.get("result").expect("snap");
    assert!(close(&vec3_json([1.0, 2.0, 3.0]), member(result, "point")), "{result:?}");
}

fn object_of(row: &DslValue, kernel: &mut Brep) -> CreatedObject {
    let id = member(row, "id").as_str().expect("id").to_string();
    let typology = member(row, "typology").as_str().expect("typology").to_string();
    let next_id = |_: &str| id.clone();
    if let Some(points) = row.get("points").and_then(DslValue::as_array) {
        let points: Vec<[f64; 3]> = points.iter().filter_map(parse_vec3).collect();
        return wires::curve_object(&typology, CadObjectName::literal(id.clone()), &wires::line_run(&points, false), &next_id).expect("curve");
    }
    let origin = parse_vec3(member(row, "origin")).expect("origin");
    let extent = parse_vec3(member(row, "extent")).expect("extent");
    let (sin, cos) = (row.get("yaw").and_then(DslValue::as_f64).unwrap_or(0.0) * 0.5).sin_cos();
    let object = solid_object(kernel, &typology, CadObjectName::literal(id.clone()), origin, extent, [0.0, 0.0, sin, cos], &next_id).expect("box");
    CreatedObject { object, geometry: None, attributes: Vec::new() }
}

fn scene_of(scene: &DslValue, kernel: &mut Brep) -> CommitScene {
    let rows = list(scene, "objects");
    let openings = rows.iter().filter_map(|row| Some((member(row, "id").as_str()?.to_string(), scene::openings_from_text(&semio_framework_pack_json::to_json_string(row.get("openings")?))))).collect();
    CommitScene::default().with_created(&rows.iter().map(|row| object_of(row, kernel)).collect::<Vec<_>>()).with_openings(openings)
}

#[semio_framework_async_macros::async_test]
async fn scene_effect_fixture_snaps_and_finds_hosts() {
    let fixture = fixture(std::fs::read_to_string(fixture_path!("../../../../../../../../../🎬️interaction-spec/🧪️tests/🧫️fixtures/🧲️scene-effects/🔣️.json")));
    let mut kernel = Brep::new();
    for case in list(&fixture, "cases") {
        let name = name_of(case);
        let scene = member(member(&fixture, "scenes"), member(case, "scene").as_str().expect("scene name"));
        let index = SceneIndex::build(&scene_of(scene, &mut kernel)).with_grid(scene.get("grid").and_then(DslValue::as_f64));
        let effect = semio_framework_pack_json::to_json_string(member(case, "effect"));
        let axis = case.get("pointerAxis").map_or_else(String::new, |axis| {
            let constant = |key: &str| format!(r#"{{"kind":"const","value":{}}}"#, semio_framework_pack_json::to_json_string(member(axis, key)));
            format!(r#""pointerAxis":{{"origin":{},"direction":{}}},"#, constant("origin"), constant("direction"))
        });
        let spec = synthetic(&format!(r#"[{{"name":"s",{axis}"on":[{{"event":"go","transitions":[{{"effects":[{effect}]}}]}}]}}]"#), "[]", "[]", "[]");
        let mut session = blank("s", &DslValue::Null);
        attach_scene(&mut session, Arc::new(index));
        assert!(apply_event_compiled(&Compiled::new(&spec), &mut session, "go", None, 0), "{name}");
        let got = session.context.0.get("result").cloned().unwrap_or(DslValue::Null);
        let want = member(member(case, "expect"), "result");
        assert!(close(want, &got), "{name}: want {want:?}, got {got:?}");
    }
}

fn volume_of(created: &CreatedObject) -> f64 {
    let body = body_from_snapshot(created.geometry.as_ref().expect("a cut host persists its topology")).expect("topology decodes");
    let mut kernel = Brep::new();
    kernel.merge_representation(body).iter().map(|solid| kernel.volume(solid).expect("volume")).sum()
}

fn overlap(a: (f64, f64), b: (f64, f64)) -> f64 {
    (a.1.min(b.1) - a.0.max(b.0)).max(0.0)
}

fn assert_part(name: &str, want: &DslValue, got: &CadObject) {
    assert_eq!(member(want, "typology").as_str(), Some(got.typology.as_str()), "{name}");
    assert!(close(member(want, "origin"), &vec3_json(got.origin)), "{name}: origin {:?}", got.origin);
    assert!(close(member(want, "extent"), &vec3_json(got.extent.expect("extent"))), "{name}: extent");
    let [_, _, z, w] = got.orientation.expect("orientation");
    assert!(close(member(want, "yaw"), &DslValue::float(2.0 * z.atan2(w))), "{name}: yaw");
}

/// 📐️ A mitred part whose start shift is not negative and end shift not positive, so its box is the part itself: every
/// vertex of the persisted solid is one of the part's corners and the volume is the mean length times depth and height.
fn assert_mitred_solid(name: &str, want: &DslValue, got: &CreatedObject) {
    let part = display::PartBox::read(want).unwrap_or_else(|| panic!("{name}: a part"));
    let corners = part.corners();
    let topology = got.geometry.as_ref().unwrap_or_else(|| panic!("{name}: a mitred part persists its topology"));
    let orientation = got.object.orientation.expect("orientation");
    assert_eq!(topology.vertices.len(), corners.len(), "{name}");
    for vertex in &topology.vertices {
        let placed = scene::add(got.object.origin, scene::rotate(orientation, [vertex.point.x, vertex.point.y, vertex.point.z]));
        assert!(corners.iter().any(|corner| scene::norm(scene::sub(*corner, placed)) < 1e-6), "{name}: {placed:?} is no corner of {corners:?}");
    }
    let [width, depth, height] = part.extent;
    let volume = (width + (part.mitre[1] - part.mitre[0]) * 0.5) * depth * height;
    assert!((volume_of(got) - volume).abs() < 1e-6, "{name}: volume {} want {volume}", volume_of(got));
}

type PartIds = Box<dyn Fn(&str) -> String>;

/// 🏗️ What `construct.parts` or `construct.hosted` builds from `params` on `scene`, ids counted from `id`.
fn construct_on(scene: &CommitScene, params: Vec<(&str, DslValue)>, id: &str, family: fn(&mut Brep, &Request<'_, PartIds>) -> Result<CommitOutcome, CommitRefusal>) -> Result<Vec<CreatedObject>, CommitRefusal> {
    let params: HashMap<String, DslValue> = params.into_iter().map(|(key, value)| (key.to_string(), value)).collect();
    let context = HashMap::new();
    let id = id.to_string();
    let next_id: PartIds = Box::new(move |_| id.clone());
    let outcome = family(&mut Brep::new(), &Request { scene, context: &context, params: &params, typology: "building.building.wall", name: &CadObjectName::literal("Wall"), next_id: &next_id })?;
    let CommitOutcome::Replace(replacement) = outcome else { panic!("a replacement, got {outcome:?}") };
    Ok(replacement.created)
}

#[semio_framework_async_macros::async_test]
async fn mitred_part_fixture_builds_exact_prisms_and_keeps_openings_off_the_mitres() {
    let fixture = fixture(std::fs::read_to_string(fixture_path!("../../../../../../../../../🎬️interaction-spec/🧪️tests/🧫️fixtures/📐️mitred-parts/🔣️.json")));
    let tolerance = member(&fixture, "tolerance").as_f64().expect("tolerance");
    let near = |want: &DslValue, got: f64| want.as_f64().is_some_and(|want| (want - got).abs() <= tolerance);
    let list_of = |values: &[DslValue]| DslValue::Array(values.to_vec());
    for case in list(&fixture, "cases") {
        let name = name_of(case);
        match member(case, "kind").as_str() {
            Some("loop") => {
                let rows = list(case, "parts");
                let expect = member(case, "expect");
                let built = construct_on(&CommitScene::default(), vec![("parts", list_of(rows))], "w", construct::parts).unwrap_or_else(|refusal| panic!("{name}: {refusal:?}"));
                assert_eq!(built.len(), rows.len(), "{name}");
                let mut total = 0.0;
                for ((row, want), made) in rows.iter().zip(list(expect, "parts")).zip(&built) {
                    let corners = display::PartBox::read(row).unwrap_or_else(|| panic!("{name}: a part")).corners();
                    for (corner, want) in corners.iter().zip(list(want, "corners")) {
                        let want = parse_vec3(want).expect("corner");
                        assert!((0..3).all(|axis| (corner[axis] - want[axis]).abs() <= tolerance), "{name}: corner {corner:?} want {want:?}");
                    }
                    let volume = volume_of(made);
                    assert!(near(member(want, "volume"), volume), "{name}: volume {volume}");
                    total += volume;
                }
                assert!(near(member(expect, "total"), total), "{name}: total {total}");
            }
            Some("refused") => assert!(display::PartBox::read(member(case, "part")).is_none(), "{name}"),
            _ => {
                let row = member(case, "host");
                let id = member(row, "id").as_str().expect("host id");
                let host = construct_on(&CommitScene::default(), vec![("parts", list_of(std::slice::from_ref(row)))], id, construct::parts).unwrap_or_else(|refusal| panic!("{name}: {refusal:?}"));
                let world = CommitScene::default().with_created(&host);
                let params = vec![("hostId", DslValue::String(id.to_string())), ("openings", list_of(std::slice::from_ref(member(case, "opening"))))];
                let built = construct_on(&world, params, id, construct::hosted);
                let expect = member(case, "expect");
                if member(expect, "accepted") == &DslValue::Bool(false) {
                    assert!(built.is_err(), "{name}: {built:?}");
                } else {
                    let built = built.unwrap_or_else(|refusal| panic!("{name}: {refusal:?}"));
                    assert!(near(member(expect, "volume"), volume_of(&built[0])), "{name}: volume {}", volume_of(&built[0]));
                }
            }
        }
    }
}

#[semio_framework_async_macros::async_test]
async fn commit_fixture_builds_the_previewed_parts_and_cuts_openings() {
    let fixture = fixture(std::fs::read_to_string(fixture_path!("../../../../../../../../../🎬️interaction-spec/🧪️tests/🧫️fixtures/🧱️commits/🔣️.json")));
    for case in list(&fixture, "cases") {
        let name = name_of(case);
        let operation = semio_framework_pack_json::to_json_string(member(case, "operation"));
        let produces = member(case, "produces").as_str().expect("produces");
        let spec = spec_of(&format!(
            r#"{{"id":"t","version":"1","produces":{{"typology":"{produces}"}},"machine":{{"initial":"s","states":[{{"name":"s","final":true}}]}},"commit":{{"operation":{operation}}}}}"#
        ));
        let mut kernel = Brep::new();
        let scene = scene_of(member(case, "scene"), &mut kernel);
        let session = blank("s", case.get("context").unwrap_or(&DslValue::Null));
        let counter = std::cell::Cell::new(0usize);
        let next_id = |prefix: &str| {
            counter.set(counter.get() + 1);
            format!("{prefix}-{}", counter.get())
        };
        let outcome = commit_compiled(&mut kernel, &Compiled::new(&spec), &session, &scene, 0, next_id).expect("outcome");
        let expect = member(case, "expect");
        if member(expect, "accepted") == &DslValue::Bool(false) {
            assert!(matches!(outcome, CommitOutcome::Rejected(_)), "{name}: {outcome:?}");
            continue;
        }
        let CommitOutcome::Replace(replacement) = outcome else { panic!("{name}: a replacement, got {outcome:?}") };
        let mut created = replacement.created.iter();
        if let Some(host_id) = expect.get("hostId").and_then(DslValue::as_str) {
            assert_eq!(replacement.consumed, vec![host_id.to_string()], "{name}");
            let host = scene.object(host_id).expect("host");
            let cut = created.next().expect("the cut host");
            assert_eq!((&cut.object.id, &cut.object.typology), (&host.id, &host.typology), "{name}");
            assert_eq!((cut.object.origin, cut.object.extent), (host.origin, host.extent), "{name}");
            let extent = host.extent.expect("extent");
            let removed: f64 = list(expect, "openings")
                .iter()
                .map(|opening| {
                    let origin = parse_vec3(member(opening, "origin")).expect("origin");
                    let size = parse_vec3(member(opening, "extent")).expect("extent");
                    (0..3).map(|axis| overlap((host.origin[axis], host.origin[axis] + extent[axis]), (origin[axis], origin[axis] + size[axis]))).product::<f64>()
                })
                .sum();
            let left = extent.iter().product::<f64>() - removed;
            assert!((volume_of(cut) - left).abs() < 1e-6, "{name}: volume {} want {left}", volume_of(cut));
        } else {
            assert!(replacement.consumed.is_empty(), "{name}");
        }
        let parts: Vec<&CreatedObject> = created.collect();
        let wanted = list(expect, "objects");
        assert_eq!(parts.len(), wanted.len(), "{name}");
        for (part, want) in parts.iter().zip(wanted) {
            assert_part(name, want, &part.object);
            if want.get("mitre").is_some() {
                assert_mitred_solid(name, want, part);
            }
            if let Some(attributes) = expect.get("attributes") {
                assert!(close(attributes, &DslValue::Object(part.attributes.clone())), "{name}: {:?}", part.attributes);
            }
        }
    }
}

#[semio_framework_async_macros::async_test]
async fn named_definition_fixture_evaluates_or_refuses_every_case() {
    let fixture = fixture(std::fs::read_to_string(fixture_path!("../../../../../../../../../🎬️interaction-spec/🧪️tests/🧫️fixtures/🏷️named-definitions/🔣️.json")));
    let json = |value: &DslValue| semio_framework_pack_json::to_json_string(value);
    for case in list(&fixture, "cases") {
        let name = name_of(case);
        let effects = case.get("effects").map_or_else(
            || format!(r#"[{{"mutation":"assign","target":{{"root":"context","segments":[{{"kind":"field","name":"result"}}]}},"value":{}}}]"#, json(member(case, "expr"))),
            json,
        );
        let raw = format!(
            r#"{{"id":"t","version":"1","definitions":{},"machine":{{"initial":"s","states":[{{"name":"s","on":[{{"event":"go","transitions":[{{"effects":{effects}}}]}}]}}]}},"commit":{{"operation":{{"kind":"action","action":"construct.parts"}}}}}}"#,
            json(member(case, "definitions"))
        );
        let decoded: Result<InteractionSpec, _> = semio_framework_pack_json::from_json_str(&raw, semio_framework_pack_json::JsonMemberPolicy::Reject);
        let expect = member(case, "expect");
        if expect.get("decodeError").is_some() {
            assert!(decoded.is_err(), "{name}: must refuse to decode");
            continue;
        }
        let spec = decoded.unwrap_or_else(|error| panic!("{name}: {error}"));
        let mut session = blank("s", case.get("context").unwrap_or(&DslValue::Null));
        assert!(apply_event_compiled(&Compiled::new(&spec), &mut session, "go", case.get("event"), 0), "{name}");
        let read = |field: &str| session.context.0.get(field).cloned().unwrap_or(DslValue::Null);
        match expect.get("context") {
            Some(context) => {
                for (field, want) in context.as_object().expect("context") {
                    assert!(close(want, &read(field)), "{name}: {field} want {want:?}, got {:?}", read(field));
                }
            }
            None => assert!(close(member(expect, "value"), &read("result")), "{name}: {:?}", read("result")),
        }
    }
}

#[semio_framework_async_macros::async_test]
async fn a_definition_used_many_times_is_evaluated_once_per_display_pass() {
    let reference = r#"{"kind":"definition","name":"end"}"#;
    let items: Vec<String> = (0..40).map(|index| format!(r#"{{"kind":"segment","id":"s{index}","from":{reference},"to":{reference}}}"#)).collect();
    let spec = synthetic(r#"[{"name":"s"}]"#, &format!(r#"[{{"state":"s","items":[{}]}}]"#, items.join(",")), "[]", r#"[{"name":"end","value":{"kind":"const","value":[1,2,3]}}]"#);
    let compiled = Compiled::new(&spec);
    let session = blank("s", &DslValue::Null);
    for _ in 0..2 {
        let before = semio_s_artifact_cad_cad_interaction_spec::definition_evaluations();
        assert_eq!(display::display_values(&compiled, &session, Terminology::Native, Locale::En).len(), 40);
        assert_eq!(semio_s_artifact_cad_cad_interaction_spec::definition_evaluations() - before, 1);
    }
}

#[semio_framework_async_macros::async_test]
async fn a_click_without_a_move_and_a_declared_set_handler_both_work() {
    let point = r#"{"kind":"path","root":"event","segments":[{"kind":"field","name":"point"}]}"#;
    let target = |field: &str| format!(r#"{{"root":"context","segments":[{{"kind":"field","name":"{field}"}}]}}"#);
    let states = format!(
        r#"[{{"name":"s","on":[{{"event":"pointer.move","transitions":[{{"effects":[{{"mutation":"assign","target":{},"value":{point}}}]}}]}},{{"event":"pointer.down","transitions":[{{"guard":"hovering","target":"placed"}}]}}]}},{{"name":"placed","on":[{{"event":"set.length","transitions":[{{"target":"measured","effects":[{{"mutation":"assign","target":{},"value":{{"kind":"path","root":"event","segments":[{{"kind":"field","name":"value"}}]}}}}]}}]}}]}},{{"name":"measured"}}]"#,
        target("hover"),
        target("length")
    );
    let spec = synthetic(&states, "[]", r#"[{"name":"hovering","expr":{"kind":"exists","target":{"root":"context","segments":[{"kind":"field","name":"hover"}]}}}]"#, "[]");
    let compiled = Compiled::new(&spec);
    let mut session = blank("s", &DslValue::Null);
    let at = point_arg(1.0, 2.0, 0.0);
    assert!(!apply_event_compiled(&compiled, &mut session, "pointer.down", Some(&at), 0));
    assert!(apply_event_compiled(&compiled, &mut session, "pointer.move", Some(&at), 0));
    assert!(apply_event_compiled(&compiled, &mut session, "pointer.down", Some(&at), 0));
    let (event, value) = parse_repl_line("SetLength3", Some("placed")).expect("typed length");
    assert!(apply_event_compiled(&compiled, &mut session, &event, value.as_ref(), 0));
    assert_eq!(session.state, "measured");
    assert_eq!(session.context.0.get("length").and_then(DslValue::as_f64), Some(3.0));
    let mut touched = start_session("building.building.placeDoor", CadPaneId::Building).expect("door");
    attach_scene(&mut touched, Arc::new(SceneIndex::build(&walls(1, &mut Brep::new()))));
    assert!(apply_event(&mut touched, "start", None));
    assert!(click(&mut touched, Some(&point_arg(2.0, 0.1, 0.0))));
    assert_eq!(touched.state, "orient");
}

fn walls(count: usize, kernel: &mut Brep) -> CommitScene {
    let next_id = |prefix: &str| prefix.to_string();
    let objects = (0..count)
        .map(|index| {
            let origin = [(index % 40) as f64 * 5.0, (index / 40) as f64 * 3.0, 0.0];
            let mut wall = solid_object(kernel, "building.building.wall", CadObjectName::literal("Wall"), origin, [4.0, 0.2, 2.7], [0.0, 0.0, 0.0, 1.0], &next_id).expect("wall");
            wall.id = format!("wall-{index}");
            wall
        })
        .collect();
    CommitScene::new(objects, None)
}

#[semio_framework_async_macros::async_test]
async fn a_pointer_move_does_not_scan_the_scene() {
    let mut kernel = Brep::new();
    let probes = [50usize, 1000].map(|count| {
        let index = SceneIndex::build(&walls(count, &mut kernel));
        for step in 0..100 {
            let point = [2.0 + f64::from(step) * 0.01, 0.1, 0.0];
            index.snap(point, index::DEFAULT_TOLERANCE);
            index.host_at(point, &["building.building.wall".to_string()], 0.5);
        }
        index.probes()
    });
    assert!(probes[1] <= probes[0] + probes[0] / 4, "probes grew with the scene: {probes:?}");
}

#[semio_framework_async_macros::async_test]
#[ignore = "timing budget, run alone in a release build"]
async fn pointer_move_of_the_largest_tool_stays_within_one_millisecond() {
    let (_, raw) = RAW_INTERACTION_ASSETS.iter().flat_map(|assets| assets.iter()).max_by_key(|(_, raw)| raw.len()).expect("assets");
    let id = parse_interaction_spec(raw).expect("largest tool").id;
    let mut kernel = Brep::new();
    let mut session = start_session(&id, CadPaneId::Building).expect("session");
    attach_scene(&mut session, Arc::new(SceneIndex::build(&walls(1000, &mut kernel))));
    apply_event(&mut session, "start", None);
    let mut samples = Vec::new();
    for round in 0..4 {
        for step in 0..100 {
            let at = point_arg(1.0 + f64::from(round) * 1.7 + f64::from(step) * 0.01, 0.4 + f64::from(round), 0.0);
            let begun = std::time::Instant::now();
            apply_event(&mut session, "pointer.move", Some(&at));
            std::hint::black_box((preview_viewport(&session, Terminology::Native), readout_rows(&session, Terminology::Native, Locale::En)));
            samples.push(begun.elapsed());
        }
        click(&mut session, Some(&point_arg(1.0 + f64::from(round) * 2.0, f64::from(round) * 2.0, 0.0)));
    }
    samples.sort_unstable();
    let p95 = samples[samples.len() * 95 / 100];
    assert!(p95 <= std::time::Duration::from_millis(1), "{id}: p95 {p95:?}");
}

#[semio_framework_async_macros::async_test]
async fn an_opening_that_would_split_its_host_is_refused() {
    let number = |values: &str| format!(r#"{{"kind":"const","value":{values}}}"#);
    let commit = |height: f64| {
        let opening = format!(r#"{{"kind":"object","fields":{{"origin":{},"extent":{}}}}}"#, number("[1.5,-0.05,0]"), number(&format!("[1,0.3,{height}]")));
        let spec = spec_of(&format!(
            r#"{{"id":"t","version":"1","produces":{{"typology":"building.building.wall"}},"machine":{{"initial":"s","states":[{{"name":"s","final":true}}]}},"commit":{{"operation":{{"kind":"action","action":"construct.hosted","params":{{"hostId":{},"openings":{{"kind":"list","items":[{opening}]}},"parts":{{"kind":"list","items":[]}}}}}}}}}}"#,
            number(r#""w1""#)
        ));
        let mut kernel = Brep::new();
        let scene = scene_of(&parse(r#"{"objects":[{"id":"w1","typology":"building.building.wall","origin":[0,0,0],"extent":[4,0.2,2.7],"yaw":0}]}"#), &mut kernel);
        commit_compiled(&mut kernel, &Compiled::new(&spec), &blank("s", &DslValue::Null), &scene, 0, |prefix| format!("{prefix}-1")).expect("outcome")
    };
    assert_eq!(commit(2.7), CommitOutcome::Rejected(RefusalReason::OpeningSplitsHost.of("w1")));
    assert!(matches!(commit(2.0), CommitOutcome::Replace(_)));
}

#[test]
fn every_refusal_reads_back_and_speaks_both_languages() {
    let mut codes = std::collections::HashSet::new();
    for reason in RefusalReason::ALL {
        assert!(codes.insert(reason.code()), "{} is used twice", reason.code());
        let refusal = reason.of("wall-1");
        assert_eq!(CommitRefusal::parse(&refusal.key()), Some(refusal.clone()));
        for locale in [Locale::En, Locale::De] {
            let text = refusal.text(Terminology::Native, locale);
            assert!(!text.is_empty() && !text.contains("{subject}"), "{} in {locale:?}: {text}", reason.code());
        }
    }
}

#[semio_framework_async_macros::async_test]
async fn a_hosted_opening_is_recorded_and_a_second_one_may_touch_but_not_overlap_it() {
    let mut kernel = Brep::new();
    let row = parse(r#"{"id":"w","typology":"building.building.wall","origin":[0,0,0],"extent":[4,0.3,3]}"#);
    let scene = CommitScene::default().with_created(&[object_of(&row, &mut kernel)]);
    let (start, ..) = index::host_span(&scene, "w").expect("host axis");
    let cut = |scene: &CommitScene, along: f64| {
        let opening = parse(&format!(r#"[{{"origin":[{},{},{}],"extent":[1,1,2]}}]"#, start[0] + along, start[1] - 0.5, start[2]));
        construct_on(scene, vec![("hostId", DslValue::String("w".into())), ("openings", opening), ("parts", DslValue::Array(Vec::new()))], "w", construct::hosted)
    };
    let recorded = |created: &[CreatedObject]| {
        let (_, value) = created[0].attributes.iter().find(|(key, _)| key.as_str() == scene::OPENINGS_ATTRIBUTE).expect("record");
        scene::openings_from_text(&semio_framework_pack_json::to_json_string(value))
    };
    let first = recorded(&cut(&scene, 1.0).expect("first opening"));
    assert_eq!(first.len(), 1);
    assert!((first[0].from - 0.25).abs() < 1e-9 && (first[0].to - 0.5).abs() < 1e-9 && first[0].sill.abs() < 1e-9 && (first[0].head - 2.0 / 3.0).abs() < 1e-9, "{first:?}");
    let scene = scene.with_openings(HashMap::from([("w".to_string(), first)]));
    assert!(matches!(cut(&scene, 1.5), Err(refusal) if refusal.reason == RefusalReason::OpeningOverlaps));
    assert_eq!(recorded(&cut(&scene, 2.0).expect("touching opening")).len(), 2);
    let pair = parse(&format!(r#"[{{"origin":[{x},{y},{z}],"extent":[1,1,2]}},{{"origin":[{other},{y},{z}],"extent":[1,1,2]}}]"#, x = start[0] + 2.0, other = start[0] + 2.5, y = start[1] - 0.5, z = start[2]));
    let both = construct_on(&scene, vec![("hostId", DslValue::String("w".into())), ("openings", pair), ("parts", DslValue::Array(Vec::new()))], "w", construct::hosted);
    assert!(matches!(both, Err(refusal) if refusal.reason == RefusalReason::OpeningOverlaps), "two openings of one commit");
}

#[semio_framework_async_macros::async_test]
async fn prompt_and_revision_fixture_offers_prompts_and_ignores_outdated_pointer_events() {
    let fixture = fixture(std::fs::read_to_string(fixture_path!("../../../../../../../../../🎬️interaction-spec/🧪️tests/🧫️fixtures/💬️prompts-and-revision/🔣️.json")));
    for case in list(&fixture, "cases") {
        let name = name_of(case);
        let body = semio_framework_pack_json::to_json_string(member(case, "spec"));
        let spec = spec_of(&format!(r#"{{"id":"t","version":"1","commit":{{"operation":{{"kind":"action","action":"construct.parts"}}}},{}"#, &body[1..]));
        let compiled = Compiled::new(&spec);
        let initial = member(member(member(case, "spec"), "machine"), "initial").as_str().expect("initial state");
        let mut session = blank(initial, case.get("context").unwrap_or(&DslValue::Null));
        if member(case, "kind").as_str() == Some("prompts") {
            let shown = display::display_values(&compiled, &session, Terminology::Native, Locale::En);
            let ids: Vec<DslValue> = shown.iter().map(|item| member(item, "id").clone()).collect();
            assert_eq!(ids.as_slice(), list(member(case, "expect"), "shown"), "{name}");
            continue;
        }
        let revision = |session: &CadEngagementScratch| pointer_axis_of(&compiled, session).map_or(0.0, |(origin, direction)| f64::from(axis_revision(origin, direction)));
        let mut published = vec![revision(&session)];
        for (at, step) in list(case, "steps").iter().enumerate() {
            let named = step.get("seen").and_then(DslValue::as_f64).map(|seen| published[seen as usize]);
            if named.is_none_or(|named| named == revision(&session)) {
                let event = member(step, "event").as_str().expect("event");
                if event == "pointer.down" {
                    apply_event_compiled(&compiled, &mut session, "pointer.move", Some(member(step, "point")), 0);
                }
                apply_event_compiled(&compiled, &mut session, event, Some(member(step, "point")), 0);
            }
            published.push(revision(&session));
            let expect = member(step, "expect");
            assert_eq!(member(expect, "state").as_str(), Some(session.state.as_str()), "{name}: step {at}");
            let height = session.context.0.get("height").cloned().unwrap_or(DslValue::Null);
            assert!(close(member(expect, "height"), &height), "{name}: step {at}, height {height:?}");
        }
    }
}
