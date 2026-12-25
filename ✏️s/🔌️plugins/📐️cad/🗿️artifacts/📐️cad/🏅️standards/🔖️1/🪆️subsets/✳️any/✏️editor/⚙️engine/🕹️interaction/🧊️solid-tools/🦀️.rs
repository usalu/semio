//! 🧊️ The solid tools of the commit runner: shell, solid offset, draft, revolve, pipe and the analytic primitives (cone,
//! torus, pyramid, prism, tube), every body computed by the framework brep kernel.
//! @see [`super::perform`]

use super::construct::{own_frame, own_place};
use super::operands::Element;
use super::results::{derived_results, local_results, shape_bounds, CreatedObject, Replacement};
use super::scene::{add, cross, dot, norm, operand_kind, rotate, scale, sub, unit, OperandKind, Point};
use super::wires::{run_closed, Run};
use super::{context_ids, parse_vec3, target_id, vec3_json, CommitOutcome, CommitRefusal, CommitScene, RefusalReason, Request};
use semio_framework_3d_brep_engine::{Brep, BrepKernel, BrepOperation, CurvePiece, GeometryHandle};
use semio_framework_value::DslValue;
use semio_s_artifact_cad_cad_model::geometry::{CadObject, CadObjectName};
use std::collections::{HashMap, VecDeque};

const UP: Point = [0.0, 0.0, 1.0];
const MOST_SIDES: f64 = 64.0;
const SMALLEST: f64 = 1e-6;
/// 📏️ How far a swept face of an open profile may lie from the profile, as a share of the profile's size, and still be one
/// of its own.
const ON_PROFILE: f64 = 2e-3;
/// 〰️ The most lines one piece of an open profile is measured with.
const MOST_CHORDS: u32 = 4096;

/// 🔢️ The finite number parameter `key`.
pub(super) fn number(request: &Request<'_, impl Fn(&str) -> String>, key: &str) -> Option<f64> {
    request.params.get(key).and_then(DslValue::as_f64).filter(|value| value.is_finite())
}

/// 📍️ The point parameter `key`.
pub(super) fn place(request: &Request<'_, impl Fn(&str) -> String>, key: &str) -> Result<Point, CommitRefusal> {
    request.params.get(key).and_then(parse_vec3).ok_or_else(|| RefusalReason::NothingToCommit.into())
}

/// 🎯️ The operand ids of the list parameter `key`.
pub(super) fn operands(request: &Request<'_, impl Fn(&str) -> String>, key: &str) -> Vec<String> {
    context_ids(request.params, key)
}

fn size(request: &Request<'_, impl Fn(&str) -> String>, key: &str, refusal: RefusalReason) -> Result<f64, CommitRefusal> {
    number(request, key).filter(|value| *value > SMALLEST).ok_or_else(|| refusal.into())
}

/// ⏳️ The tools whose kernel call runs as a job in slices, with progress and cancel.
pub const STAGED: &[&str] = &["solid.shell", "solid.offset", "solid.draft", "solid.revolve", "solid.pipe"];

/// 🪜️ What a staged tool does next.
pub enum Step {
    Run(BrepOperation, Staged),
    Done(Replacement),
}

/// 🧳️ What a staged tool keeps while the kernel works on its operation.
pub enum Staged {
    Reshape(CadObject),
    Pipe { typology: String },
    Revolve(Box<Turning>),
}

/// 🌀️ The curves of a revolve still to turn and the bodies already built.
pub struct Turning {
    curves: VecDeque<Run>,
    count: usize,
    current: Run,
    from: Point,
    axis: Point,
    angle: f64,
    created: Vec<CreatedObject>,
}

/// 🚦️ Reads the operands of the staged tool `action` and names its first kernel operation.
pub fn begin(kernel: &mut Brep, action: &str, request: &Request<'_, impl Fn(&str) -> String>) -> Result<Step, CommitRefusal> {
    match action {
        "solid.shell" => shell(kernel, request),
        "solid.offset" => offset(kernel, request),
        "solid.draft" => draft(kernel, request),
        "solid.revolve" => revolve(kernel, request),
        "solid.pipe" => pipe(kernel, request),
        other => Err(RefusalReason::UnknownAction.of(other)),
    }
}

