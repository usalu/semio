//! 🛠️ Table-driven law of the modelling tools: each is driven from `start` to its commit through the generic interpreter,
//! and what it builds is measured against `🧫️fixtures/🛠️modelling-tools/🔣️.json`, whose numbers a stdlib oracle computes
//! and OpenCASCADE checks (`🐍️oracle.py`, `🔮️opencascade.mjs`).
//! @see [`super::super::commit_run`]

use super::*;
use super::super::wires::{curve_object, line_run, run_length};
use semio_framework_3d_brep_engine::{Brep, BrepKernel, CurvePiece};
use semio_s_artifact_cad_cad_model::geometry::{mesh_from_owned_brep, CadGeometry};
use semio_s_artifact_stdio_semio_brep::schema::snapshot::body::body_from_snapshot;
use std::collections::HashMap;

const FIXTURE: &str = include_str!("../🧫️fixtures/🛠️modelling-tools/🔣️.json");

fn at<'a>(value: &'a DslValue, key: &str) -> &'a DslValue {
    value.get(key).unwrap_or_else(|| panic!("fixture field {key} missing in {value:?}"))
}

fn rows<'a>(value: &'a DslValue, key: &str) -> &'a [DslValue] {
    at(value, key).as_array().expect("fixture list")
}

fn text<'a>(value: &'a DslValue, key: &str) -> &'a str {
    at(value, key).as_str().expect("fixture text")
}

/// 〰️ Adds the curve object `id` with its exact wire.
fn hold(objects: &mut Vec<CadObject>, geometry: &mut CadGeometry, id: &str, run: &[CurvePiece]) {
    let created = curve_object("spatial.shape.curve.polyline", CadObjectName::literal(id), run, &|_| id.to_string()).expect("a curve object");
    let snapshot = created.geometry.expect("curve topology");
    let mesh = mesh_from_owned_brep(&snapshot).expect("tessellates");
    geometry.owned_breps.insert(id.into(), semio_framework_value::retirement::arc_custody::ArcLease::new(std::sync::Arc::new(snapshot)));
    geometry.owned_meshes.insert(id.into(), semio_framework_value::retirement::arc_custody::ArcLease::new(std::sync::Arc::new(mesh)));
    objects.push(CadObject { solid_handle: Some(id.into()), ..created.object });
}

fn scene_of(fixture: &DslValue) -> CommitScene {
    let described = at(fixture, "scene");
    let mut objects = Vec::new();
    let mut geometry = CadGeometry::default();
    for item in rows(described, "objects") {
        objects.push(CadObject {
            id: text(item, "id").into(),
            label: CadObjectName::literal(text(item, "id")),
            typology: text(item, "typology").into(),
            visible: true,
            locked: false,
            origin: parse_vec3(at(item, "origin")).expect("origin"),
            orientation: Some([0.0, 0.0, 0.0, 1.0]),
            scale: None,
            mesh_url: None,
            extent: parse_vec3(at(item, "extent")),
            solid_handle: None,
            primitives: Vec::new(),
            styling: Default::default(),
        });
    }
    for wire in rows(described, "wires") {
        let id = text(wire, "id");
        let points: Vec<[f64; 3]> = rows(wire, "points").iter().filter_map(parse_vec3).collect();
        let closed = points.len() > 3 && distance(points[0], points[points.len() - 1]) <= 1e-6;
        hold(&mut objects, &mut geometry, id, &line_run(&points[..points.len() - usize::from(closed)], closed));
    }
    for spline in rows(described, "splines") {
        let id = text(spline, "id");
        let controls: Vec<[f64; 3]> = rows(spline, "controls").iter().filter_map(parse_vec3).collect();
        let knots = rows(spline, "knots").iter().filter_map(DslValue::as_f64).collect();
        let degree = at(spline, "degree").as_f64().expect("degree") as usize;
        let run = [CurvePiece::Spline { degree, knots, weights: vec![1.0; controls.len()], controls }];
        hold(&mut objects, &mut geometry, id, &run);
    }
    for arc in described.get("arcs").and_then(DslValue::as_array).unwrap_or_default() {
        let point = |key: &str| parse_vec3(at(arc, key)).expect("arc point");
        let sweep = at(arc, "sweep").as_f64().expect("sweep");
        hold(&mut objects, &mut geometry, text(arc, "id"), &[CurvePiece::Arc { center: point("center"), normal: point("normal"), from: point("from"), sweep }]);
    }
    for chain in described.get("chains").and_then(DslValue::as_array).unwrap_or_default() {
        let run: Vec<CurvePiece> = rows(chain, "pieces")
            .iter()
            .map(|piece| {
                let point = |key: &str| parse_vec3(at(piece, key)).expect("chain point");
                match piece.get("sweep").and_then(DslValue::as_f64) {
                    Some(sweep) => CurvePiece::Arc { center: point("center"), normal: point("normal"), from: point("from"), sweep },
                    None => CurvePiece::Line { from: point("from"), to: point("to") },
                }
            })
            .collect();
        hold(&mut objects, &mut geometry, text(chain, "id"), &run);
    }
    CommitScene::new(objects, Some(geometry))
}

