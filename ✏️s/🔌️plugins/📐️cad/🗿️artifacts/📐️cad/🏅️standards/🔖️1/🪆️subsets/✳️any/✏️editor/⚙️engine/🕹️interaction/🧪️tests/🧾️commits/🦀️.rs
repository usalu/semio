//! 🧾️ Table-driven law: every model-definition interaction is driven from its first state to its commit through the
//! generic interpreter, exactly as the app loop does (`start`, picks, entries, selections, a commit the moment the
//! session is committable), and the objects and geometry it commits are measured against the language-agnostic fixture
//! `🧫️fixtures/🧾️interaction-commits/🔣️.json`, whose numbers an independent stdlib oracle computes
//! (`🌐️languages/🧮️commit-geometry/🐍️.py`). Persisted topology is read back through a fresh kernel, so the measure is of
//! what the document would hold, not of the commit's working shapes.
//! @see [`super::super::commit_run`]

use super::*;
use semio_framework_3d_brep_engine::{Brep, BrepKernel};
use semio_s_artifact_cad_cad_model::geometry::{mesh_from_owned_brep, CadGeometry};
use semio_s_artifact_stdio_semio_brep::schema::snapshot::body::body_from_snapshot;

fn field<'a>(value: &'a DslValue, key: &str) -> &'a DslValue {
    value.get(key).unwrap_or_else(|| panic!("fixture field {key} missing in {value:?}"))
}

fn numbers(value: &DslValue) -> Vec<f64> {
    value.as_array().unwrap_or_else(|| panic!("fixture numbers expected, got {value:?}")).iter().map(|item| item.as_f64().expect("fixture number")).collect()
}

fn point(value: &DslValue) -> [f64; 3] {
    let n = numbers(value);
    [n[0], n[1], n[2]]
}

fn strings(value: &DslValue) -> Vec<String> {
    value.as_array().unwrap_or_else(|| panic!("fixture strings expected, got {value:?}")).iter().map(|item| item.as_str().expect("fixture string").to_string()).collect()
}

/// 🌍️ The scene a case runs on and what its commits add: objects plus the owned topology of derived ones.
struct World {
    objects: Vec<CadObject>,
    geometry: CadGeometry,
    created: Vec<String>,
    counter: std::cell::Cell<usize>,
}

impl World {
    fn scene(&self) -> CommitScene {
        CommitScene::new(self.objects.clone(), Some(self.geometry.clone()))
    }

    fn next_id(&self, prefix: &str) -> String {
        self.counter.set(self.counter.get() + 1);
        format!("{prefix}-new{}", self.counter.get())
    }
}

/// 🌍️ The fixture scene: primitives as placed objects, wires as one bar per segment (origin at the segment start,
/// +X along the segment, extent `[length, 0.02, 0.02]`), a wire's selectable id being its first bar's.
fn world(scene: &DslValue) -> World {
    let mut objects = Vec::new();
    for item in field(scene, "objects").as_array().expect("objects") {
        objects.push(CadObject {
            id: field(item, "id").as_str().expect("id").to_string(),
            label: CadObjectName::literal(field(item, "id").as_str().expect("id")),
            typology: field(item, "typology").as_str().expect("typology").to_string(),
            visible: true,
            locked: false,
            origin: point(field(item, "origin")),
            orientation: Some([0.0, 0.0, 0.0, 1.0]),
            scale: None,
            mesh_url: None,
            extent: Some(point(field(item, "extent"))),
            solid_handle: None,
            primitives: Vec::new(),
        });
    }
    for (ordinal, wire) in field(scene, "wires").as_array().expect("wires").iter().enumerate() {
        let id = field(wire, "id").as_str().expect("wire id");
        let points: Vec<[f64; 3]> = field(wire, "points").as_array().expect("points").iter().map(point).collect();
        for (index, pair) in points.windows(2).enumerate() {
            let direction = [pair[1][0] - pair[0][0], pair[1][1] - pair[0][1], pair[1][2] - pair[0][2]];
            objects.push(CadObject {
                id: format!("{id}/{}", index + 1),
                label: CadObjectName::Interaction { interaction_id: "curve.polyline".into(), ordinal: 1000 + u32::try_from(ordinal).unwrap(), part: Some(u32::try_from(index + 1).unwrap()) },
                typology: "spatial.shape.curve.polyline".into(),
                visible: true,
                locked: false,
                origin: pair[0],
                orientation: Some(quaternion_from_x_to(direction)),
                scale: None,
                mesh_url: None,
                extent: Some([distance(pair[0], pair[1]), 0.02, 0.02]),
                solid_handle: None,
                primitives: Vec::new(),
            });
        }
    }
    World { objects, geometry: CadGeometry::default(), created: Vec::new(), counter: std::cell::Cell::new(0) }
}