/// 📥️ Takes the shape of the operation `staged` waited for: the next operation, or what the tool built.
pub fn proceed(kernel: &mut Brep, staged: Staged, shape: GeometryHandle, name: &CadObjectName, next_id: &impl Fn(&str) -> String) -> Result<Step, CommitRefusal> {
    match staged {
        Staged::Reshape(owner) => reshaped(kernel, &owner, &shape, next_id).map(Step::Done),
        Staged::Pipe { typology } => Ok(Step::Done(Replacement::new(derived_results(kernel, &[shape], &typology, name, next_id)?, Vec::new()))),
        Staged::Revolve(mut turning) => {
            let closed = run_closed(&turning.current);
            let (shape, typology) = if closed { (shape, "spatial.shape.solid.revolve") } else { (own_faces(kernel, &turning, &shape)?, "spatial.shape.surface.revolve") };
            let part = u32::try_from(turning.count - turning.curves.len()).unwrap_or(u32::MAX);
            let numbered = name.with_part(part);
            turning.created.extend(derived_results(kernel, &[shape], typology, if turning.count == 1 { name } else { &numbered }, next_id)?);
            next_turn(kernel, turning)
        }
    }
}

/// ♾️ Runs the staged tool `action` to its end.
pub fn run(kernel: &mut Brep, action: &str, request: &Request<'_, impl Fn(&str) -> String>) -> Result<CommitOutcome, CommitRefusal> {
    let mut step = begin(kernel, action, request)?;
    loop {
        match step {
            Step::Done(replacement) => return Ok(CommitOutcome::Replace(replacement)),
            Step::Run(operation, staged) => {
                let shape = kernel.run_operation_sync(operation)?.into_iter().next().ok_or(RefusalReason::EmptyShape)?;
                step = proceed(kernel, staged, shape, request.name, request.next_id)?;
            }
        }
    }
}

/// 🆕️ `shape` as one new object of the tool's typology.
fn made(kernel: &mut Brep, request: &Request<'_, impl Fn(&str) -> String>, shape: GeometryHandle, typology: &str) -> Result<CommitOutcome, CommitRefusal> {
    let created = derived_results(kernel, &[shape], typology, request.name, request.next_id)?;
    Ok(CommitOutcome::Replace(Replacement::new(created, Vec::new())))
}

/// 🔁️ The world solid `shape` standing for `owner` under its own id, so that the edit is one reshaping of that object.
fn reshaped(kernel: &mut Brep, owner: &CadObject, shape: &GeometryHandle, next_id: &impl Fn(&str) -> String) -> Result<Replacement, CommitRefusal> {
    let mut body = own_frame(kernel, owner, shape)?;
    let (low, high) = shape_bounds(kernel, &body)?;
    let boxed = !matches!(semio_s_artifact_cad_cad_inferences::typology_mesh_kind(&owner.typology), "cylinder" | "sphere");
    let shift = if boxed && dot(low, low) > 1e-12 { low } else { [0.0; 3] };
    if shift != [0.0; 3] {
        body = kernel.translate(&body, scale(shift, -1.0))?;
    }
    let mut created = local_results(kernel, &[body], &owner.typology, &owner.label, next_id)?;
    let orientation = owner.orientation.unwrap_or([0.0, 0.0, 0.0, 1.0]);
    let extent = std::array::from_fn(|axis| high[axis] - low[axis]);
    created.iter_mut().for_each(|created| own_place(owner, add(owner.origin, rotate(orientation, shift)), Some(extent), created));
    Ok(Replacement::new(created, vec![owner.id.clone()]))
}

