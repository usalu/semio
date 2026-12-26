//! 🧾️ Table-driven law: every model-definition interaction is driven from its first state to its commit through the
//! generic interpreter, exactly as the app loop does (`start`, picks, entries, selections, a commit the moment the
//! session is committable), and the objects and geometry it commits are measured against the language-agnostic fixture
//! `🧫️fixtures/🧾️interaction-commits/🔣️.json`, whose numbers an independent stdlib oracle computes
//! (`🌐️languages/🧮️commit-geometry/🐍️.py`). Persisted topology is read back through a fresh kernel, so the measure is of
//! what the document would hold, not of the commit's working shapes.
//! @see [`super::super::commit_run`]

use super::*;
use super::super::wires::{curve_object, line_run, run_closed, run_length, sampled, Run};
use semio_framework_3d_brep_engine::{Brep, BrepKernel, CurvePiece};
use semio_s_artifact_cad_cad_model::geometry::{mesh_from_owned_brep, CadGeometry};
use semio_s_artifact_stdio_semio_brep::schema::snapshot::body::body_from_snapshot;
use semio_s_artifact_stdio_semio_brep::schema::snapshot::SemioBrepSnapshot;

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

/// 〰️ Adds the curve object `id` with its exact wire to `world`.
fn add_curve(world: &mut World, id: &str, typology: &str, ordinal: u32, run: &[CurvePiece]) {
    let label = CadObjectName::Interaction { interaction_id: "curve.polyline".into(), ordinal, part: None };
    let created = curve_object(typology, label, run, &|_| id.to_string()).expect("a curve object");
    let geometry = created.geometry.expect("curve topology");
    let mut object = created.object;
    object.solid_handle = Some(id.to_string());
    hold(&mut world.geometry, id, &geometry);
    world.objects.push(object);
}

fn hold(geometry: &mut CadGeometry, id: &str, snapshot: &SemioBrepSnapshot) {
    let mesh = mesh_from_owned_brep(snapshot).expect("persisted topology tessellates");
    geometry.owned_breps.insert(id.to_string(), semio_framework_value::retirement::arc_custody::ArcLease::new(std::sync::Arc::new(snapshot.clone())));
    geometry.owned_meshes.insert(id.to_string(), semio_framework_value::retirement::arc_custody::ArcLease::new(std::sync::Arc::new(mesh)));
}

/// 🌍️ The fixture scene: primitives as placed objects, wires as one exact curve object each.
fn world(scene: &DslValue) -> World {
    let mut world = empty_world();
    for item in field(scene, "objects").as_array().expect("objects") {
        world.objects.push(CadObject {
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
            styling: Default::default(),
        });
    }
    for (ordinal, wire) in field(scene, "wires").as_array().expect("wires").iter().enumerate() {
        let points: Vec<[f64; 3]> = field(wire, "points").as_array().expect("points").iter().map(point).collect();
        let closed = points.len() > 3 && distance(points[0], points[points.len() - 1]) <= 1e-6;
        add_curve(&mut world, field(wire, "id").as_str().expect("wire id"), "spatial.shape.curve.polyline", 1000 + u32::try_from(ordinal).unwrap(), &line_run(&points[..points.len() - usize::from(closed)], closed));
    }
    world
}

/// 🕳️ LAW: an imported open mesh is a surface, so no solid operation takes it: the operand is refused by name before the
/// kernel is asked for a body.
#[test]
fn a_surface_imported_from_an_open_mesh_is_refused_as_a_solid_operand() {
    let mut kernel = Brep::new();
    kernel.import_obj("v 0 0 0\nv 1 0 0\nv 0 1 0\nf 1 2 3\n", semio_framework_3d_brep_engine::AUTOMATIC_WELD).expect("an open mesh is read");
    let mut world = empty_world();
    hold(&mut world.geometry, "sheet", &semio_s_artifact_stdio_semio_brep::schema::snapshot::body::snapshot_from_body(kernel.representation()));
    world.objects.push(CadObject { id: "sheet".into(), label: CadObjectName::literal("sheet"), typology: "spatial.shape.imported".into(), visible: true, locked: false, origin: [0.0; 3], orientation: None, scale: None, mesh_url: None, extent: None, solid_handle: Some("sheet".into()), primitives: Vec::new(), styling: Default::default() });
    let refused = world.scene().solid_operands(&mut Brep::new(), &["sheet".to_string()]).expect_err("a surface is no solid");
    assert_eq!(refused, RefusalReason::NotSolid.of("sheet"));
}

/// 🆔️ A selectable id of the fixture: `<wire>/<n>` picks a segment of the curve object, `$created.N` the N-th object the case committed so far.
fn resolve(world: &World, id: &str) -> String {
    if let Some(index) = id.strip_prefix("$created.") {
        return world.created[index.parse::<usize>().expect("created index")].clone();
    }
    match id.split_once('/') {
        Some((wire, _)) if world.objects.iter().any(|object| object.id == wire) => wire.to_string(),
        _ => id.to_string(),
    }
}

/// 🧵️ The exact pieces a snapshot's one wire holds, read back through a fresh kernel.
fn pieces_of(snapshot: &SemioBrepSnapshot) -> Run {
    let mut kernel = Brep::new();
    let shapes = kernel.merge_representation(body_from_snapshot(snapshot).expect("persisted topology decodes"));
    shapes.iter().flat_map(|shape| kernel.wire_pieces_sync(shape).expect("a wire")).collect()
}

fn degree_of(piece: &CurvePiece) -> usize {
    match piece {
        CurvePiece::Line { .. } => 1,
        CurvePiece::Arc { .. } => 2,
        CurvePiece::Spline { degree, .. } => *degree,
    }
}

/// 🌍️ The pieces of a curve object at `origin`, in world space.
fn world_pieces(origin: [f64; 3], run: Run) -> Run {
    let moved = |point: [f64; 3]| scene::add(origin, point);
    run.into_iter()
        .map(|piece| match piece {
            CurvePiece::Line { from, to } => CurvePiece::Line { from: moved(from), to: moved(to) },
            CurvePiece::Arc { center, normal, from, sweep } => CurvePiece::Arc { center: moved(center), normal, from: moved(from), sweep },
            CurvePiece::Spline { degree, knots, controls, weights } => CurvePiece::Spline { degree, knots, controls: controls.into_iter().map(moved).collect(), weights },
        })
        .collect()
}