/// 🆔️ A selectable id of the fixture: a wire id is its first bar, `$created.N` the N-th object the case committed so far.
fn resolve(world: &World, id: &str) -> String {
    if let Some(index) = id.strip_prefix("$created.") {
        return world.created[index.parse::<usize>().expect("created index")].clone();
    }
    if world.objects.iter().all(|object| object.id != id) && world.objects.iter().any(|object| object.id == format!("{id}/1")) {
        return format!("{id}/1");
    }
    id.to_string()
}

/// 🔭️ What one commit left in the document, measured the way a reader of the persisted topology measures it.
#[derive(Default, Debug)]
struct Observed {
    outcomes: Vec<&'static str>,
    consumed: Vec<String>,
    created: usize,
    typologies: Vec<String>,
    volume: f64,
    area: f64,
    length: f64,
    wires: usize,
    bars: usize,
    bounds: Option<([f64; 3], [f64; 3])>,
    measured: Option<(&'static str, f64)>,
    objects: Vec<CadObject>,
    rejected: Option<String>,
}

fn grow(bounds: &mut Option<([f64; 3], [f64; 3])>, points: impl IntoIterator<Item = [f64; 3]>) {
    for point in points {
        let (low, high) = bounds.get_or_insert((point, point));
        for axis in 0..3 {
            low[axis] = low[axis].min(point[axis]);
            high[axis] = high[axis].max(point[axis]);
        }
    }
}

fn mesh_area(positions: &[f32], indices: &[u32]) -> f64 {
    let vertex = |index: u32| [f64::from(positions[index as usize * 3]), f64::from(positions[index as usize * 3 + 1]), f64::from(positions[index as usize * 3 + 2])];
    indices.chunks_exact(3).map(|triangle| scene::norm(scene::cross(scene::sub(vertex(triangle[1]), vertex(triangle[0])), scene::sub(vertex(triangle[2]), vertex(triangle[0])))) * 0.5).sum()
}

/// 🧊️ Signed volume of a closed triangle soup (divergence theorem) — a second measure of a tessellated solid.
fn soup_volume(positions: &[f32], indices: &[u32]) -> f64 {
    let vertex = |index: u32| [f64::from(positions[index as usize * 3]), f64::from(positions[index as usize * 3 + 1]), f64::from(positions[index as usize * 3 + 2])];
    indices.chunks_exact(3).map(|triangle| scene::dot(vertex(triangle[0]), scene::cross(vertex(triangle[1]), vertex(triangle[2]))) / 6.0).sum::<f64>().abs()
}

fn observe_created(world: &mut World, created: &CreatedObject, observed: &mut Observed) {
    let object = &created.object;
    observed.created += 1;
    observed.typologies.push(object.typology.clone());
    match &created.geometry {
        Some(geometry) => {
            let body = body_from_snapshot(geometry).expect("persisted topology decodes");
            let mut kernel = Brep::new();
            let solids = kernel.merge_representation(body);
            let mesh = mesh_from_owned_brep(geometry).expect("persisted topology tessellates");
            if solids.is_empty() || soup_volume(&mesh.positions, &mesh.indices) < 1e-9 {
                observed.area += mesh_area(&mesh.positions, &mesh.indices);
            } else {
                let soup = soup_volume(&mesh.positions, &mesh.indices);
                let volume: f64 = solids.iter().map(|solid| kernel.volume(solid).expect("volume")).sum();
                assert!((volume - soup).abs() <= 0.2 * volume.abs().max(1.0), "{}: kernel volume {volume} vs tessellated soup {soup}", object.typology);
                observed.volume += volume;
            }
            grow(&mut observed.bounds, mesh.positions.chunks_exact(3).map(|vertex| [f64::from(vertex[0]), f64::from(vertex[1]), f64::from(vertex[2])]));
            world.geometry.owned_breps.insert(object.id.clone(), semio_framework_value::retirement::arc_custody::ArcLease::new(std::sync::Arc::new(geometry.clone())));
            world.geometry.owned_meshes.insert(object.id.clone(), semio_framework_value::retirement::arc_custody::ArcLease::new(std::sync::Arc::new(mesh)));
        }
        None if object.typology.starts_with("spatial.shape.curve.") => {
            let (start, end) = scene::bar_endpoints(object);
            observed.bars += 1;
            observed.length += distance(start, end);
            grow(&mut observed.bounds, [start, end]);
        }
        None => {
            if let Some(extent) = object.extent {
                grow(&mut observed.bounds, [object.origin, scene::add(object.origin, extent)]);
            }
        }
    }
    observed.objects.push(object.clone());
}

fn apply(world: &mut World, outcome: &CommitOutcome, observed: &mut Observed) {
    match outcome {
        CommitOutcome::Objects(objects) => {
            observed.outcomes.push("objects");
            for object in objects {
                observe_created(world, &CreatedObject { object: object.clone(), geometry: None }, observed);
                world.created.push(object.id.clone());
                world.objects.push(object.clone());
            }
        }
        CommitOutcome::Replace(replacement) => {
            observed.outcomes.push("replace");
            observed.consumed.extend(replacement.consumed.iter().cloned());
            world.objects.retain(|object| !replacement.consumed.contains(&object.id));
            for created in &replacement.created {
                observe_created(world, created, observed);
                let mut object = created.object.clone();
                if created.geometry.is_some() {
                    object.solid_handle = Some(object.id.clone());
                }
                world.created.push(object.id.clone());
                world.objects.push(object);
            }
        }
        CommitOutcome::Measured(measure) => {
            observed.outcomes.push("measured");
            observed.measured = Some((measure.quantity.key(), measure.value));
        }
        CommitOutcome::Delegated => observed.outcomes.push("delegated"),
        CommitOutcome::Move { .. } => observed.outcomes.push("move"),
        CommitOutcome::Copy { .. } => observed.outcomes.push("copy"),
        CommitOutcome::Rotate { .. } => observed.outcomes.push("rotate"),
        CommitOutcome::Scale { .. } => observed.outcomes.push("scale"),
        CommitOutcome::Rejected(reason) => {
            observed.outcomes.push("rejected");
            observed.rejected = Some(reason.clone());
        }
    }
}

/// 🤖️ Drives one interaction script on `world` the way the app loop does, recording its commits in `observed`.
fn drive(world: &mut World, id: &str, steps: &[DslValue], observed: &mut Observed) {
    let entry = interaction_by_id(id).unwrap_or_else(|| panic!("{id} is not a catalog interaction"));
    let pane = semio_s_artifact_cad_cad_model::snapshot::cad_pane_from_model_definition_id(&entry.model_definition_id).unwrap_or(CadPaneId::Shape);
    let mut session = Some(start_session(id, pane).expect("session"));
    for (index, step) in steps.iter().enumerate() {
        let active = session.as_mut().unwrap_or_else(|| panic!("{id}: step {index} comes after the session committed"));
        if let Some(ids) = step.get("select") {
            let ids: Vec<String> = strings(ids).iter().map(|selected| resolve(world, selected)).collect();
            assert!(inject_selection(active, &world.scene(), &ids), "{id}: step {index}: state {} takes no selection", active.state);
        } else {
            let event = field(step, "event").as_str().expect("event");
            let payload = step.get("point").map(|point| vec3_json(self::point(point))).or_else(|| step.get("value").map(|value| DslValue::float(value.as_f64().expect("value")))).or_else(|| step.get("payload").cloned());
            assert!(apply_event(active, event, payload.as_ref()), "{id}: step {index}: {event} is not accepted in state {}", active.state);
        }
        if can_commit(active) {
            let scene = world.scene();
            let mut kernel = Brep::new();
            let label_count = world.objects.len();
            let run = {
                let counter = &*world;
                commit_run(&mut kernel, active, &scene, label_count, |prefix| counter.next_id(prefix))
            };
            for outcome in &run.outcomes {
                apply(world, outcome, observed);
            }
            session = run.resumed;
        }
    }
    assert!(session.is_none(), "{id}: the script ends in state {} without committing", session.as_ref().map_or("", |session| session.state.as_str()));
}

/// 🤖️ Runs one fixture case: its `prelude` interactions first (building the operand the case acts on, their commits not observed), then the case itself.
fn run_case(scene: &DslValue, case: &DslValue) -> Observed {
    let id = field(case, "interaction").as_str().expect("interaction");
    let mut world = world(scene);
    for step in case.get("prelude").and_then(|prelude| prelude.as_array()).into_iter().flatten() {
        drive(&mut world, field(step, "interaction").as_str().expect("prelude interaction"), field(step, "steps").as_array().expect("prelude steps"), &mut Observed::default());
    }
    let mut observed = Observed::default();
    drive(&mut world, id, field(case, "steps").as_array().expect("steps"), &mut observed);
    observed.wires = {
        let mut keys: Vec<(String, u32)> = observed.objects.iter().filter(|object| object.typology.starts_with("spatial.shape.curve.")).filter_map(|object| match &object.label {
            CadObjectName::Interaction { interaction_id, ordinal, .. } => Some((interaction_id.clone(), *ordinal)),
            _ => None,
        }).collect();
        keys.sort();
        keys.dedup();
        keys.len()
    };
    observed
}

fn close(actual: f64, expected: f64, tolerance: f64, what: &str, id: &str) {
    assert!((actual - expected).abs() <= tolerance * expected.abs().max(1.0), "{id}: {what} {actual} differs from the oracle's {expected} (tolerance {tolerance})");
}

fn check(case: &DslValue, observed: &Observed) {
    let id = field(case, "interaction").as_str().expect("interaction");
    let expect = field(case, "expect");
    let tolerance = expect.get("tolerance").and_then(|value| value.as_f64()).unwrap_or(1e-6);
    assert_eq!(observed.outcomes, strings(field(expect, "outcomes")), "{id}: outcomes (rejected: {:?})", observed.rejected);
    let mut consumed = observed.consumed.clone();
    consumed.sort();
    if let Some(expected) = expect.get("consumed") {
        let mut expected = strings(expected);
        expected.sort();
        assert_eq!(consumed, expected, "{id}: consumed objects");
    }
    if let Some(count) = expect.get("created") {
        assert_eq!(observed.created, count.as_f64().expect("created") as usize, "{id}: created objects {:?}", observed.typologies);
    }
    if let Some(typology) = expect.get("typology") {
        assert!(observed.typologies.iter().all(|found| found == typology.as_str().expect("typology")), "{id}: typologies {:?}", observed.typologies);
    }
    for (key, actual) in [("volume", observed.volume), ("area", observed.area), ("length", observed.length)] {
        if let Some(expected) = expect.get(key) {
            close(actual, expected.as_f64().expect(key), tolerance, key, id);
        }
    }
    if let Some(wires) = expect.get("wires") {
        assert_eq!(observed.wires, wires.as_f64().expect("wires") as usize, "{id}: wires");
    }
    if let Some(bars) = expect.get("bars") {
        assert_eq!(observed.bars, bars.as_f64().expect("bars") as usize, "{id}: bars");
    }
    if let Some(bounds) = expect.get("bounds") {
        let (low, high) = observed.bounds.unwrap_or_else(|| panic!("{id}: no bounds observed"));
        let (expected_low, expected_high) = (point(&bounds.as_array().expect("bounds")[0]), point(&bounds.as_array().expect("bounds")[1]));
        for axis in 0..3 {
            close(low[axis], expected_low[axis], tolerance.max(1e-4), "bounds low", id);
            close(high[axis], expected_high[axis], tolerance.max(1e-4), "bounds high", id);
        }
    }
    if let Some(size) = expect.get("size") {
        let (low, high) = observed.bounds.unwrap_or_else(|| panic!("{id}: no bounds observed"));
        for (axis, wanted) in point(size).into_iter().enumerate() {
            close(high[axis] - low[axis], wanted, tolerance.max(1e-4), "bounds size", id);
        }
    }
    if let Some(quantity) = expect.get("quantity") {
        let (found, value) = observed.measured.unwrap_or_else(|| panic!("{id}: nothing measured"));
        assert_eq!(found, quantity.as_str().expect("quantity"), "{id}: quantity");
        close(value, field(expect, "value").as_f64().expect("value"), tolerance, "measured value", id);
    }
    if let Some(objects) = expect.get("objects") {
        for (found, wanted) in observed.objects.iter().zip(objects.as_array().expect("objects")) {
            assert_eq!(found.typology, field(wanted, "typology").as_str().expect("typology"), "{id}: object typology");
            if let Some(yaw) = wanted.get("yaw").and_then(|yaw| yaw.as_f64()) {
                let orientation = found.orientation.expect("orientation");
                for (actual, expected) in orientation.into_iter().zip([0.0, 0.0, (yaw * 0.5).sin(), (yaw * 0.5).cos()]) {
                    close(actual, expected, tolerance, "object orientation", id);
                }
            }
            for (axis, (origin, extent)) in point(field(wanted, "origin")).into_iter().zip(point(field(wanted, "extent"))).enumerate() {
                close(found.origin[axis], origin, tolerance, "object origin", id);
                close(found.extent.expect("extent")[axis], extent, tolerance, "object extent", id);
            }
        }
    }
}

#[semio_framework_async_macros::async_test]
async fn every_interaction_commits_the_result_its_fixture_declares() {
    let fixture: DslValue = semio_framework_pack_json::from_json_str(semio_framework_test_fixtures::fixture_text!("../../🧪️tests/🧫️fixtures/🧾️interaction-commits/🔣️.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("fixture parses");
    let scene = field(&fixture, "scene");
    let cases = field(&fixture, "cases").as_array().expect("cases");
    let mut covered: Vec<String> = cases.iter().map(|case| field(case, "interaction").as_str().expect("interaction").to_string()).collect();
    covered.sort();
    covered.dedup();
    let mut catalog_ids: Vec<String> = catalog().iter().map(|entry| entry.id.clone()).collect();
    catalog_ids.sort();
    assert_eq!(covered, catalog_ids, "the fixture covers every catalog interaction");
    let mut failures = Vec::new();
    for (index, case) in cases.iter().enumerate() {
        let id = field(case, "interaction").as_str().expect("interaction");
        let ran = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| check(case, &run_case(scene, case))));
        if let Err(payload) = ran {
            let message = payload.downcast_ref::<String>().cloned().or_else(|| payload.downcast_ref::<&str>().map(|text| text.to_string())).unwrap_or_default();
            failures.push(format!("case {index} {id}: {message}"));
        }
    }
    assert!(failures.is_empty(), "{} of {} interaction cases failed:\n{}", failures.len(), cases.len(), failures.join("\n"));
}