/// 🎯️ The one solid the picks `ids` belong to, its kernel solid and the kernel faces among the picks.
fn picked_faces<'a>(kernel: &mut Brep, request: &'a Request<'_, impl Fn(&str) -> String>, ids: &[String]) -> Result<(&'a CadObject, GeometryHandle, Vec<GeometryHandle>), CommitRefusal> {
    let owners = request.scene.operand_objects(ids.to_vec());
    let [owner] = owners.as_slice() else { return Err(RefusalReason::PickOneSolid.into()) };
    let object = request.scene.object(owner).filter(|object| operand_kind(object) == OperandKind::Solid).ok_or(RefusalReason::PickOneSolid)?;
    let solid = request.scene.solid_operands(kernel, std::slice::from_ref(owner))?.into_iter().next().ok_or_else(|| RefusalReason::NoKernelSolid.of(owner))?;
    let mut faces = Vec::new();
    for component in ids.iter().filter_map(|id| request.scene.component(id)) {
        let outline = component.outline().filter(|_| component.element == Element::Face).ok_or(RefusalReason::PickFlatFaces)?;
        faces.push(kernel.drawn_face_sync(&solid, &outline)?.ok_or(RefusalReason::PickFlatFaces)?);
    }
    Ok((object, solid, faces))
}

/// 🐚️ Hollows a solid to walls `thickness` thick, the picked faces left open.
fn shell(kernel: &mut Brep, request: &Request<'_, impl Fn(&str) -> String>) -> Result<Step, CommitRefusal> {
    let thickness = size(request, "thickness", RefusalReason::WallThickness)?;
    let (owner, shape, open_faces) = picked_faces(kernel, request, &operands(request, "faces"))?;
    Ok(Step::Run(BrepOperation::Shell { shape, thickness, open_faces }, Staged::Reshape(owner.clone())))
}

/// ↔️ Grows (positive) or shrinks (negative) a solid by `distance`.
fn offset(kernel: &mut Brep, request: &Request<'_, impl Fn(&str) -> String>) -> Result<Step, CommitRefusal> {
    let distance = number(request, "distance").filter(|distance| distance.abs() > SMALLEST).ok_or(RefusalReason::OffsetDistance)?;
    let (owner, shape, _) = picked_faces(kernel, request, &request.scene.operand_objects(operands(request, "targets")))?;
    Ok(Step::Run(BrepOperation::OffsetSolid { shape, distance }, Staged::Reshape(owner.clone())))
}

/// 📐️ Tapers the picked faces by `angle` degrees about the horizontal plane through `neutral`, pulled upwards.
fn draft(kernel: &mut Brep, request: &Request<'_, impl Fn(&str) -> String>) -> Result<Step, CommitRefusal> {
    let angle = number(request, "angle").filter(|angle| angle.abs() > SMALLEST && angle.abs() < 89.0).ok_or(RefusalReason::DraftAngle)?;
    let neutral_point = place(request, "neutral")?;
    let (owner, shape, faces) = picked_faces(kernel, request, &operands(request, "faces"))?;
    if faces.is_empty() {
        return Err(RefusalReason::PickFlatFaces.into());
    }
    Ok(Step::Run(BrepOperation::Draft { shape, faces, pull_direction: UP, neutral_point, angle: angle.to_radians() }, Staged::Reshape(owner.clone())))
}

/// 🟦️ The planar face a closed run bounds.
fn face_of(kernel: &mut Brep, run: &[CurvePiece]) -> Result<GeometryHandle, CommitRefusal> {
    let ring: Run = match run {
        [piece] => {
            let (head, tail) = piece.split(0.5);
            vec![head, tail]
        }
        _ => run.to_vec(),
    };
    let wire = kernel.curve_wire_sync(&ring)?;
    Ok(kernel.face_from_wire_sync(&wire)?)
}