/// 🆔️ `<box>.face:<+|-><axis>` names the face of a box on that side.
fn resolve(scene: &CommitScene, id: &str) -> String {
    let Some((owner, side)) = id.split_once(".face:") else { return id.to_string() };
    let axis = "xyz".find(&side[1..]).expect("axis");
    let way = if side.starts_with('+') { 1.0 } else { -1.0 };
    let object = scene.object(owner).expect("owner");
    let extent = object.extent.expect("extent");
    (0..6)
        .map(|index| format!("{owner}.face.{index}"))
        .find(|face| {
            scene.component(face).is_some_and(|component| {
                let middle = component.points.iter().map(|point| point[axis]).sum::<f64>() / component.points.len() as f64;
                (middle - (object.origin[axis] + extent[axis] * (0.5 + 0.5 * way))).abs() < 1e-4
            })
        })
        .unwrap_or_else(|| panic!("{id}: no such face"))
}

#[derive(Default, Debug)]
struct Built {
    outcome: &'static str,
    count: usize,
    volume: f64,
    area: f64,
    length: f64,
}

fn measure(built: &mut Built, created: &[CreatedObject]) {
    built.count += created.len();
    for one in created {
        let Some(snapshot) = &one.geometry else { continue };
        if one.object.typology.starts_with("spatial.shape.curve.") {
            let scene = CommitScene::default().with_created(std::slice::from_ref(one));
            built.length += scene.runs(std::slice::from_ref(&one.object.id)).iter().map(|(_, run)| run_length(run)).sum::<f64>();
            continue;
        }
        let body = body_from_snapshot(snapshot).expect("persisted topology decodes");
        let solid = body.solids.ids().next().is_some();
        let mut kernel = Brep::new();
        let roots = kernel.merge_representation(body);
        if solid {
            built.volume += roots.iter().filter_map(|root| kernel.volume(root).ok()).sum::<f64>();
        } else {
            built.area += roots.iter().map(|root| kernel.area(root).expect("the exact area of a surface")).sum::<f64>();
        }
    }
}

fn drive(world: &CommitScene, case: &DslValue) -> Vec<CommitOutcome> {
    let name = text(case, "name");
    let mut session = start_session(text(case, "interaction"), CadPaneId::Shape).unwrap_or_else(|| panic!("{name}: no such tool"));
    assert!(apply_event(&mut session, "start", None), "{name}: the tool does not start");
    for (index, step) in rows(case, "steps").iter().enumerate() {
        attach_scene(&mut session, std::sync::Arc::new(SceneIndex::build(world)));
        let accepted = if step.get("select").is_some() {
            let ids: Vec<String> = rows(step, "select").iter().map(|id| resolve(world, id.as_str().expect("id"))).collect();
            inject_selection(&mut session, world, &ids)
        } else {
            match text(step, "event") {
                "pointer.down" => click(&mut session, step.get("point")),
                event => apply_event(&mut session, event, step.get("value")),
            }
        };
        assert!(accepted, "{name}: step {index} is not accepted in state {}", session.state);
    }
    assert!(can_commit(&session), "{name}: state {} does not commit", session.state);
    let counter = std::cell::Cell::new(0);
    commit_run(&mut Brep::new(), &session, world, world.objects.len(), |prefix| {
        counter.set(counter.get() + 1);
        format!("{prefix}-new{}", counter.get())
    })
    .outcomes
}