/// 🎛️ The control points a curve was drawn with: a periodic spline repeats its first `degree` ones at the end.
fn control_points(run: &[CurvePiece]) -> Vec<[f64; 3]> {
    match run {
        [CurvePiece::Spline { degree, controls, .. }] => {
            let wrapped = run_closed(run) && controls.len() > 2 * degree && controls[..*degree] == controls[controls.len() - degree..];
            controls[..controls.len() - if wrapped { *degree } else { 0 }].to_vec()
        }
        _ => {
            let mut points: Vec<[f64; 3]> = run.iter().map(CurvePiece::start).collect();
            if !run_closed(run) {
                points.extend(run.last().map(CurvePiece::end));
            }
            points
        }
    }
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
    curves: Vec<Run>,
    bounds: Option<([f64; 3], [f64; 3])>,
    measured: Option<(&'static str, f64)>,
    objects: Vec<CadObject>,
    rejected: Option<String>,
    previewed: Vec<display::PartBox>,
    built: Option<([f64; 3], [f64; 3])>,
    built_volume: f64,
    built_count: usize,
    lines: Vec<Vec<[f64; 3]>>,
    transforming: bool,
}

/// 🚚️ Applies a transform outcome to the scene and measures every body it moved or copied, as the document would hold it.
fn transformed(world: &mut World, observed: &mut Observed, targets: &[String], copies: u32, change: impl Fn(&mut CadObject, u32)) {
    for target in targets {
        let Some(at) = world.objects.iter().position(|object| &object.id == target) else { continue };
        let source = world.objects[at].clone();
        for step in 1..=copies.max(1) {
            let mut object = source.clone();
            change(&mut object, step);
            let geometry = source.solid_handle.as_ref().and_then(|handle| world.geometry.owned_breps.get(handle)).and_then(|lease| lease.0.clone());
            measure_body(observed, &object, geometry.as_deref());
            if copies == 0 {
                world.objects[at] = object;
            } else {
                world.created.push(format!("{target}-copy-{step}"));
                world.objects.push(CadObject { id: format!("{target}-copy-{step}"), ..object });
            }
        }
    }
}

/// 🧭️ The orientation turned by `angle` about the world `axis`.
fn turned_about(axis: [f64; 3], angle: f64, orientation: Option<[f64; 4]>) -> [f64; 4] {
    let (sine, w) = (angle * 0.5).sin_cos();
    let [x, y, z] = axis.map(|side| side * sine);
    let [a, b, c, d] = orientation.unwrap_or([0.0, 0.0, 0.0, 1.0]);
    [w * a + x * d + y * c - z * b, w * b - x * c + y * d + z * a, w * c + x * b - y * a + z * d, w * d - x * a - y * b - z * c]
}

fn offset_of(offsets: &[(String, [f64; 3])], id: &str) -> [f64; 3] {
    offsets.iter().find(|(target, _)| target == id).map_or([0.0; 3], |(_, offset)| *offset)
}

/// 📦️ Adds one built part to the union the previewed parts must equal: the body the typology and its topology make.
fn measure_body(observed: &mut Observed, object: &CadObject, geometry: Option<&SemioBrepSnapshot>) {
    observed.built_count += 1;
    let (turn, stretch) = (object.orientation.unwrap_or([0.0, 0.0, 0.0, 1.0]), object.scale.unwrap_or([1.0; 3]));
    let place = |point: [f64; 3]| scene::add(object.origin, scene::rotate(turn, std::array::from_fn(|axis| point[axis] * stretch[axis])));
    if let Some(geometry) = geometry {
        let mesh = mesh_from_owned_brep(geometry).expect("persisted topology tessellates");
        grow(&mut observed.built, mesh.positions.chunks_exact(3).map(|vertex| place(std::array::from_fn(|axis| f64::from(vertex[axis])))));
        let mut kernel = Brep::new();
        let roots = kernel.merge_representation(body_from_snapshot(geometry).expect("persisted topology decodes"));
        observed.built_volume += roots.iter().filter_map(|root| kernel.volume(root).ok()).sum::<f64>();
        return;
    }
    let Some([width, depth, height]) = object.extent else { return };
    let (low, high, volume) = match semio_s_artifact_cad_cad_inferences::typology_mesh_kind(&object.typology) {
        "cylinder" => {
            let radius = width.max(depth) * 0.5;
            ([-radius, -radius, 0.0], [radius, radius, height], std::f64::consts::PI * radius * radius * height)
        }
        _ => ([0.0; 3], [width, depth, height], width * depth * height),
    };
    grow(&mut observed.built, (0..8).map(|at: usize| place(std::array::from_fn(|axis| if at >> axis & 1 == 1 { high[axis] } else { low[axis] }))));
    observed.built_volume += volume * stretch.iter().product::<f64>().abs();
}

/// ⚖️ The law of every preview of a result: the previewed parts equal the bodies the commit builds, moves or copies in
/// number, bounds and volume; a previewed line ends where the committed curve ends, and is as long as it when it is straight.
fn preview_matches_body(id: &str, observed: &Observed) {
    if let (Some(line), Some(curve)) = (observed.lines.last(), observed.curves.first()) {
        let (start, end) = (curve[0].start(), curve[curve.len() - 1].end());
        assert!(distance(line[0], start) <= 1e-4, "{id}: the previewed line starts at {:?}, the curve at {start:?}", line[0]);
        if !run_closed(curve) {
            assert!(distance(line[line.len() - 1], end) <= 1e-4, "{id}: the previewed line ends at {:?}, the curve at {end:?}", line[line.len() - 1]);
            if curve.iter().all(|piece| degree_of(piece) == 1) {
                close(run_length(curve), line.windows(2).map(|pair| distance(pair[0], pair[1])).sum(), 1e-4, "curve length against previewed", id);
            }
        }
    }
    if observed.previewed.is_empty() {
        return;
    }
    let mut shown = None;
    grow(&mut shown, observed.previewed.iter().flat_map(|part| part.extremes()));
    let volume: f64 = observed.previewed.iter().map(|part| part.volume()).sum();
    let reach = if observed.previewed.iter().any(|part| part.round) { 2e-3 } else { 1e-4 };
    let ((low, high), (built_low, built_high)) = (shown.expect("previewed parts"), observed.built.unwrap_or_else(|| panic!("{id}: parts previewed, nothing built")));
    for axis in 0..3 {
        close(built_low[axis], low[axis], reach, "built low against previewed", id);
        close(built_high[axis], high[axis], reach, "built high against previewed", id);
    }
    close(observed.built_volume, volume, 1e-4, "built volume against previewed", id);
    assert_eq!(observed.built_count, observed.previewed.len(), "{id}: built bodies against previewed parts");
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
    if !object.typology.starts_with("spatial.shape.curve.") && (observed.transforming || !observed.consumed.contains(&object.id)) {
        measure_body(observed, object, created.geometry.as_ref());
    }
    match &created.geometry {
        Some(geometry) if object.typology.starts_with("spatial.shape.curve.") => {
            let run = world_pieces(object.origin, pieces_of(geometry));
            observed.length += run_length(&run);
            grow(&mut observed.bounds, sampled(&run));
            observed.curves.push(run);
            hold(&mut world.geometry, &object.id, geometry);
        }
        Some(geometry) => {
            let body = body_from_snapshot(geometry).expect("persisted topology decodes");
            let closed = body.solids.ids().next().is_some();
            let mut kernel = Brep::new();
            let roots = kernel.merge_representation(body);
            let mesh = mesh_from_owned_brep(geometry).expect("persisted topology tessellates");
            if !closed || soup_volume(&mesh.positions, &mesh.indices) < 1e-9 {
                observed.area += mesh_area(&mesh.positions, &mesh.indices);
            } else {
                let soup = soup_volume(&mesh.positions, &mesh.indices);
                let volume: f64 = roots.iter().filter_map(|root| kernel.volume(root).ok()).sum();
                assert!((volume - soup).abs() <= 0.2 * volume.abs().max(1.0), "{}: kernel volume {volume} vs tessellated soup {soup}", object.typology);
                observed.volume += volume;
            }
            let (turn, stretch) = (object.orientation.unwrap_or([0.0, 0.0, 0.0, 1.0]), object.scale.unwrap_or([1.0; 3]));
            grow(&mut observed.bounds, mesh.positions.chunks_exact(3).map(|vertex| scene::add(object.origin, scene::rotate(turn, std::array::from_fn(|axis| f64::from(vertex[axis]) * stretch[axis])))));
            hold(&mut world.geometry, &object.id, geometry);
        }
        None => {
            if let Some(extent) = object.extent {
                let turn = object.orientation.unwrap_or([0.0, 0.0, 0.0, 1.0]);
                grow(&mut observed.bounds, (0..8).map(|at: usize| scene::add(object.origin, scene::rotate(turn, std::array::from_fn(|axis| if at >> axis & 1 == 1 { extent[axis] } else { 0.0 })))));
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
                observe_created(world, &CreatedObject { object: object.clone(), geometry: None, attributes: Vec::new() }, observed);
                world.created.push(object.id.clone());
                world.objects.push(object.clone());
            }
        }
        CommitOutcome::Curves(curves) => {
            observed.outcomes.push("objects");
            for created in curves {
                observe_created(world, created, observed);
                let mut object = created.object.clone();
                object.solid_handle = Some(object.id.clone());
                world.created.push(object.id.clone());
                world.objects.push(object);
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
        CommitOutcome::Annotate(annotation) => {
            observed.outcomes.push("annotated");
            let value = super::super::annotations::annotation_shape(&world.scene(), annotation).and_then(|shape| shape.value());
            observed.measured = value.map(|value| ("annotation", value));
        }
        CommitOutcome::Plane(plane) => {
            observed.outcomes.push("plane");
            let normal = scene::cross(plane.x_axis, plane.y_axis);
            observed.measured = Some(("planeNormalZ", normal[2]));
        }
        CommitOutcome::Delegated => observed.outcomes.push("delegated"),
        CommitOutcome::Move { targets, delta } => {
            observed.outcomes.push("move");
            transformed(world, observed, targets, 0, |object, _| object.origin = scene::add(object.origin, *delta));
        }
        CommitOutcome::Copy { targets, delta, count } => {
            observed.outcomes.push("copy");
            transformed(world, observed, targets, *count, |object, step| object.origin = scene::add(object.origin, delta.map(|side| side * f64::from(step))));
        }
        CommitOutcome::Rotate { targets, axis, angle, offsets } => {
            observed.outcomes.push("rotate");
            transformed(world, observed, targets, 0, |object, _| {
                object.orientation = Some(turned_about(*axis, *angle, object.orientation));
                object.origin = scene::add(object.origin, offset_of(offsets, &object.id));
            });
        }
        CommitOutcome::Scale { targets, factors, offsets } => {
            observed.outcomes.push("scale");
            transformed(world, observed, targets, 0, |object, _| {
                let scale = object.scale.unwrap_or([1.0; 3]);
                object.scale = Some(std::array::from_fn(|axis| scale[axis] * factors[axis]));
                object.origin = scene::add(object.origin, offset_of(offsets, &object.id));
            });
        }
        CommitOutcome::Rejected(reason) => {
            observed.outcomes.push("rejected");
            observed.rejected = Some(reason.key());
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
        let previous = active.state.clone();
        attach_scene(active, std::sync::Arc::new(SceneIndex::build(&world.scene())));
        if let Some(ids) = step.get("select") {
            let ids: Vec<String> = strings(ids).iter().map(|selected| resolve(world, selected)).collect();
            assert!(inject_selection(active, &world.scene(), &ids), "{id}: step {index}: state {} takes no selection", active.state);
        } else {
            let event = field(step, "event").as_str().expect("event");
            let payload = step.get("point").map(|point| vec3_json(self::point(point))).or_else(|| step.get("value").map(|value| DslValue::float(value.as_f64().expect("value")))).or_else(|| step.get("payload").cloned());
            assert!(apply_event(active, event, payload.as_ref()), "{id}: step {index}: {event} is not accepted in state {}", active.state);
        }
        if can_commit(active) {
            let mut shown = active.clone();
            shown.state = previous;
            let previews = preview_display_items(&shown, Terminology::Native, Locale::En);
            let parts = previews.iter().filter(|item| item.get("kind").and_then(DslValue::as_str) == Some("parts") && item.get("role").and_then(DslValue::as_str) == Some("preview"));
            let lines = previews.iter().filter(|item| item.get("kind").and_then(DslValue::as_str) == Some("polyline") && item.get("role").and_then(DslValue::as_str) == Some("preview"));
            observed.lines.extend(lines.filter_map(|item| item.get("points").and_then(DslValue::as_array)).map(|points| points.iter().filter_map(parse_vec3).collect::<Vec<_>>()).filter(|line| line.len() > 1));
            observed.previewed.extend(parts.filter_map(|item| item.get("parts").and_then(DslValue::as_array)).flatten().filter_map(display::PartBox::read));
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
            session = run.resumed.filter(|_| observed.rejected.is_none());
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
    let mut observed = Observed { transforming: id.starts_with("transform."), ..Observed::default() };
    drive(&mut world, id, field(case, "steps").as_array().expect("steps"), &mut observed);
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
    assert!(expect.get("bars").is_none(), "{id}: curves are exact wires, a fixture cannot count bars");
    if let Some(wires) = expect.get("wires") {
        assert_eq!(observed.curves.len(), wires.as_f64().expect("wires") as usize, "{id}: curves");
    }
    let curve = || observed.curves.first().unwrap_or_else(|| panic!("{id}: no curve committed"));
    let near = |found: &[[f64; 3]], wanted: &DslValue, what: &str| {
        let wanted: Vec<[f64; 3]> = wanted.as_array().expect("points").iter().map(point).collect();
        assert_eq!(found.len(), wanted.len(), "{id}: {what} {found:?}");
        assert!(found.iter().zip(&wanted).all(|(a, b)| distance(*a, *b) <= tolerance.max(1e-6)), "{id}: {what} {found:?}, expected {wanted:?}");
    };
    if let Some(ends) = expect.get("ends") {
        near(&[curve()[0].start(), curve()[curve().len() - 1].end()], ends, "ends");
    }
    if let Some(closed) = expect.get("closed") {
        assert_eq!(run_closed(curve()), closed.as_bool().expect("closed"), "{id}: closed");
    }
    if let Some(degree) = expect.get("degree") {
        assert_eq!(degree_of(&curve()[0]), degree.as_f64().expect("degree") as usize, "{id}: degree");
    }
    if let Some(wanted) = expect.get("controlPoints") {
        near(&control_points(curve()), wanted, "control points");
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
                    close(actual, expected, tolerance, "object orientation", &format!("{id} {found:?}"));
                }
            }
            for (axis, (origin, extent)) in point(field(wanted, "origin")).into_iter().zip(point(field(wanted, "extent"))).enumerate() {
                close(found.origin[axis], origin, tolerance, "object origin", &format!("{id} {found:?}"));
                close(found.extent.expect("extent")[axis], extent, tolerance, "object extent", &format!("{id} {found:?}"));
            }
        }
    }
}

#[semio_framework_async_macros::async_test]
async fn every_interaction_commits_the_result_its_fixture_declares() {
    let fixture: DslValue = semio_framework_pack_json::from_json_str(semio_framework_test_fixtures::fixture_text!("../../🧪️tests/🧫️fixtures/🧾️interaction-commits/🔣️.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("fixture parses");
    let scene = field(&fixture, "scene");
    let cases = field(&fixture, "cases").as_array().expect("cases");
    let modelling: DslValue = semio_framework_pack_json::from_json_str(semio_framework_test_fixtures::fixture_text!("../../🧪️tests/🧫️fixtures/🛠️modelling-tools/🔣️.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("fixture parses");
    let modelled = field(&modelling, "cases").as_array().expect("cases").iter().filter_map(|case| case.get("interaction")?.as_str());
    let mut covered: Vec<String> = cases.iter().map(|case| field(case, "interaction").as_str().expect("interaction")).chain(modelled).map(str::to_string).collect();
    covered.sort();
    covered.dedup();
    let mut catalog_ids: Vec<String> = catalog().iter().map(|entry| entry.id.clone()).collect();
    catalog_ids.sort();
    assert_eq!(covered, catalog_ids, "the commit and modelling-tools fixtures cover every catalog interaction");
    let mut failures = Vec::new();
    for (index, case) in cases.iter().enumerate() {
        let id = field(case, "interaction").as_str().expect("interaction");
        let ran = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let observed = run_case(scene, case);
            check(case, &observed);
            preview_matches_body(id, &observed);
        }));
        if let Err(payload) = ran {
            let message = payload.downcast_ref::<String>().cloned().or_else(|| payload.downcast_ref::<&str>().map(|text| text.to_string())).unwrap_or_default();
            failures.push(format!("case {index} {id}: {message}"));
        }
    }
    assert!(failures.is_empty(), "{} of {} interaction cases failed:\n{}", failures.len(), cases.len(), failures.join("\n"));
}

//#region 🔖️ClosedForm
use super::super::{construct, curves, surfaces, transforms, Request};

type Ids = Box<dyn Fn(&str) -> String>;

fn number(value: f64) -> DslValue {
    DslValue::float(value)
}

fn vector(value: [f64; 3]) -> DslValue {
    DslValue::Array(value.into_iter().map(DslValue::float).collect())
}

fn record(fields: &[(&str, DslValue)]) -> DslValue {
    DslValue::object(fields.iter().map(|(key, value)| (key.to_string(), value.clone())))
}

fn ids(values: &[&str]) -> DslValue {
    DslValue::Array(values.iter().map(|id| DslValue::String(id.to_string())).collect())
}

fn empty_world() -> World {
    World { objects: Vec::new(), geometry: CadGeometry::default(), created: Vec::new(), counter: std::cell::Cell::new(0) }
}

fn boxed(world: &mut World, id: &str, origin: [f64; 3], extent: [f64; 3]) {
    world.objects.push(CadObject { id: id.into(), label: CadObjectName::literal(id), typology: "spatial.shape.primitive.box".into(), visible: true, locked: false, origin, orientation: Some([0.0, 0.0, 0.0, 1.0]), scale: None, mesh_url: None, extent: Some(extent), solid_handle: None, primitives: Vec::new(), styling: Default::default() });
}

/// 🧾️ The wire record of the one curve `id`.
fn wire_record(id: &str) -> DslValue {
    record(&[("id", DslValue::String(id.into())), ("edges", ids(&[id]))])
}

/// 〰️ A polyline through `points`, closed when the last repeats the first, added to `world` as the curve `id`.
fn polyline(world: &mut World, id: &str, ordinal: u32, points: &[[f64; 3]]) {
    let closed = points.len() > 3 && distance(points[0], points[points.len() - 1]) <= 1e-6;
    add_curve(world, id, "spatial.shape.curve.polyline", ordinal, &line_run(&points[..points.len() - usize::from(closed)], closed));
}

/// 🎯️ Runs one commit family on `world` with exactly these parameters and measures what it left.
fn commit(world: &mut World, typology: &str, params: &[(&str, DslValue)], family: impl FnOnce(&mut Brep, &Request<'_, Ids>) -> Result<CommitOutcome, CommitRefusal>) -> (Result<CommitOutcome, CommitRefusal>, Observed) {
    let scene = world.scene();
    let context = HashMap::new();
    let params: HashMap<String, DslValue> = params.iter().map(|(key, value)| (key.to_string(), value.clone())).collect();
    let name = CadObjectName::Interaction { interaction_id: "closed-form".into(), ordinal: 1, part: None };
    let counter = std::cell::Cell::new(0usize);
    let next_id: Ids = Box::new(move |prefix| {
        counter.set(counter.get() + 1);
        format!("{prefix}-made{}", counter.get())
    });
    let outcome = family(&mut Brep::new(), &Request { scene: &scene, context: &context, params: &params, typology, name: &name, next_id: &next_id });
    let mut observed = Observed::default();
    if let Ok(outcome) = &outcome {
        apply(world, outcome, &mut observed);
    }
    (outcome, observed)
}

fn corners(object: &CadObject) -> Vec<[f64; 3]> {
    let (extent, factors) = (object.extent.expect("extent"), object.scale.unwrap_or([1.0; 3]));
    let orientation = object.orientation.expect("orientation");
    (0..8).map(|at: usize| scene::add(object.origin, scene::rotate(orientation, std::array::from_fn(|axis| if at >> axis & 1 == 1 { extent[axis] * factors[axis] } else { 0.0 })))).collect()
}

fn near_bounds(found: Option<([f64; 3], [f64; 3])>, low: [f64; 3], high: [f64; 3]) {
    let (from, to) = found.expect("bounds");
    for axis in 0..3 {
        assert!((from[axis] - low[axis]).abs() < 1e-5 && (to[axis] - high[axis]).abs() < 1e-5, "bounds {from:?} {to:?}, expected {low:?} {high:?}");
    }
}

fn object_bounds(objects: &[CadObject]) -> Option<([f64; 3], [f64; 3])> {
    let mut bounds = None;
    for object in objects {
        grow(&mut bounds, corners(object));
    }
    bounds
}

/// 🧊️ Volume (outward orientation is positive) and centre of mass of the persisted topology of the one created object.
fn solid_of(world: &World, id: &str) -> (f64, f64, [f64; 3]) {
    let snapshot = world.geometry.owned_breps.get(id).and_then(|lease| lease.0.as_deref()).expect("persisted topology");
    let mut kernel = Brep::new();
    let solids = kernel.merge_representation(body_from_snapshot(snapshot).expect("decodes"));
    assert_eq!(solids.len(), 1, "one solid");
    let mesh = mesh_from_owned_brep(snapshot).expect("tessellates");
    let vertex = |index: u32| -> [f64; 3] { std::array::from_fn(|axis| f64::from(mesh.positions[index as usize * 3 + axis])) };
    let signed: f64 = mesh.indices.chunks_exact(3).map(|triangle| scene::dot(vertex(triangle[0]), scene::cross(vertex(triangle[1]), vertex(triangle[2]))) / 6.0).sum();
    (kernel.volume(&solids[0]).expect("volume"), signed, kernel.center_of_mass(&solids[0]).expect("centre"))
}

fn assert_solid(world: &World, id: &str, volume: f64, centre: [f64; 3]) {
    let (measured, signed, found) = solid_of(world, id);
    assert!((measured - volume).abs() < 1e-4 * volume, "volume {measured}, expected {volume}");
    assert!((signed - volume).abs() < 1e-3 * volume, "faces must point outward: signed volume {signed}, expected {volume}");
    assert!((0..3).all(|axis| (found[axis] - centre[axis]).abs() < 1e-4), "centre {found:?}, expected {centre:?}");
}

fn slope(rise: f64) -> DslValue {
    DslValue::Array(vec![record(&[("origin", vector([1.0, 2.0, 3.0])), ("extent", vector([2.0, 4.0, 0.5])), ("yaw", number(0.0)), ("rise", number(rise))])])
}

#[semio_framework_async_macros::async_test]
async fn a_sloped_part_persists_as_an_exact_prism_up_and_down() {
    for rise in [1.0, -1.0] {
        let mut world = empty_world();
        let (_, observed) = commit(&mut world, "spatial.shape.primitive.box", &[("parts", slope(rise))], |kernel, request| construct::parts(kernel, request));
        let object = observed.objects[0].clone();
        assert_eq!(object.origin, [1.0, 2.0, 3.0 + rise.min(0.0)]);
        assert_eq!(object.extent, Some([2.0, 4.0, 1.5]));
        assert_solid(&world, &object.id, 4.0, [1.0, 2.0, 0.75]);
    }
}

/// 🧱️ A wall part 0.3 thick and 3 high whose `v = 0` face starts at `origin` and runs `width` along `yaw`.
fn wall_part(origin: [f64; 3], width: f64, yaw: f64, mitre: [f64; 2]) -> DslValue {
    record(&[("origin", vector(origin)), ("extent", vector([width, 0.3, 3.0])), ("yaw", number(yaw)), ("mitre", DslValue::Array(mitre.map(number).to_vec()))])
}

fn walls(parts: Vec<DslValue>) -> (World, Observed) {
    let mut world = empty_world();
    let (outcome, observed) = commit(&mut world, "building.wall", &[("parts", DslValue::Array(parts))], |kernel, request| construct::parts(kernel, request));
    assert!(outcome.is_ok(), "{outcome:?}");
    (world, observed)
}

#[semio_framework_async_macros::async_test]
async fn a_closed_run_of_mitred_walls_has_the_exact_volume_for_every_justification() {
    use std::f64::consts::{FRAC_PI_2, PI};
    for (offset, total) in [(0.0, 11.52), (-0.15, 12.6), (-0.3, 13.68)] {
        let (long, short) = (4.0 - 2.0 * offset, 3.0 - 2.0 * offset);
        let mitre = [0.3, -0.3];
        let (world, observed) = walls(vec![
            wall_part([offset, offset, 0.0], long, 0.0, mitre),
            wall_part([4.0 - offset, offset, 0.0], short, FRAC_PI_2, mitre),
            wall_part([4.0 - offset, 3.0 - offset, 0.0], long, PI, mitre),
            wall_part([offset, 3.0 - offset, 0.0], short, -FRAC_PI_2, mitre),
        ]);
        let mut sum = 0.0;
        for (object, width) in observed.objects.iter().zip([long, short, long, short]) {
            let (volume, signed, _) = solid_of(&world, &object.id);
            let expected = (width - 0.3) * 0.9;
            assert!((volume - expected).abs() < 1e-4 && (signed - expected).abs() < 1e-3, "offset {offset}: volume {volume}, signed {signed}, expected {expected}");
            sum += signed;
        }
        assert!((sum - total).abs() < 1e-3, "offset {offset}: total {sum}, expected {total}");
        near_bounds(object_bounds(&observed.objects), [offset, offset, 0.0], [4.0 - offset, 3.0 - offset, 3.0]);
    }
}

#[semio_framework_async_macros::async_test]
async fn walls_meeting_at_acute_and_obtuse_corners_keep_their_centreline_volume() {
    for turn in [45.0_f64.to_radians(), 120.0_f64.to_radians()] {
        let reach = (turn / 2.0).tan();
        let (sine, cosine) = turn.sin_cos();
        let width = 4.0 + 0.15 * reach;
        let second = [4.0 + 0.15 * sine - 0.15 * reach * cosine, -0.15 * cosine - 0.15 * reach * sine, 0.0];
        let (world, observed) = walls(vec![wall_part([0.0, -0.15, 0.0], width, 0.0, [0.0, -0.3 * reach]), wall_part(second, width, turn, [0.3 * reach, 0.0])]);
        for object in &observed.objects {
            let (volume, signed, _) = solid_of(&world, &object.id);
            assert!((volume - 3.6).abs() < 1e-4 && (signed - 3.6).abs() < 1e-3, "turn {turn}: volume {volume}, signed {signed}");
        }
    }
}

#[semio_framework_async_macros::async_test]
async fn openings_cut_a_mitred_wall_and_are_refused_where_they_reach_its_mitre() {
    for (from, to, refused) in [(1.0, 2.0, false), (0.3, 1.0, false), (0.1, 1.1, true), (3.5, 3.9, true)] {
        let (mut world, built) = walls(vec![wall_part([0.0; 3], 4.0, 0.0, [0.3, -0.3])]);
        let host = built.objects[0].id.clone();
        let opening = record(&[("origin", vector([from, -0.05, 0.0])), ("extent", vector([to - from, 0.4, 2.0])), ("yaw", number(0.0))]);
        let params = [("hostId", DslValue::String(host.clone())), ("openings", DslValue::Array(vec![opening]))];
        let (outcome, _) = commit(&mut world, "building.wall", &params, |kernel, request| construct::hosted(kernel, request));
        if refused {
            assert_eq!(outcome.map_err(|refusal| refusal.key()), Err(format!("opening-reaches-mitre:{host}")), "{from}..{to}");
            continue;
        }
        assert!(outcome.is_ok(), "{from}..{to}: {outcome:?}");
        let expected = 3.7 * 0.9 - (to - from) * 0.6;
        let (volume, signed, _) = solid_of(&world, &host);
        assert!((volume - expected).abs() < 1e-4 && (signed - expected).abs() < 1e-3, "{from}..{to}: volume {volume}, signed {signed}, expected {expected}");
    }
}

#[semio_framework_async_macros::async_test]
async fn copy_repeats_the_spacing_count_times_and_refuses_counts_outside_1_to_256() {
    let mut world = empty_world();
    boxed(&mut world, "a", [0.0; 3], [1.0; 3]);
    let params = [("targets", ids(&["a"])), ("count", number(3.0)), ("spacing", vector([5.0, 0.0, 0.0]))];
    let (outcome, _) = commit(&mut world, "t", &params, |_, request| transforms::copy(request));
    assert_eq!(outcome, Ok(CommitOutcome::Copy { targets: vec!["a".into()], delta: [5.0, 0.0, 0.0], count: 3 }));
    for count in [0.0, 1.5, 257.0] {
        let params = [("targets", ids(&["a"])), ("count", number(count)), ("spacing", vector([1.0, 0.0, 0.0]))];
        let (outcome, _) = commit(&mut world, "t", &params, |_, request| transforms::copy(request));
        assert_eq!(outcome.map_err(|refusal| refusal.key()), Err("copy-count".to_string()), "count {count}");
    }
}

#[semio_framework_async_macros::async_test]
async fn a_mirrored_box_stays_parametric_and_lands_across_the_line() {
    let mut world = empty_world();
    boxed(&mut world, "a", [1.0, 1.0, 0.0], [2.0, 1.0, 3.0]);
    let params = [("targets", ids(&["a"])), ("start", vector([0.0; 3])), ("end", vector([0.0, 1.0, 0.0]))];
    let (_, observed) = commit(&mut world, "t", &params, |_, request| transforms::mirror(request));
    assert_eq!(observed.consumed, vec!["a".to_string()]);
    assert_eq!(observed.objects[0].id, "a");
    assert!(world.geometry.owned_breps.is_empty());
    near_bounds(object_bounds(&observed.objects), [-3.0, 1.0, 0.0], [-1.0, 2.0, 3.0]);
}

#[semio_framework_async_macros::async_test]
async fn a_mirrored_sloped_part_keeps_volume_and_outward_faces() {
    let mut world = empty_world();
    let (_, built) = commit(&mut world, "spatial.shape.primitive.box", &[("parts", slope(1.0))], |kernel, request| construct::parts(kernel, request));
    let id = built.objects[0].id.clone();
    let params = [("targets", ids(&[&id])), ("start", vector([0.0; 3])), ("end", vector([1.0, 0.0, 0.0])), ("keepOriginal", DslValue::Bool(true))];
    let (_, observed) = commit(&mut world, "t", &params, |_, request| transforms::mirror(request));
    assert!(observed.consumed.is_empty());
    let twin = observed.objects[0].clone();
    let (volume, signed, centre) = solid_of(&world, &twin.id);
    assert!((volume - 4.0).abs() < 1e-4 && (signed - 4.0).abs() < 1e-3, "volume {volume}, signed {signed}");
    let local = scene::add(twin.origin, scene::rotate(twin.orientation.expect("orientation"), centre));
    assert!((0..3).all(|axis| (local[axis] - [2.0, -4.0, 3.75][axis]).abs() < 1e-4), "mirrored centre {local:?}");
}

#[semio_framework_async_macros::async_test]
async fn rotate_with_keep_original_adds_the_turned_copy() {
    let mut world = empty_world();
    boxed(&mut world, "a", [1.0, 0.0, 0.0], [2.0, 1.0, 1.0]);
    let params = [("targets", ids(&["a"])), ("center", vector([0.0; 3])), ("angle", number(std::f64::consts::FRAC_PI_2)), ("keepOriginal", DslValue::Bool(true))];
    let (_, observed) = commit(&mut world, "t", &params, |_, request| transforms::rotate_selection(request));
    assert!(observed.consumed.is_empty());
    assert_eq!(world.objects.len(), 2);
    near_bounds(object_bounds(&observed.objects), [-1.0, 1.0, 0.0], [0.0, 3.0, 1.0]);
}

#[semio_framework_async_macros::async_test]
async fn scaling_along_an_oblique_axis_persists_the_exact_stretched_solid() {
    let mut world = empty_world();
    boxed(&mut world, "a", [0.0; 3], [2.0; 3]);
    let diagonal = std::f64::consts::FRAC_1_SQRT_2;
    let params = [("targets", ids(&["a"])), ("origin", vector([0.0; 3])), ("axis", vector([diagonal, diagonal, 0.0])), ("factor", number(2.0))];
    let (_, observed) = commit(&mut world, "t", &params, |_, request| transforms::scale_selection(request, true));
    near_bounds(observed.bounds, [0.0; 3], [4.0, 4.0, 2.0]);
    assert_solid(&world, "a", 16.0, [2.0, 2.0, 1.0]);
}

#[semio_framework_async_macros::async_test]
async fn scaling_about_a_point_along_an_own_axis_stays_parametric() {
    let mut world = empty_world();
    boxed(&mut world, "a", [1.0, 0.0, 0.0], [1.0; 3]);
    let params = [("targets", ids(&["a"])), ("origin", vector([0.0; 3])), ("axis", vector([1.0, 0.0, 0.0])), ("factor", number(2.0))];
    let (outcome, _) = commit(&mut world, "t", &params, |_, request| transforms::scale_selection(request, true));
    assert_eq!(outcome, Ok(CommitOutcome::Scale { targets: vec!["a".into()], factors: [2.0, 1.0, 1.0], offsets: vec![("a".into(), [1.0, 0.0, 0.0])] }));
    for (factor, axis, refusal) in [(0.0, [1.0, 0.0, 0.0], "positive-factor"), (2.0, [2.0, 0.0, 0.0], "invalid-axis")] {
        let params = [("targets", ids(&["a"])), ("origin", vector([0.0; 3])), ("axis", vector(axis)), ("factor", number(factor))];
        let (outcome, _) = commit(&mut world, "t", &params, |_, request| transforms::scale_selection(request, true));
        assert_eq!(outcome.map_err(|found| found.key()), Err(refusal.to_string()));
    }
}

#[semio_framework_async_macros::async_test]
async fn a_control_point_spline_keeps_its_degree_and_control_points_through_encode_and_decode() {
    let wanted = [[0.0; 3], [2.0, 0.0, 0.0], [2.0, 2.0, 0.0]];
    let points = DslValue::Array(wanted.into_iter().map(vector).collect());
    let mut world = empty_world();
    let (_, observed) = commit(&mut world, "t", &[("points", points.clone()), ("degree", number(2.0))], |kernel, request| curves::spline(kernel, request, false));
    assert_eq!(observed.objects.len(), 1);
    let run = world_pieces(observed.objects[0].origin, pieces_of(&reencoded(&world, &observed.objects[0].id)));
    let [CurvePiece::Spline { degree, controls, weights, .. }] = run.as_slice() else { panic!("one B-spline edge, got {run:?}") };
    assert_eq!((*degree, weights.len()), (2, 3));
    assert!(controls.iter().zip(wanted).all(|(found, wanted)| distance(*found, wanted) < 1e-12), "{controls:?}");
    assert!(distance(run[0].point(0.5), [1.5, 0.5, 0.0]) < 1e-12);
    for (degree, refusal) in [(6.0, "degree-range"), (3.0, "curve-needs-points:4")] {
        let (outcome, _) = commit(&mut world, "t", &[("points", points.clone()), ("degree", number(degree))], |kernel, request| curves::spline(kernel, request, false));
        assert_eq!(outcome.map_err(|found| found.key()), Err(refusal.to_string()));
    }
}

#[semio_framework_async_macros::async_test]
async fn an_interpolated_closed_curve_is_one_edge_through_every_point() {
    let through = [[0.0; 3], [4.0, 0.0, 0.0], [4.0, 3.0, 0.0], [0.0, 3.0, 0.0]];
    let points = DslValue::Array(through.into_iter().map(vector).collect());
    let mut world = empty_world();
    let (_, observed) = commit(&mut world, "t", &[("points", points), ("closed", DslValue::Bool(true))], |kernel, request| curves::spline(kernel, request, true));
    let run = world_pieces(observed.objects[0].origin, pieces_of(&reencoded(&world, &observed.objects[0].id)));
    assert_eq!(run.len(), 1);
    assert!(run_closed(&run));
    let fine: Vec<[f64; 3]> = (0..=4096).map(|step| run[0].point(f64::from(step) / 4096.0)).collect();
    for point in through {
        assert!(fine.iter().any(|found| distance(*found, point) < 1e-2), "{point:?} is not on the curve");
    }
}

#[semio_framework_async_macros::async_test]
async fn a_closed_ruled_loft_through_four_mitred_sections_is_a_frame() {
    let mut world = empty_world();
    let sections = [(1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)]
        .into_iter()
        .enumerate()
        .map(|(index, (x, y)): (usize, (f64, f64))| {
            let corner = |reach: f64, z: f64| [x * reach, y * reach, z];
            let id = format!("s{index}");
            polyline(&mut world, &id, 10 + u32::try_from(index).unwrap(), &[corner(1.5, 0.0), corner(2.5, 0.0), corner(2.5, 1.0), corner(1.5, 1.0), corner(1.5, 0.0)]);
            wire_record(&id)
        })
        .collect();
    let params = [("sections", DslValue::Array(sections)), ("closed", DslValue::Bool(true)), ("ruled", DslValue::Bool(true))];
    let (_, observed) = commit(&mut world, "spatial.shape.surface.loft", &params, |kernel, request| surfaces::loft(kernel, request));
    near_bounds(observed.bounds, [-2.5, -2.5, 0.0], [2.5, 2.5, 1.0]);
    assert!((observed.volume - 16.0).abs() < 0.05, "volume {}", observed.volume);
    let mut kernel = Brep::new();
    let solids = kernel.merge_representation(body_from_snapshot(&reencoded(&world, &observed.objects[0].id)).expect("decodes"));
    assert_eq!(solids.len(), 1);
    let volume = kernel.volume(&solids[0]).expect("volume");
    assert!((volume - 16.0).abs() < 0.05, "volume after decode {volume}");
}

#[semio_framework_async_macros::async_test]
async fn both_sides_extrudes_and_offsets_reach_the_distance_each_way() {
    let mut world = empty_world();
    polyline(&mut world, "rect", 20, &[[0.0; 3], [3.0, 0.0, 0.0], [3.0, 2.0, 0.0], [0.0, 2.0, 0.0], [0.0; 3]]);
    let params = [("wireId", DslValue::String("rect".into())), ("direction", vector([0.0, 0.0, 1.0])), ("distance", number(4.0)), ("bothSides", DslValue::Bool(true))];
    let (_, observed) = commit(&mut world, "spatial.shape.feature.extrude-wire", &params, |kernel, request| surfaces::extrude_wire_to_solid(kernel, request));
    near_bounds(observed.bounds, [0.0, 0.0, -4.0], [3.0, 2.0, 4.0]);
    assert!((observed.volume - 48.0).abs() < 1e-4, "volume {}", observed.volume);
    let mut world = empty_world();
    boxed(&mut world, "plane", [0.0, 0.0, 1.0], [4.0, 4.0, 0.02]);
    world.objects[0].typology = "spatial.shape.surface.plane".into();
    let params = [("faceIds", ids(&["plane"])), ("distance", number(2.0)), ("bothSides", DslValue::Bool(true))];
    let (_, observed) = commit(&mut world, "spatial.shape.feature.offset-surface", &params, |_, request| surfaces::offset_surfaces(request));
    near_bounds(observed.bounds, [0.0, 0.0, -1.0], [4.0, 4.0, 3.0]);
    assert!((observed.area - 32.0).abs() < 1e-4, "area {}", observed.area);
}
#[semio_framework_async_macros::async_test]
async fn a_negative_distance_extrudes_a_curve_the_other_way() {
    let mut world = empty_world();
    polyline(&mut world, "line", 70, &[[0.0; 3], [3.0, 0.0, 0.0]]);
    let scene = world.scene();
    let context = HashMap::from([("curves".to_string(), ids(&["line"])), ("direction".to_string(), vector([0.0, 0.0, 1.0])), ("distance".to_string(), number(-2.0))]);
    let params = HashMap::new();
    let name = CadObjectName::Interaction { interaction_id: "closed-form".into(), ordinal: 1, part: None };
    let next_id: Ids = Box::new(|prefix| format!("{prefix}-down"));
    let outcome = surfaces::extrude_curves(&Request { scene: &scene, context: &context, params: &params, typology: "spatial.shape.surface.extrude-crv", name: &name, next_id: &next_id }).expect("a surface");
    let mut observed = Observed::default();
    apply(&mut world, &outcome, &mut observed);
    near_bounds(observed.bounds, [0.0, 0.0, -2.0], [3.0, 0.0, 0.0]);
    assert!((observed.area - 6.0).abs() < 1e-4, "area {}", observed.area);
}

#[semio_framework_async_macros::async_test]
async fn a_closed_curve_extrudes_with_outward_normals_in_either_direction() {
    let counter_clockwise = [[0.0, 0.0, 0.0], [2.0, 0.0, 0.0], [2.0, 2.0, 0.0], [0.0, 2.0, 0.0], [0.0, 0.0, 0.0]];
    let clockwise = [[0.0, 0.0, 0.0], [0.0, 2.0, 0.0], [2.0, 2.0, 0.0], [2.0, 0.0, 0.0], [0.0, 0.0, 0.0]];
    for (points, distance) in [(counter_clockwise, 2.0), (counter_clockwise, -2.0), (clockwise, 2.0), (clockwise, -2.0)] {
        let mut world = empty_world();
        polyline(&mut world, "ring", 71, &points);
        let scene = world.scene();
        let context = HashMap::from([("curves".to_string(), ids(&["ring"])), ("direction".to_string(), vector([0.0, 0.0, 1.0])), ("distance".to_string(), number(distance))]);
        let params = HashMap::new();
        let name = CadObjectName::Interaction { interaction_id: "closed-form".into(), ordinal: 1, part: None };
        let next_id: Ids = Box::new(|prefix| format!("{prefix}-side"));
        let outcome = surfaces::extrude_curves(&Request { scene: &scene, context: &context, params: &params, typology: "spatial.shape.surface.extrude-crv", name: &name, next_id: &next_id }).expect("a surface");
        let CommitOutcome::Replace(replacement) = outcome else { panic!("a replacement") };
        let mesh = mesh_from_owned_brep(replacement.created[0].geometry.as_ref().expect("topology")).expect("mesh");
        let vertex = |index: u32| -> [f64; 3] { std::array::from_fn(|axis| f64::from(mesh.positions[index as usize * 3 + axis])) };
        let centre = [1.0, 1.0, distance * 0.5];
        for triangle in mesh.indices.chunks_exact(3) {
            let [a, b, c] = [vertex(triangle[0]), vertex(triangle[1]), vertex(triangle[2])];
            assert!(scene::dot(scene::cross(scene::sub(b, a), scene::sub(c, a)), scene::sub(a, centre)) > 0.0, "{points:?} {distance}: {a:?} {b:?} {c:?} faces inward");
        }
    }
}

#[semio_framework_async_macros::async_test]
async fn a_wire_extrudes_along_the_committed_direction_flipped_or_slanted() {
    let rectangle = [[0.0; 3], [3.0, 0.0, 0.0], [3.0, 2.0, 0.0], [0.0, 2.0, 0.0], [0.0; 3]];
    for (direction, distance, volume, low, high) in [
        ([0.0, 0.0, -1.0], 5.0, 30.0, [0.0, 0.0, -5.0], [3.0, 2.0, 0.0]),
        ([0.0, 0.0, 1.0], -5.0, 30.0, [0.0, 0.0, -5.0], [3.0, 2.0, 0.0]),
        ([0.6, 0.0, 0.8], 5.0, 24.0, [0.0, 0.0, 0.0], [6.0, 2.0, 4.0]),
        ([-0.6, 0.0, -0.8], 5.0, 24.0, [-3.0, 0.0, -4.0], [3.0, 2.0, 0.0]),
    ] {
        let mut world = empty_world();
        polyline(&mut world, "rect", 72, &rectangle);
        let params = [("wireId", DslValue::String("rect".into())), ("direction", vector(direction)), ("distance", number(distance)), ("bothSides", DslValue::Bool(false))];
        let (_, observed) = commit(&mut world, "spatial.shape.feature.extrude-wire", &params, |kernel, request| surfaces::extrude_wire_to_solid(kernel, request));
        near_bounds(observed.bounds, low, high);
        assert_solid(&world, &observed.objects[0].id, volume, std::array::from_fn(|axis| (high[axis] - low[axis]) * 0.5));
    }
    let mut world = empty_world();
    polyline(&mut world, "rect", 73, &rectangle);
    let params = [("wireId", DslValue::String("rect".into())), ("direction", vector([1.0, 0.0, 0.0])), ("distance", number(5.0))];
    let (outcome, _) = commit(&mut world, "spatial.shape.feature.extrude-wire", &params, |kernel, request| surfaces::extrude_wire_to_solid(kernel, request));
    assert_eq!(outcome.map_err(|refusal| refusal.key()), Err("extrude-upright".to_string()));
}

#[semio_framework_async_macros::async_test]
async fn a_curve_extrudes_into_a_surface_along_a_slanted_or_flipped_direction() {
    let rectangle = [[0.0; 3], [3.0, 0.0, 0.0], [3.0, 2.0, 0.0], [0.0, 2.0, 0.0], [0.0; 3]];
    for (points, direction, distance, area, low, high) in [
        (rectangle.to_vec(), [0.6, 0.0, 0.8], 5.0, 44.0, [0.0, 0.0, 0.0], [6.0, 2.0, 4.0]),
        (rectangle[..2].to_vec(), [0.0, -0.6, -0.8], 2.0, 6.0, [0.0, -1.2, -1.6], [3.0, 0.0, 0.0]),
    ] {
        let mut world = empty_world();
        polyline(&mut world, "profile", 74, &points);
        let scene = world.scene();
        let context = HashMap::from([("curves".to_string(), ids(&["profile"])), ("direction".to_string(), vector(direction)), ("distance".to_string(), number(distance))]);
        let params = HashMap::new();
        let name = CadObjectName::Interaction { interaction_id: "closed-form".into(), ordinal: 1, part: None };
        let next_id: Ids = Box::new(|prefix| format!("{prefix}-along"));
        let outcome = surfaces::extrude_curves(&Request { scene: &scene, context: &context, params: &params, typology: "spatial.shape.surface.extrude-crv", name: &name, next_id: &next_id }).expect("a surface");
        let mut observed = Observed::default();
        apply(&mut world, &outcome, &mut observed);
        near_bounds(observed.bounds, low, high);
        assert!((observed.area - area).abs() < 1e-4, "area {}", observed.area);
    }
}

#[semio_framework_async_macros::async_test]
async fn a_curve_corner_follows_the_shared_rule_and_names_the_largest_size() {
    let raw = std::fs::read_to_string(semio_framework_test_fixtures::fixture_path!("../../🧪️tests/🧫️fixtures/📐️curve-corners/🔣️.json")).expect("corner fixture");
    let fixture = semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::parse(&raw, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("fixture json"));
    let close = |want: [f64; 3], got: [f64; 3]| want.iter().zip(got).all(|(want, got)| (want - got).abs() < 1e-6);
    for case in field(&fixture, "cases").as_array().expect("cases") {
        let name = field(case, "name").as_str().expect("case name");
        let rounded = field(case, "kind").as_str() == Some("fillet");
        let size = field(case, "size").as_f64();
        let mut world = empty_world();
        for (id, seed, key) in [("a", 75, "first"), ("b", 76, "second")] {
            let points: Vec<[f64; 3]> = field(case, key).as_array().expect("curve").iter().map(point).collect();
            polyline(&mut world, id, seed, &points);
        }
        let (outcome, _) = commit(&mut world, "t", &[], |_, request| {
            curves::corner_wire(request.scene, (&["a".to_string()], &["b".to_string()]), size, request.name, request.next_id, rounded).map(CommitOutcome::Replace)
        });
        let expect = field(case, "expect");
        if let Some(code) = expect.get("refusal").and_then(DslValue::as_str) {
            let refusal = outcome.expect_err(name);
            assert_eq!(refusal.reason.code(), code, "{name}");
            let largest = expect.get("largest").and_then(DslValue::as_f64).map(|largest| format!("{largest:.3}"));
            for (locale, language) in [(Locale::En, "en"), (Locale::De, "de")] {
                let largest = largest.clone().unwrap_or_default();
                let largest = if language == "de" { largest.replace('.', ",") } else { largest };
                let message = field(field(field(&fixture, "messages"), code), language).as_str().expect("message").replace("{largest}", &largest);
                assert_eq!(refusal.text(Terminology::Native, locale), message, "{name}");
            }
            continue;
        }
        let CommitOutcome::Replace(replacement) = outcome.expect(name) else { panic!("{name}: a replacement") };
        let id = replacement.created[0].object.id.clone();
        let run = CommitScene::default().with_created(&replacement.created).runs(&[id]).pop().expect(name).1;
        let meets = |a: [f64; 3], b: [f64; 3], from: [f64; 3], to: [f64; 3]| (close(a, from) && close(b, to)) || (close(a, to) && close(b, from));
        let ends: Vec<[f64; 3]> = field(expect, "ends").as_array().expect("ends").iter().map(point).collect();
        assert!(meets(ends[0], ends[1], run[0].start(), run[run.len() - 1].end()), "{name}: ends {run:?}");
        let tangent: Vec<[f64; 3]> = field(expect, "tangentPoints").as_array().expect("tangent points").iter().map(point).collect();
        let bridge = run.iter().find(|piece| meets(tangent[0], tangent[1], piece.start(), piece.end())).unwrap_or_else(|| panic!("{name}: no bridge in {run:?}"));
        match bridge {
            CurvePiece::Arc { center, sweep, .. } => {
                assert!(rounded && close(point(field(expect, "center")), *center), "{name}: arc {bridge:?}");
                assert!((field(expect, "sweep").as_f64().expect("sweep") - sweep.abs()).abs() < 1e-6, "{name}: sweep {sweep}");
            }
            _ => assert!(!rounded, "{name}: a fillet needs an arc, got {bridge:?}"),
        }
        let length: f64 = run.iter().map(CurvePiece::length).sum();
        assert!((field(expect, "length").as_f64().expect("length") - length).abs() < 1e-6, "{name}: length {length}");
    }
}

#[semio_framework_async_macros::async_test]
async fn a_fillet_or_chamfer_uses_exactly_the_committed_size_and_has_no_default() {
    for (rounded, size, length) in [(true, Some(1.0), Ok(6.0 + std::f64::consts::FRAC_PI_2)), (false, Some(1.0), Ok(6.0 + std::f64::consts::SQRT_2)), (true, None, Err("corner-size")), (false, Some(0.0), Err("corner-size"))] {
        let mut world = empty_world();
        polyline(&mut world, "a", 75, &[[0.0; 3], [4.0, 0.0, 0.0]]);
        polyline(&mut world, "b", 76, &[[0.0; 3], [0.0, 4.0, 0.0]]);
        let (outcome, observed) = commit(&mut world, "t", &[], |_, request| {
            curves::corner_wire(request.scene, (&["a".to_string()], &["b".to_string()]), size, request.name, request.next_id, rounded).map(CommitOutcome::Replace)
        });
        match length {
            Ok(length) => assert!((observed.length - length).abs() < 1e-4, "length {} {outcome:?}", observed.length),
            Err(key) => assert_eq!(outcome.map_err(|refusal| refusal.key()), Err(key.to_string())),
        }
    }
}

#[semio_framework_async_macros::async_test]
async fn a_box_of_height_zero_is_refused() {
    let params = HashMap::from([("cornerA".to_string(), vector([0.0; 3])), ("cornerB".to_string(), vector([1.0, 1.0, 0.0])), ("height".to_string(), number(0.0))]);
    let outcome = super::super::commit_primitive_box(&mut Brep::new(), &params, CadObjectName::literal("b"), |prefix| prefix.to_string());
    assert!(matches!(outcome, Some(CommitOutcome::Rejected(_))));
}

#[semio_framework_async_macros::async_test]
async fn a_millimetre_is_kept_and_nothing_is_refused() {
    let params = HashMap::from([("cornerA".to_string(), vector([0.0; 3])), ("cornerB".to_string(), vector([0.001, 1.0, 0.0])), ("height".to_string(), number(0.001))]);
    let outcome = super::super::commit_primitive_box(&mut Brep::new(), &params, CadObjectName::literal("b"), |prefix| prefix.to_string());
    let Some(CommitOutcome::Objects(objects)) = outcome else { panic!("a box") };
    assert_eq!(objects[0].extent, Some([0.001, 1.0, 0.001]));
    let scene = empty_world().scene();
    let context = HashMap::from([("points".to_string(), record(&[("center", vector([0.0; 3]))])), ("radius".to_string(), number(0.0))]);
    let params = HashMap::from([("resultKind".to_string(), DslValue::String("sphere".into()))]);
    let next_id: Ids = Box::new(|prefix| prefix.to_string());
    let outcome = super::super::commit_command_finish(&mut Brep::new(), &Request { scene: &scene, context: &context, params: &params, typology: "spatial.shape.solid.sphere", name: &CadObjectName::literal("s"), next_id: &next_id });
    assert!(matches!(outcome, Some(CommitOutcome::Rejected(_))), "a sphere of radius zero is refused");
}

/// 📼️ The persisted snapshot of `id` after a pack encode and decode.
fn reencoded(world: &World, id: &str) -> SemioBrepSnapshot {
    let snapshot = world.geometry.owned_breps.get(id).and_then(|lease| lease.0.as_deref()).expect("persisted topology");
    let bytes = <SemioBrepSnapshot as pack::snapshot::ArtifactPack>::encode_pack(snapshot);
    <SemioBrepSnapshot as pack::snapshot::ArtifactPack>::decode_pack(&bytes).expect("decodes its own pack")
}

#[semio_framework_async_macros::async_test]
async fn a_mirrored_cut_wall_survives_encode_and_decode() {
    let mut world = empty_world();
    boxed(&mut world, "wall", [0.0; 3], [4.0, 0.2, 3.0]);
    let opening = record(&[("origin", vector([1.0, -0.1, 0.0])), ("extent", vector([1.0, 0.4, 2.0])), ("yaw", number(0.0))]);
    let params = [("hostId", DslValue::String("wall".into())), ("openings", DslValue::Array(vec![opening]))];
    let (_, built) = commit(&mut world, "spatial.shape.primitive.box", &params, |kernel, request| construct::hosted(kernel, request));
    let host = built.objects.iter().find(|object| object.id == "wall").expect("the cut host").id.clone();
    let params = [("targets", ids(&[&host])), ("start", vector([0.0; 3])), ("end", vector([0.0, 1.0, 0.0]))];
    let (_, observed) = commit(&mut world, "t", &params, |_, request| transforms::mirror(request));
    let mut kernel = Brep::new();
    let solids = kernel.merge_representation(body_from_snapshot(&reencoded(&world, &observed.objects[0].id)).expect("decodes"));
    assert_eq!(solids.len(), 1);
    let volume = kernel.volume(&solids[0]).expect("volume");
    assert!((volume - 2.0).abs() < 1e-4, "volume {volume}");
}

#[semio_framework_async_macros::async_test]
async fn a_bare_face_is_mirrored_as_exact_topology() {
    let mut world = empty_world();
    boxed(&mut world, "plane", [1.0, 0.0, 0.0], [2.0, 1.0, 0.02]);
    world.objects[0].typology = "spatial.shape.surface.plane".into();
    let params = [("faceIds", ids(&["plane"])), ("distance", number(1.0))];
    let (_, built) = commit(&mut world, "spatial.shape.feature.offset-surface", &params, |_, request| surfaces::offset_surfaces(request));
    let id = built.objects[0].id.clone();
    let params = [("targets", ids(&[&id])), ("start", vector([0.0; 3])), ("end", vector([0.0, 1.0, 0.0]))];
    let (_, observed) = commit(&mut world, "t", &params, |_, request| transforms::mirror(request));
    assert!((observed.area - 2.0).abs() < 1e-4, "area {}", observed.area);
}

#[semio_framework_async_macros::async_test]
async fn a_slanted_scale_stretches_boxes_cylinders_cut_walls_and_curves_and_refuses_meshes() {
    let diagonal = std::f64::consts::FRAC_1_SQRT_2;
    let scaled = |world: &mut World, id: &str| {
        let params = [("targets", ids(&[id])), ("origin", vector([0.0; 3])), ("axis", vector([diagonal, diagonal, 0.0])), ("factor", number(2.0))];
        commit(world, "t", &params, |_, request| transforms::scale_selection(request, true))
    };
    let mut world = empty_world();
    boxed(&mut world, "cylinder", [0.0; 3], [2.0, 2.0, 3.0]);
    world.objects[0].typology = "spatial.shape.solid.cylinder".into();
    scaled(&mut world, "cylinder");
    let (volume, _, _) = solid_of(&world, "cylinder");
    assert!((volume - 6.0 * std::f64::consts::PI).abs() < 1e-2, "cylinder {volume}");

    let mut world = empty_world();
    boxed(&mut world, "wall", [0.0; 3], [4.0, 0.2, 3.0]);
    let opening = record(&[("origin", vector([1.0, -0.1, 0.0])), ("extent", vector([1.0, 0.4, 2.0])), ("yaw", number(0.0))]);
    let params = [("hostId", DslValue::String("wall".into())), ("openings", DslValue::Array(vec![opening]))];
    commit(&mut world, "spatial.shape.primitive.box", &params, |kernel, request| construct::hosted(kernel, request));
    scaled(&mut world, "wall");
    let (volume, _, _) = solid_of(&world, "wall");
    assert!((volume - 4.0).abs() < 1e-3, "cut wall {volume}");

    let mut world = empty_world();
    polyline(&mut world, "line", 30, &[[0.0; 3], [1.0, 0.0, 0.0]]);
    let (_, observed) = scaled(&mut world, "line");
    assert!((observed.length - 2.5f64.sqrt()).abs() < 1e-6, "length {}", observed.length);

    let mut world = empty_world();
    boxed(&mut world, "mesh", [0.0; 3], [1.0; 3]);
    world.objects[0].mesh_url = Some("mesh.glb".into());
    let (outcome, _) = scaled(&mut world, "mesh");
    assert_eq!(outcome.map_err(|refusal| refusal.key()), Err("mesh-cannot-shear:mesh".to_string()));
    let params = [("targets", ids(&["mesh"])), ("start", vector([0.0; 3])), ("end", vector([0.0, 1.0, 0.0]))];
    let (outcome, _) = commit(&mut world, "t", &params, |_, request| transforms::mirror(request));
    assert_eq!(outcome.map_err(|refusal| refusal.key()), Err("mesh-cannot-mirror:mesh".to_string()));
}

#[semio_framework_async_macros::async_test]
async fn a_network_takes_one_short_record_per_curve_and_refuses_an_open_ring() {
    let side = [[0.0; 3], [3.0, 0.0, 0.0], [3.0, 3.0, 0.0], [0.0, 3.0, 0.0]];
    let mut world = empty_world();
    for (index, name) in ["n1", "n2", "n3", "n4"].into_iter().enumerate() {
        polyline(&mut world, name, 40 + u32::try_from(index).unwrap(), &[side[index], side[(index + 1) % 4]]);
    }
    let records = |names: &[&str]| DslValue::Array(names.iter().map(|name| record(&[("id", DslValue::String(name.to_string())), ("edges", ids(&[name]))])).collect());
    let (_, observed) = commit(&mut world, "spatial.shape.surface.network-srf", &[("curves", records(&["n1", "n3", "n2", "n4"]))], |kernel, request| surfaces::network(kernel, request));
    assert!((observed.area - 9.0).abs() < 1e-4, "area {}", observed.area);
    for (names, refusal) in [(&["n1", "n2", "n3"][..], "network-needs-four-curves:3"), (&["n1", "n2", "n3", "n1"][..], "network-needs-four-curves:3")] {
        let (outcome, _) = commit(&mut world, "t", &[("curves", records(names))], |kernel, request| surfaces::network(kernel, request));
        assert_eq!(outcome.map_err(|found| found.key()), Err(refusal.to_string()));
    }
}

#[semio_framework_async_macros::async_test]
async fn a_sweep_takes_one_section_at_an_end_of_one_rail() {
    let mut world = empty_world();
    polyline(&mut world, "rail", 50, &[[0.0, 0.0, 5.0], [0.0; 3]]);
    polyline(&mut world, "section", 51, &[[0.0; 3], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0], [0.0, 1.0, 0.0], [0.0; 3]]);
    polyline(&mut world, "away", 52, &[[7.0, 0.0, 0.0], [7.0, 0.0, 5.0]]);
    let sweep = |world: &mut World, rail: &str, sections: &[&str]| {
        let params = [("rail", wire_record(rail)), ("sections", DslValue::Array(sections.iter().map(|id| wire_record(id)).collect()))];
        commit(world, "spatial.shape.surface.sweep1", &params, |kernel, request| surfaces::sweep1(kernel, request))
    };
    let (_, observed) = sweep(&mut world, "rail", &["section"]);
    assert!((observed.volume - 5.0).abs() < 1e-4, "volume {}", observed.volume);
    for (rail, sections, refusal) in [("away", &["section"][..], "section-off-rail"), ("rail", &["section", "section"][..], "sweep-one-section")] {
        let (outcome, _) = sweep(&mut world, rail, sections);
        assert_eq!(outcome.map_err(|found| found.key()), Err(refusal.to_string()));
    }
}
#[semio_framework_async_macros::async_test]
async fn a_full_circle_section_or_rail_is_swept_exactly_or_refused() {
    use std::f64::consts::{PI, TAU};
    let mut world = empty_world();
    let circle = |center: [f64; 3], radius: f64| CurvePiece::Arc { center, normal: [0.0, 0.0, 1.0], from: [center[0] + radius, center[1], center[2]], sweep: TAU };
    add_curve(&mut world, "disc", "spatial.shape.curve.circle", 60, &[circle([0.0; 3], 1.0)]);
    add_curve(&mut world, "ring", "spatial.shape.curve.circle", 61, &[circle([0.0; 3], 3.0)]);
    polyline(&mut world, "up", 62, &[[0.0; 3], [0.0, 0.0, 5.0]]);
    polyline(&mut world, "slant", 63, &[[0.0; 3], [3.0, 0.0, 4.0]]);
    polyline(&mut world, "bent", 64, &[[0.0; 3], [0.0, 0.0, 5.0], [0.0, 5.0, 5.0]]);
    polyline(&mut world, "profile", 65, &[[2.5, 0.0, -0.5], [3.5, 0.0, -0.5], [3.5, 0.0, 0.5], [2.5, 0.0, 0.5], [2.5, 0.0, -0.5]]);
    polyline(&mut world, "loop", 66, &[[0.0; 3], [4.0, 0.0, 0.0], [4.0, 4.0, 0.0], [0.0; 3]]);
    let sweep = |world: &mut World, rail: &str, section: &str| {
        let params = [("rail", wire_record(rail)), ("sections", DslValue::Array(vec![wire_record(section)]))];
        commit(world, "spatial.shape.surface.sweep1", &params, |kernel, request| surfaces::sweep1(kernel, request))
    };
    add_curve(&mut world, "upright", "spatial.shape.curve.circle", 67, &[CurvePiece::Arc { center: [3.0, 0.0, 0.0], normal: [0.0, 1.0, 0.0], from: [3.5, 0.0, 0.0], sweep: TAU }]);
    add_curve(&mut world, "quarter", "spatial.shape.curve.arc", 68, &[CurvePiece::Arc { center: [0.0; 3], normal: [0.0, 0.0, 1.0], from: [3.0, 0.0, 0.0], sweep: TAU / 4.0 }]);
    polyline(&mut world, "flat", 69, &[[0.0; 3], [5.0, 0.0, 0.0]]);
    for (rail, section, volume) in [("up", "disc", 5.0 * PI), ("ring", "profile", 6.0 * PI), ("slant", "disc", 4.0 * PI), ("ring", "upright", 1.5 * PI * PI), ("quarter", "upright", 0.375 * PI * PI), ("quarter", "profile", 1.5 * PI)] {
        let (outcome, observed) = sweep(&mut world, rail, section);
        let outcome = outcome.map(|_| ()).map_err(|found| found.key());
        assert!((observed.volume - volume).abs() < 1e-2 * volume, "{rail}: volume {}, expected {volume}, outcome {outcome:?}", observed.volume);
    }
    for (rail, section, refusal) in [("flat", "disc", "sweep-curved-section"), ("bent", "disc", "sweep-curved-section"), ("quarter", "disc", "section-off-rail"), ("ring", "disc", "sweep-circle-rail"), ("loop", "profile", "sweep-closed-rail")] {
        let (outcome, _) = sweep(&mut world, rail, section);
        assert_eq!(outcome.map_err(|found| found.key()), Err(refusal.to_string()), "{rail} {section}");
    }
    let params = [("railA", wire_record("ring")), ("railB", wire_record("up")), ("sections", DslValue::Array(vec![wire_record("profile")]))];
    let (outcome, _) = commit(&mut world, "spatial.shape.surface.sweep2", &params, |kernel, request| surfaces::sweep2(kernel, request));
    assert_eq!(outcome.map_err(|found| found.key()), Err("sweep-closed-rail".to_string()));
}
//#endregion 🔖️ClosedForm