/// 📏️ The distance of `point` from the segment `a`–`b` in a half-plane of radius and height.
fn apart(point: [f64; 2], a: [f64; 2], b: [f64; 2]) -> f64 {
    let (along, to) = ([b[0] - a[0], b[1] - a[1]], [point[0] - a[0], point[1] - a[1]]);
    let length = along[0] * along[0] + along[1] * along[1];
    let t = if length > 0.0 { ((to[0] * along[0] + to[1] * along[1]) / length).clamp(0.0, 1.0) } else { 0.0 };
    (to[0] - along[0] * t).hypot(to[1] - along[1] * t)
}

/// 🧵️ An open profile closed over the axis, so that it bounds a face.
fn over_axis(run: &[CurvePiece], from: Point, axis: Point) -> Run {
    let foot = |point: Point| add(from, scale(axis, dot(sub(point, from), axis)));
    let (start, end) = (run[0].start(), run[run.len() - 1].end());
    let mut closed = run.to_vec();
    for (a, b) in [(end, foot(end)), (foot(end), foot(start)), (foot(start), start)] {
        if norm(sub(b, a)) > SMALLEST {
            closed.push(CurvePiece::Line { from: a, to: b });
        }
    }
    closed
}

/// 🌀️ The surface an open profile sweeps: of the solid its closed-up profile turns into, only the faces whose every
/// triangle turns back onto the profile are kept and sewn.
fn own_faces(kernel: &mut Brep, turning: &Turning, solid: &GeometryHandle) -> Result<GeometryHandle, CommitRefusal> {
    let half = |point: Point| {
        let rise = dot(sub(point, turning.from), turning.axis);
        [norm(sub(sub(point, turning.from), scale(turning.axis, rise))), rise]
    };
    let samples: Vec<[f64; 2]> = turning.current.iter().flat_map(|piece| (0..=8).map(|step| half(piece.point(f64::from(step) / 8.0)))).collect();
    let spread = |axis: usize| samples.iter().map(|at| at[axis]).fold(f64::NEG_INFINITY, f64::max) - samples.iter().map(|at| at[axis]).fold(f64::INFINITY, f64::min);
    let far = samples.iter().flat_map(|at| [at[0], at[1].abs()]).fold(norm(turning.from), f64::max);
    let near = (spread(0).hypot(spread(1)) * ON_PROFILE).max(far * 4e-7).max(1e-7);
    let sag = near / 6.0;
    let chords = |piece: &CurvePiece| {
        let mut count = 64u32;
        loop {
            let at = |step: f64| half(piece.point(step / f64::from(count)));
            let line: Vec<[f64; 2]> = (0..=count).map(|step| at(f64::from(step))).collect();
            if count >= MOST_CHORDS || line.windows(2).zip(0..count).all(|(pair, step)| apart(at(f64::from(step) + 0.5), pair[0], pair[1]) <= sag) {
                return line;
            }
            count *= 2;
        }
    };
    let profile: Vec<Vec<[f64; 2]>> = turning.current.iter().map(chords).collect();
    let mut kept = Vec::new();
    for handle in kernel.deconstruct(solid)?.faces {
        let mesh = kernel.tessellate(&handle, sag)?;
        let corner = |index: u32| -> Point { std::array::from_fn(|k| f64::from(mesh.position[index as usize * 3 + k])) };
        let own = !mesh.index.is_empty()
            && mesh.index.chunks_exact(3).all(|triangle| {
                let centre = half(scale(add(add(corner(triangle[0]), corner(triangle[1])), corner(triangle[2])), 1.0 / 3.0));
                profile.iter().any(|line| line.windows(2).any(|pair| apart(centre, pair[0], pair[1]) <= near))
            });
        if own {
            kept.push(handle);
        }
    }
    match kept.as_slice() {
        [] => Err(RefusalReason::EmptyShape.into()),
        [one] => Ok(one.clone()),
        many => Ok(kernel.sew_faces(many, 1e-6)?),
    }
}