/// 🚀️ The commit of a case that names an action and its parameters instead of steps.
fn act(world: &CommitScene, case: &DslValue) -> Vec<CommitOutcome> {
    let map = |key: &str| at(case, key).as_object().expect("object").iter().map(|(key, value)| (key.clone(), value.clone())).collect::<HashMap<String, DslValue>>();
    let (params, context) = (map("params"), map("context"));
    let label = CadObjectName::literal(text(case, "name"));
    let next_id = |prefix: &str| format!("{prefix}-made");
    let request = Request { scene: world, context: &context, params: &params, typology: "spatial.shape.solid.made", name: &label, next_id: &next_id };
    perform(&mut Brep::new(), text(case, "action"), &request).into_iter().collect()
}

fn created_of(outcomes: Vec<CommitOutcome>) -> Vec<CreatedObject> {
    outcomes
        .into_iter()
        .flat_map(|outcome| match outcome {
            CommitOutcome::Objects(objects) => objects.into_iter().map(|object| CreatedObject { object, geometry: None, attributes: Vec::new() }).collect(),
            CommitOutcome::Curves(created) => created,
            CommitOutcome::Replace(replacement) => replacement.created,
            other => panic!("unexpected outcome {other:?}"),
        })
        .collect()
}

fn run_case(world: &CommitScene, case: &DslValue) -> Built {
    let name = text(case, "name");
    let mut built = Built::default();
    for outcome in &drive(world, case) {
        match outcome {
            CommitOutcome::Replace(replacement) => {
                built.outcome = "replace";
                measure(&mut built, &replacement.created);
            }
            CommitOutcome::Curves(created) => {
                built.outcome = "objects";
                measure(&mut built, created);
            }
            CommitOutcome::Copy { count, .. } => (built.outcome, built.count) = ("copy", *count as usize),
            CommitOutcome::Rejected(_) => built.outcome = "rejected",
            other => panic!("{name}: unexpected outcome {other:?}"),
        }
    }
    built
}