/// 🔁️ The face of the next profile and the operation that turns it; done when none is left.
fn next_turn(kernel: &mut Brep, mut turning: Box<Turning>) -> Result<Step, CommitRefusal> {
    let Some(run) = turning.curves.pop_front() else { return Ok(Step::Done(Replacement::new(turning.created, Vec::new()))) };
    let face = if run_closed(&run) { face_of(kernel, &run)? } else { face_of(kernel, &over_axis(&run, turning.from, turning.axis))? };
    let operation = BrepOperation::Revolve { face, axis_origin: turning.from, axis_direction: turning.axis, angle: turning.angle };
    turning.current = run;
    Ok(Step::Run(operation, Staged::Revolve(turning)))
}

/// 🌀️ Turns every selected curve about the axis `start`–`end` by `angle` degrees: a closed curve into a solid, an open
/// one into a surface; the curves stay.
fn revolve(kernel: &mut Brep, request: &Request<'_, impl Fn(&str) -> String>) -> Result<Step, CommitRefusal> {
    let curves: VecDeque<Run> = request.scene.runs(&operands(request, "curves")).into_iter().map(|(_, run)| run).collect();
    if curves.is_empty() {
        return Err(RefusalReason::SelectCurve.into());
    }
    let (from, end) = (place(request, "start")?, place(request, "end")?);
    let axis = unit(sub(end, from)).ok_or(RefusalReason::AxisTooShort)?;
    let angle = number(request, "angle").filter(|angle| angle.abs() > SMALLEST && angle.abs() <= 360.0).ok_or(RefusalReason::TurnAngle)?.to_radians();
    next_turn(kernel, Box::new(Turning { count: curves.len(), curves, current: Vec::new(), from, axis, angle, created: Vec::new() }))
}

/// 🚿️ Sweeps a circle of `radius` along the selected curve.
fn pipe(kernel: &mut Brep, request: &Request<'_, impl Fn(&str) -> String>) -> Result<Step, CommitRefusal> {
    let radius = size(request, "radius", RefusalReason::ZeroRadius)?;
    let path = request.params.get("path").and_then(DslValue::as_array).and_then(|ids| ids.first()).and_then(target_id).ok_or(RefusalReason::SelectCurve)?;
    let rail = request.scene.curve_run(&path).ok_or(RefusalReason::SelectCurve)?;
    if matches!(rail.as_slice(), [piece @ CurvePiece::Arc { .. }] if piece.radius().is_some_and(|bend| bend <= radius + SMALLEST)) {
        return Err(RefusalReason::PipeTooThick.into());
    }
    let from = rail[0].start();
    let tangent = unit(sub(rail[0].point(1e-4), from)).ok_or(RefusalReason::SelectCurve)?;
    let side = unit(cross(tangent, UP)).or_else(|| unit(cross(tangent, [1.0, 0.0, 0.0]))).ok_or(RefusalReason::SelectCurve)?;
    let (head, tail) = CurvePiece::Arc { center: from, normal: tangent, from: add(from, scale(side, radius)), sweep: std::f64::consts::TAU }.split(0.5);
    let mut section = vec![head, tail];
    if !matches!(rail.as_slice(), [CurvePiece::Line { .. } | CurvePiece::Arc { .. }]) {
        section = section.iter().filter_map(CurvePiece::as_spline).collect();
    }
    let wire = kernel.curve_wire_sync(&section)?;
    let profile = kernel.face_from_wire_sync(&wire)?;
    let path = kernel.curve_wire_sync(&rail)?;
    Ok(Step::Run(BrepOperation::Sweep { profile, path }, Staged::Pipe { typology: request.typology.into() }))
}

/// 🍦️ A cone standing on `center`; with a top radius above zero it is cut off there.
pub fn cone(kernel: &mut Brep, request: &Request<'_, impl Fn(&str) -> String>) -> Result<CommitOutcome, CommitRefusal> {
    let center = place(request, "center")?;
    let radius = size(request, "radius", RefusalReason::ZeroRadius)?;
    let top = number(request, "topRadius").unwrap_or(0.0).max(0.0);
    let height = number(request, "height").filter(|height| height.abs() > SMALLEST).ok_or(RefusalReason::ZeroHeight)?;
    let at = |x: f64, z: f64| add(center, [x, 0.0, z]);
    let mut profile = vec![at(0.0, 0.0), at(radius, 0.0)];
    if top > SMALLEST {
        profile.push(at(top, height));
    }
    profile.push(at(0.0, height));
    let face = kernel.planar_face_from_points(&profile)?;
    let shape = kernel.revolve(&face, center, UP, std::f64::consts::TAU)?;
    recorded(made(kernel, request, shape, request.typology)?, "solid.cone", center, &[("radius", radius), ("topRadius", top), ("height", height)])
}

/// 🍩️ A torus lying flat about `center`.
pub fn torus(kernel: &mut Brep, request: &Request<'_, impl Fn(&str) -> String>) -> Result<CommitOutcome, CommitRefusal> {
    let center = place(request, "center")?;
    let (ring, tube) = (size(request, "radius", RefusalReason::ZeroRadius)?, size(request, "tubeRadius", RefusalReason::ZeroRadius)?);
    if tube >= ring {
        return Err(RefusalReason::TubeTooThick.into());
    }
    let shape = kernel.torus_prim(ring, tube)?;
    let shape = kernel.translate(&shape, center)?;
    recorded(made(kernel, request, shape, request.typology)?, "solid.torus", center, &[("radius", ring), ("tubeRadius", tube)])
}

/// ⬡️ The corners of the regular base about `center` with its first corner at `corner`, level with `center`.
fn base(request: &Request<'_, impl Fn(&str) -> String>) -> Result<Vec<Point>, CommitRefusal> {
    let (center, corner) = (place(request, "center")?, place(request, "corner")?);
    let sides = number(request, "sides").filter(|sides| sides.fract() == 0.0 && (3.0..=MOST_SIDES).contains(sides)).ok_or(RefusalReason::SideCount)?;
    let arm = [corner[0] - center[0], corner[1] - center[1]];
    if arm[0].hypot(arm[1]) <= SMALLEST {
        return Err(RefusalReason::ZeroRadius.into());
    }
    Ok((0..sides as u32)
        .map(|index| {
            let (sine, cosine) = (std::f64::consts::TAU * f64::from(index) / sides).sin_cos();
            add(center, [arm[0] * cosine - arm[1] * sine, arm[0] * sine + arm[1] * cosine, 0.0])
        })
        .collect())
}

/// 🔺️ A regular pyramid (`pointed`) or prism of `height` over its regular base.
pub fn pyramid(kernel: &mut Brep, request: &Request<'_, impl Fn(&str) -> String>, pointed: bool) -> Result<CommitOutcome, CommitRefusal> {
    let mut points = base(request)?;
    let height = number(request, "height").filter(|height| height.abs() > SMALLEST).ok_or(RefusalReason::ZeroHeight)?;
    if pointed {
        points.push(add(place(request, "center")?, [0.0, 0.0, height]));
    } else {
        let top: Vec<Point> = points.iter().map(|point| add(*point, [0.0, 0.0, height])).collect();
        points.extend(top);
    }
    let shape = kernel.convex_hull(&points)?;
    let (center, corner) = (place(request, "center")?, place(request, "corner")?);
    let arm = [corner[0] - center[0], corner[1] - center[1]];
    let values = [("radius", arm[0].hypot(arm[1])), ("sides", number(request, "sides").unwrap_or_default()), ("height", height), ("turn", arm[1].atan2(arm[0]))];
    recorded(made(kernel, request, shape, request.typology)?, if pointed { "solid.pyramid" } else { "solid.prism" }, center, &values)
}