#[semio_framework_async_macros::async_test]
async fn every_modelling_tool_builds_what_its_fixture_declares() {
    let fixture: DslValue = semio_framework_pack_json::from_json_str(FIXTURE, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("fixture");
    let world = scene_of(&fixture);
    let mut failures = Vec::new();
    for case in rows(&fixture, "cases") {
        let (name, expect) = (text(case, "name"), at(case, "expect"));
        let built = run_case(&world, case);
        if built.outcome != text(expect, "outcome") {
            failures.push(format!("{name}: {built:?}"));
            continue;
        }
        if expect.get("count").and_then(DslValue::as_f64).is_some_and(|count| count as usize != built.count) {
            failures.push(format!("{name}: count {built:?}"));
        }
        for (key, actual, slack) in [("volume", built.volume, 1e-3), ("area", built.area, 1e-2), ("length", built.length, 1e-3)] {
            if let Some(wanted) = expect.get(key).and_then(DslValue::as_f64) {
                if (actual - wanted).abs() > slack * wanted.max(1.0) {
                    failures.push(format!("{name}: {key} {actual}, the oracle says {wanted}"));
                }
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// ⚖️ LAW: a result far from the origin stands at the low corner of its own bounds, and what reads it, the scene's bounds
/// (selections), the placed mesh (zoom to selection and rendering), a picked face and a corner snap, finds it there.
#[semio_framework_async_macros::async_test]
async fn a_result_far_from_the_origin_has_its_origin_bounds_picks_and_snaps_there() {
    let fixture: DslValue = semio_framework_pack_json::from_json_str(FIXTURE, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("fixture");
    let far = at(&fixture, "far");
    let world = scene_of(far);
    let near = |found: [f64; 3], wanted: [f64; 3]| distance(found, wanted) < 1e-3;
    for case in rows(far, "cases") {
        let name = text(case, "name");
        let created = created_of(act(&world, case));
        let [low, high] = [0, 1].map(|side| parse_vec3(&rows(case, "bounds")[side]).expect("bounds"));
        let object = &created[0].object;
        assert!(near(object.origin, low), "{name}: origin {:?}", object.origin);
        let scene = CommitScene::default().with_created(&created);
        let (found_low, found_high) = scene.bounds(&object.id).expect("bounds");
        assert!(near(found_low, low) && near(found_high, high), "{name}: scene bounds {found_low:?} {found_high:?}");
        let mesh = mesh_from_owned_brep(created[0].geometry.as_ref().expect("topology")).expect("tessellates");
        let placed: Vec<[f64; 3]> = mesh.positions.chunks_exact(3).chain(mesh.edge_positions.chunks_exact(3)).map(|vertex| scene::add(object.origin, std::array::from_fn(|axis| f64::from(vertex[axis])))).collect();
        for axis in 0..3 {
            let span = placed.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(least, most), point| (least.min(point[axis]), most.max(point[axis])));
            assert!((span.0 - low[axis]).abs() < 1e-3 && (span.1 - high[axis]).abs() < 1e-3, "{name}: framed bounds {span:?} on axis {axis}");
        }
        if !object.typology.starts_with("spatial.shape.curve.") && scene::operand_kind(object) != scene::OperandKind::Curve {
            if let Some(face) = scene.component(&format!("{}.face.0", object.id)) {
                assert!(face.points.iter().all(|point| (0..3).all(|axis| point[axis] >= low[axis] - 1e-3 && point[axis] <= high[axis] + 1e-3)), "{name}: a picked face lies elsewhere");
            }
            let snap = SceneIndex::build(&scene).snap(low, 0.2);
            assert!(snap.get("point").and_then(parse_vec3).is_some_and(|point| near(point, low)), "{name}: snap {snap:?}");
        }
    }
}

/// ⚖️ LAW: what is built in a tilted construction plane's frame stands in that plane: the commit, moved to the world as the
/// editor moves it, spans the bounds of the same shape placed on the plane.
#[semio_framework_async_macros::async_test]
async fn every_kind_is_built_in_the_frame_of_the_construction_plane() {
    let fixture: DslValue = semio_framework_pack_json::from_json_str(FIXTURE, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("fixture");
    let tilted = at(&fixture, "tilted");
    let described = at(tilted, "plane");
    let axis = |key: &str| parse_vec3(at(described, key)).expect("axis");
    let plane = work_plane::WorkPlane { origin: axis("origin"), x_axis: axis("xAxis"), y_axis: axis("yAxis") };
    let world = CommitScene::default();
    for case in rows(tilted, "cases") {
        let name = text(case, "name");
        let outcomes = if case.get("steps").is_some() { drive(&world, case) } else { act(&world, case) };
        let created = created_of(outcomes.into_iter().map(|outcome| plane.outcome_to_world(outcome)).collect());
        let scene = CommitScene::default().with_created(&created);
        let object = &scene.objects[0];
        let mesh = semio_s_artifact_cad_cad_inferences::object_mesh_data(object, scene.geometry.as_ref());
        let turn = object.orientation.unwrap_or([0.0, 0.0, 0.0, 1.0]);
        let placed: Vec<[f64; 3]> = mesh.positions.chunks_exact(3).chain(mesh.edge_positions.chunks_exact(3)).map(|vertex| scene::add(object.origin, scene::rotate(turn, std::array::from_fn(|axis| f64::from(vertex[axis]))))).collect();
        for (side, pick) in [(0, f64::min as fn(f64, f64) -> f64), (1, f64::max as fn(f64, f64) -> f64)] {
            let wanted = parse_vec3(&rows(case, "bounds")[side]).expect("bounds");
            for axis in 0..3 {
                let found = placed.iter().map(|point| point[axis]).reduce(pick).expect("a mesh");
                assert!((found - wanted[axis]).abs() < 2e-2, "{name}: side {side} axis {axis}: {found}, the oracle says {}", wanted[axis]);
            }
        }
    }
}

/// ⚖️ LAW: a parameter of a created object changed in the inspection panel rebuilds it under its own id, or refuses as the
/// tool that built it does.
#[semio_framework_async_macros::async_test]
async fn a_created_object_rebuilds_from_an_edited_parameter() {
    let fixture: DslValue = semio_framework_pack_json::from_json_str(FIXTURE, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("fixture");
    let world = scene_of(&fixture);
    let tilted = at(&fixture, "tilted");
    for edit in rows(&fixture, "parameters") {
        let built = text(edit, "built");
        let case = rows(&fixture, "cases").iter().chain(rows(tilted, "cases")).find(|case| text(case, "name") == built).expect("the built case");
        let made = created_of(if case.get("steps").is_some() { drive(&world, case) } else { act(&CommitScene::default(), case) }).remove(0);
        let mut object = made.object.clone();
        if object.typology == "spatial.shape.solid.made" {
            object.typology = format!("spatial.shape.{}", if built == "box" { "primitive.box".to_string() } else { format!("solid.{built}") });
        }
        let shape = made.attributes.iter().find(|(key, _)| key == SHAPE_ATTRIBUTE).and_then(|(_, value)| value.as_str());
        let (key, value, expect) = (text(edit, "key"), at(edit, "value").as_f64().expect("value"), at(edit, "expect"));
        let next_id = |prefix: &str| format!("{prefix}-edited");
        let answer = reshape_parameter(&object, shape, made.geometry.is_some(), (key, value), &next_id);
        if let Some(refused) = expect.get("refused").and_then(DslValue::as_str) {
            assert_eq!(answer.map(|_| ()).map_err(|refusal| refusal.reason.code()), Err(refused), "{built} {key}");
            continue;
        }
        let replacement = answer.unwrap_or_else(|refusal| panic!("{built} {key}: {}", refusal.key()));
        assert_eq!((replacement.consumed.as_slice(), replacement.created[0].object.id.as_str()), (std::slice::from_ref(&object.id), object.id.as_str()), "{built} {key}");
        if let Some(wanted) = expect.get("volume").and_then(DslValue::as_f64) {
            let mut measured = Built::default();
            measure(&mut measured, &replacement.created);
            assert!((measured.volume - wanted).abs() <= 1e-3 * wanted.max(1.0), "{built} {key}: volume {} against {wanted}", measured.volume);
        }
        if let Some(wanted) = expect.get("extent").and_then(parse_vec3) {
            assert_eq!(replacement.created[0].object.extent, Some(wanted), "{built} {key}");
        }
    }
}

/// ⚖️ LAW: the bounds of a round body are those of its exact surface at every size, whether it is still its primitive or
/// computed, and a primitive cylinder or sphere is bounded about its origin.
#[semio_framework_async_macros::async_test]
async fn a_round_body_is_bounded_exactly_at_every_size() {
    let fixture: DslValue = semio_framework_pack_json::from_json_str(FIXTURE, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("fixture");
    let exact = at(&fixture, "exact");
    let world = scene_of(exact);
    for case in rows(exact, "cases") {
        let name = text(case, "name");
        let (scene, id) = match case.get("of").and_then(DslValue::as_str) {
            Some(id) => (world.clone(), id.to_string()),
            None => {
                let mut request = case.clone();
                if let DslValue::Object(fields) = &mut request {
                    fields.push(("context".to_string(), DslValue::object(Vec::<(String, DslValue)>::new())));
                }
                let created = created_of(act(&world, &request));
                (CommitScene::default().with_created(&created), created[0].object.id.clone())
            }
        };
        let [low, high] = [0, 1].map(|side| parse_vec3(&rows(case, "bounds")[side]).expect("bounds"));
        let size = (0..3).map(|axis| high[axis] - low[axis]).fold(0.0, f64::max);
        let (found_low, found_high) = scene.bounds(&id).expect("bounds");
        assert!(distance(found_low, low) <= 1e-6 * size && distance(found_high, high) <= 1e-6 * size, "{name}: {found_low:?} {found_high:?}");
    }
}