/// 🥯️ A round tube: a cylinder of `radius` with a bore of `innerRadius`.
pub fn tube(kernel: &mut Brep, request: &Request<'_, impl Fn(&str) -> String>) -> Result<CommitOutcome, CommitRefusal> {
    let center = place(request, "center")?;
    let (outer, inner) = (size(request, "radius", RefusalReason::ZeroRadius)?, size(request, "innerRadius", RefusalReason::ZeroRadius)?);
    if inner >= outer {
        return Err(RefusalReason::BoreTooWide.into());
    }
    let height = number(request, "height").filter(|height| height.abs() > SMALLEST).ok_or(RefusalReason::ZeroHeight)?;
    let body = kernel.cylinder_prim(outer, height.abs())?;
    let bore = kernel.cylinder_prim(inner, height.abs() * 2.0)?;
    let bore = kernel.translate(&bore, [0.0, 0.0, -height.abs() * 0.5])?;
    let shape = kernel.cut(&body, &bore)?;
    let shape = kernel.translate(&shape, add(center, [0.0, 0.0, height.min(0.0)]))?;
    recorded(made(kernel, request, shape, request.typology)?, "solid.tube", center, &[("radius", outer), ("innerRadius", inner), ("height", height)])
}

/// 🏷️ The attribute a parametric body keeps its parameters under; every other reshaping of the body drops it.
pub const SHAPE_ATTRIBUTE: &str = "shape";

/// 🧾️ `outcome` with the parameters of the tool recorded on its object: `anchor` is the tool's centre about the object's
/// origin.
fn recorded(mut outcome: CommitOutcome, tool: &str, center: Point, values: &[(&str, f64)]) -> Result<CommitOutcome, CommitRefusal> {
    if let CommitOutcome::Replace(replacement) = &mut outcome {
        for created in &mut replacement.created {
            let anchor = sub(center, created.object.origin);
            let mut fields = vec![("tool".to_string(), DslValue::String(tool.into())), ("anchor".to_string(), vec3_json(anchor))];
            fields.extend(values.iter().map(|(key, value)| (key.to_string(), DslValue::float(*value))));
            created.attributes.push((SHAPE_ATTRIBUTE.into(), DslValue::String(semio_framework_pack_json::to_json_string(&DslValue::object(fields)))));
        }
    }
    Ok(outcome)
}

/// 🎛️ The parameters of each parametric tool, in the order they are shown.
const SHAPED: &[(&str, &[&str])] = &[("solid.cone", &["radius", "topRadius", "height"]), ("solid.torus", &["radius", "tubeRadius"]), ("solid.tube", &["radius", "innerRadius", "height"]), ("solid.pyramid", &["radius", "sides", "height"]), ("solid.prism", &["radius", "sides", "height"])];

fn shape_of(text: &str) -> Option<DslValue> {
    semio_framework_pack_json::from_json_str(text, semio_framework_pack_json::JsonMemberPolicy::Reject).ok()
}

/// 🎛️ The editable parameters of `object`: a body a tool built carries them in `shape`; a box, plane, cylinder or sphere
/// reads them from its extent as long as it is that primitive (`computed`: it holds topology of its own).
pub fn parameters(object: &CadObject, shape: Option<&str>, computed: bool) -> Vec<(&'static str, f64)> {
    if let Some(shape) = shape.and_then(shape_of) {
        let names = shape.get("tool").and_then(DslValue::as_str).and_then(|tool| SHAPED.iter().find(|(known, _)| *known == tool));
        return names.map_or_else(Vec::new, |(_, names)| names.iter().filter_map(|name| Some((*name, shape.get(name)?.as_f64()?))).collect());
    }
    let Some([width, depth, height]) = object.extent.filter(|_| !computed) else { return Vec::new() };
    match object.typology.as_str() {
        "spatial.shape.primitive.box" => vec![("width", width), ("depth", depth), ("height", height)],
        "spatial.shape.surface.plane" => vec![("width", width), ("depth", depth)],
        "spatial.shape.solid.cylinder" => vec![("radius", width.max(depth) * 0.5), ("height", height)],
        "spatial.shape.solid.sphere" => vec![("radius", width * 0.5)],
        _ => Vec::new(),
    }
}

/// ✏️ `object` with its parameter `key` set to `value`, as one reshaping under its own id; refused as its tool refuses.
pub fn reshape_parameter(object: &CadObject, shape: Option<&str>, computed: bool, (key, value): (&str, f64), next_id: &impl Fn(&str) -> String) -> Result<Replacement, CommitRefusal> {
    let held = parameters(object, shape, computed);
    if !held.iter().any(|(name, _)| *name == key) || !value.is_finite() {
        return Err(RefusalReason::NothingToCommit.into());
    }
    let Some(shape) = shape.and_then(shape_of) else {
        let flat = object.typology == "spatial.shape.surface.plane" || object.typology == "spatial.shape.primitive.box";
        if value <= SMALLEST {
            return Err(match key {
                "radius" => RefusalReason::ZeroRadius,
                "height" if !flat => RefusalReason::ZeroHeight,
                _ => RefusalReason::ZeroSize,
            }
            .into());
        }
        let mut extent = object.extent.ok_or(RefusalReason::NothingToCommit)?;
        match (key, object.typology.as_str()) {
            ("radius", "spatial.shape.solid.sphere") => extent = [value * 2.0; 3],
            ("radius", _) => (extent[0], extent[1]) = (value * 2.0, value * 2.0),
            ("width", _) => extent[0] = value,
            ("depth", _) => extent[1] = value,
            _ => extent[2] = value,
        }
        let next = CadObject { extent: Some(extent), ..object.clone() };
        return Ok(Replacement::new(vec![CreatedObject { object: next, geometry: None, attributes: Vec::new() }], vec![object.id.clone()]));
    };
    if value < 0.0 && key != "height" {
        return Err(RefusalReason::ZeroRadius.into());
    }
    let tool = shape.get("tool").and_then(DslValue::as_str).ok_or(RefusalReason::NothingToCommit)?;
    let read = |name: &str| if name == key { Some(value) } else { shape.get(name).and_then(DslValue::as_f64) };
    let mut params: HashMap<String, DslValue> = ["radius", "topRadius", "tubeRadius", "innerRadius", "height", "sides"].iter().filter_map(|name| Some((name.to_string(), DslValue::float(read(name)?)))).collect();
    let (sine, cosine) = read("turn").unwrap_or_default().sin_cos();
    let radius = read("radius").unwrap_or_default();
    params.insert("center".into(), vec3_json([0.0; 3]));
    params.insert("corner".into(), vec3_json([radius * cosine, radius * sine, 0.0]));
    let (scene, context, typology) = (CommitScene::default(), HashMap::new(), object.typology.clone());
    let request = Request { scene: &scene, context: &context, params: &params, typology: &typology, name: &object.label, next_id };
    let mut kernel = Brep::new();
    let outcome = match tool {
        "solid.cone" => cone(&mut kernel, &request),
        "solid.torus" => torus(&mut kernel, &request),
        "solid.tube" => self::tube(&mut kernel, &request),
        "solid.pyramid" => pyramid(&mut kernel, &request, true),
        "solid.prism" => pyramid(&mut kernel, &request, false),
        other => Err(RefusalReason::UnknownAction.of(other)),
    }?;
    let CommitOutcome::Replace(mut replacement) = outcome else { return Err(RefusalReason::NothingToCommit.into()) };
    let anchor = parse_vec3(shape.get("anchor").ok_or(RefusalReason::NothingToCommit)?).ok_or(RefusalReason::NothingToCommit)?;
    let stretch = object.scale.unwrap_or([1.0; 3]);
    for created in &mut replacement.created {
        let moved = add(anchor, created.object.origin);
        let origin = add(object.origin, rotate(object.orientation.unwrap_or([0.0, 0.0, 0.0, 1.0]), std::array::from_fn(|axis| moved[axis] * stretch[axis])));
        created.object = CadObject { extent: created.object.extent, typology: object.typology.clone(), origin, ..object.clone() };
        created.object.solid_handle = None;
        created.object.primitives = Vec::new();
    }
    replacement.consumed = vec![object.id.clone()];
    Ok(replacement)
}
