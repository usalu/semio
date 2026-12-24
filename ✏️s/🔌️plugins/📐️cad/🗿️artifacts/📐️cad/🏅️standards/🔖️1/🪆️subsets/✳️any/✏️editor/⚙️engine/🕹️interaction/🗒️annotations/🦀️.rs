//! 🗒️ Persistent dimensions and notes: anchoring picked points to object geometry, following it, the measured value and
//! the commits of the annotation tools.
//!
//! An anchor inside an object's own box stores its position there as a fraction, so it follows moves, turns and resizes.
//! @see [`CadAnnotation`](semio_s_artifact_cad_cad_model::snapshot::CadAnnotation)

use super::hosts::{local_box, GeometryPoints};
use super::scene::{add, cross, dot, norm, operand_kind, rotate, scale, sub, unit, CommitScene, OperandKind, Point};
use super::{parse_vec3, CommitOutcome, CommitRefusal, Measurement, Quantity, RefusalReason, Request};
use semio_s_artifact_cad_cad_model::geometry::CadObject;
use semio_s_artifact_cad_cad_model::snapshot::{CadAnnotation, CadAnnotationAnchor};

/// 📏️ How far outside an object's box a point still anchors to it, metres.
const REACH: f64 = 1e-4;
/// 📏️ How far a dimension line stands off the measured points when the tool picked no offset, metres.
const STAND_OFF: f64 = 0.3;

fn unturned(orientation: [f64; 4], vector: Point) -> Point {
    let [x, y, z, w] = orientation;
    rotate([-x, -y, -z, w], vector)
}

/// 📦️ The box of `object` in its own frame, before scale, turn and placement.
fn frame_box(scene: &CommitScene, object: &CadObject, points: Option<&GeometryPoints<'_>>) -> Option<(Point, Point)> {
    if operand_kind(object) == OperandKind::Curve {
        let mut frame = scene.wire_of(&object.id)?.points.into_iter().map(|point| into_frame(object, point));
        let first = frame.next()?;
        return Some(frame.fold((first, first), |(low, high), point| (std::array::from_fn(|axis| low[axis].min(point[axis])), std::array::from_fn(|axis| high[axis].max(point[axis])))));
    }
    local_box(object, scene.geometry.as_ref(), points)
}

fn into_frame(object: &CadObject, point: Point) -> Point {
    let turned = unturned(object.orientation.unwrap_or([0.0, 0.0, 0.0, 1.0]), sub(point, object.origin));
    let factors = object.scale.unwrap_or([1.0; 3]);
    std::array::from_fn(|axis| if factors[axis].abs() > 1e-12 { turned[axis] / factors[axis] } else { 0.0 })
}

fn into_world(object: &CadObject, point: Point) -> Point {
    let factors = object.scale.unwrap_or([1.0; 3]);
    add(object.origin, rotate(object.orientation.unwrap_or([0.0, 0.0, 0.0, 1.0]), std::array::from_fn(|axis| point[axis] * factors[axis])))
}

/// 📌️ The anchor of a picked point: on the smallest visible object whose box holds it, else free.
pub fn anchor_at(scene: &CommitScene, point: Point) -> CadAnnotationAnchor {
    let points = scene.geometry.as_ref().map(GeometryPoints::new);
    let held = scene
        .objects
        .iter()
        .filter(|object| object.visible)
        .filter_map(|object| {
            let (low, high) = frame_box(scene, object, points.as_ref())?;
            let inside = into_frame(object, point);
            (0..3).all(|axis| inside[axis] >= low[axis] - REACH && inside[axis] <= high[axis] + REACH).then(|| {
                let fraction: Point = std::array::from_fn(|axis| if high[axis] - low[axis] > REACH { (inside[axis] - low[axis]) / (high[axis] - low[axis]) } else { 0.0 });
                let size: f64 = (0..3).map(|axis| (high[axis] - low[axis]).max(REACH)).product();
                (size, object.id.clone(), fraction)
            })
        })
        .min_by(|a, b| a.0.total_cmp(&b.0));
    match held {
        Some((_, object_id, fraction)) => CadAnnotationAnchor { object_id, fraction, point },
        None => CadAnnotationAnchor { object_id: String::new(), fraction: [0.0; 3], point },
    }
}

/// 📍️ Where `anchor` is now: on its object as that stands, else where it was authored.
pub fn anchor_position(scene: &CommitScene, anchor: &CadAnnotationAnchor) -> Point {
    let points = scene.geometry.as_ref().map(GeometryPoints::new);
    scene
        .object(&anchor.object_id)
        .and_then(|object| {
            let (low, high) = frame_box(scene, object, points.as_ref())?;
            Some(into_world(object, std::array::from_fn(|axis| low[axis] + anchor.fraction[axis] * (high[axis] - low[axis]))))
        })
        .unwrap_or(anchor.point)
}

/// 🗒️ One annotation as it stands: what to draw and what it measures.
#[derive(Clone, Debug, PartialEq)]
pub enum AnnotationShape {
    Dimension { from: Point, to: Point, offset: Point, witness: Point, value: f64 },
    Angle { vertex: Point, direction_a: Point, direction_b: Point, value: f64 },
    Radius { center: Point, rim: Point, offset: Point, value: f64 },
    Note { at: Point },
}

impl AnnotationShape {
    /// 📏️ The measured length in metres or angle in radians; a note measures nothing.
    pub fn value(&self) -> Option<f64> {
        match self {
            Self::Dimension { value, .. } | Self::Angle { value, .. } | Self::Radius { value, .. } => Some(*value),
            Self::Note { .. } => None,
        }
    }
}

fn angle_between(a: Point, b: Point) -> Option<f64> {
    Some(dot(unit(a)?, unit(b)?).clamp(-1.0, 1.0).acos())
}

/// 🧭️ The geometry of `annotation` on the scene as it stands; `None` when its points no longer span anything.
pub fn annotation_shape(scene: &CommitScene, annotation: &CadAnnotation) -> Option<AnnotationShape> {
    let at: Vec<Point> = annotation.anchors.iter().map(|anchor| anchor_position(scene, anchor)).collect();
    let shape = match (annotation.kind.as_str(), at.as_slice()) {
        ("linear", &[a, b]) => {
            let axis = unit(annotation.axis)?;
            let along = dot(sub(b, a), axis);
            let to = add(a, scale(axis, along));
            AnnotationShape::Dimension { from: a, to, offset: annotation.offset, witness: b, value: along.abs() }
        }
        ("aligned", &[a, b]) => AnnotationShape::Dimension { from: a, to: b, offset: annotation.offset, witness: b, value: norm(sub(b, a)) },
        ("angular", &[vertex, a, b]) => {
            let (direction_a, direction_b) = (sub(a, vertex), sub(b, vertex));
            AnnotationShape::Angle { vertex, direction_a, direction_b, value: angle_between(direction_a, direction_b)? }
        }
        ("radial", &[center, rim]) => AnnotationShape::Radius { center, rim, offset: annotation.offset, value: norm(sub(rim, center)) },
        ("note", &[anchor]) => AnnotationShape::Note { at: add(anchor, annotation.offset) },
        _ => return None,
    };
    (shape.value().is_none_or(|value| value > 1e-9)).then_some(shape)
}

/// 📏️ How far the extra handles of a selected note stand from its text, metres.
const HANDLE_REACH: f64 = 0.25;

/// 🧲️ One place of an annotation the pointer can take, and the unit direction it moves along.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AnnotationHandle {
    pub name: &'static str,
    pub position: Point,
    pub axis: Point,
}

/// ↔️ The direction a dimension line stands off in: that of its offset, else level and square to what it measures.
fn stand_off(offset: Point, along: Point) -> Point {
    unit(offset).or_else(|| unit(cross([0.0, 0.0, 1.0], along))).unwrap_or([1.0, 0.0, 0.0])
}

/// 🧲️ The handles of an annotation: the middle of a dimension line, the text of a note (three axes while selected) and, to
/// select it only, the arc of an angle.
pub fn annotation_handles(shape: &AnnotationShape, selected: bool) -> Vec<AnnotationHandle> {
    let line = |from: Point, to: Point, offset: Point| AnnotationHandle { name: "line", position: add(scale(add(from, to), 0.5), offset), axis: stand_off(offset, sub(to, from)) };
    match *shape {
        AnnotationShape::Dimension { from, to, offset, .. } => vec![line(from, to, offset)],
        AnnotationShape::Radius { center, rim, offset, .. } => vec![line(center, rim, offset)],
        AnnotationShape::Angle { vertex, direction_a, direction_b, .. } => {
            let bisector = unit(direction_a).zip(unit(direction_b)).and_then(|(a, b)| unit(add(a, b))).unwrap_or([1.0, 0.0, 0.0]);
            vec![AnnotationHandle { name: "arc", position: add(vertex, scale(bisector, 2.0 * HANDLE_REACH)), axis: bisector }]
        }
        AnnotationShape::Note { at } => [("x", [1.0, 0.0, 0.0]), ("y", [0.0, 1.0, 0.0]), ("z", [0.0, 0.0, 1.0])]
            .into_iter()
            .take(if selected { 3 } else { 1 })
            .map(|(name, axis)| AnnotationHandle { name, position: if selected { add(at, scale(axis, HANDLE_REACH)) } else { at }, axis })
            .collect(),
    }
}

/// ✋️ `annotation` with the handle `name` dragged `delta` metres along its axis: a note's text or a dimension line moves; an
/// angle's arc keeps its size on screen and stays.
pub fn dragged(annotation: &CadAnnotation, shape: &AnnotationShape, name: &str, delta: f64) -> Option<CadAnnotation> {
    if name == "arc" || !delta.is_finite() {
        return None;
    }
    let handle = annotation_handles(shape, true).into_iter().find(|handle| handle.name == name)?;
    Some(CadAnnotation { offset: add(annotation.offset, scale(handle.axis, delta)), ..annotation.clone() })
}

fn point_param(request: &Request<'_, impl Fn(&str) -> String>, key: &str) -> Result<Point, CommitRefusal> {
    request.params.get(key).and_then(parse_vec3).ok_or_else(|| RefusalReason::DegenerateAnnotation.into())
}

fn annotation(request: &Request<'_, impl Fn(&str) -> String>, kind: &str, points: &[Point], offset: Point, axis: Point, text: String) -> Result<CommitOutcome, CommitRefusal> {
    let drawn = CadAnnotation {
        id: (request.next_id)("annotation"),
        model_definition_id: String::new(),
        kind: kind.into(),
        anchors: points.iter().map(|point| anchor_at(request.scene, *point)).collect(),
        offset,
        axis,
        text,
        layer: String::new(),
    };
    if kind != "note" && annotation_shape(request.scene, &drawn).is_none() {
        return Err(RefusalReason::DegenerateAnnotation.into());
    }
    Ok(CommitOutcome::Annotate(Box::new(drawn)))
}

/// 📏️ A linear dimension between `p0` and `p1`: it measures along the plane axis the pick `at` stands off least.
pub fn linear(request: &Request<'_, impl Fn(&str) -> String>) -> Result<CommitOutcome, CommitRefusal> {
    let (a, b, at) = (point_param(request, "p0")?, point_param(request, "p1")?, point_param(request, "at")?);
    let away = sub(at, scale(add(a, b), 0.5));
    let axis = if away[1].abs() >= away[0].abs() { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] };
    annotation(request, "linear", &[a, b], sub(away, scale(axis, dot(away, axis))), axis, String::new())
}

/// 📐️ A dimension along the line from `p0` to `p1`, standing off where `at` was picked.
pub fn aligned(request: &Request<'_, impl Fn(&str) -> String>) -> Result<CommitOutcome, CommitRefusal> {
    let (a, b, at) = (point_param(request, "p0")?, point_param(request, "p1")?, point_param(request, "at")?);
    let along = unit(sub(b, a)).ok_or(RefusalReason::DegenerateAnnotation)?;
    let away = sub(at, scale(add(a, b), 0.5));
    annotation(request, "aligned", &[a, b], sub(away, scale(along, dot(away, along))), [0.0; 3], String::new())
}

/// 📐️ The angle at `vertex` between the arms to `a` and `b`.
pub fn angular(request: &Request<'_, impl Fn(&str) -> String>) -> Result<CommitOutcome, CommitRefusal> {
    let points = [point_param(request, "vertex")?, point_param(request, "a")?, point_param(request, "b")?];
    annotation(request, "angular", &points, [0.0; 3], [0.0; 3], String::new())
}

/// ⭕️ The radius from `center` to `rim`.
pub fn radial(request: &Request<'_, impl Fn(&str) -> String>) -> Result<CommitOutcome, CommitRefusal> {
    let points = [point_param(request, "center")?, point_param(request, "rim")?];
    annotation(request, "radial", &points, [0.0; 3], [0.0; 3], String::new())
}

/// 🗒️ A text note at `at`.
pub fn note(request: &Request<'_, impl Fn(&str) -> String>) -> Result<CommitOutcome, CommitRefusal> {
    let text = request.params.get("text").and_then(|value| value.as_str()).map(str::trim).filter(|text| !text.is_empty()).ok_or(RefusalReason::NoteNeedsText)?.to_string();
    annotation(request, "note", &[point_param(request, "at")?], [0.0; 3], [0.0; 3], text)
}

/// 📐️ Measures the angle at `vertex`; with `keep` the value stays in the document as an angular dimension.
pub fn measure_angle(request: &Request<'_, impl Fn(&str) -> String>) -> Result<CommitOutcome, CommitRefusal> {
    if keeps(request) {
        return angular(request);
    }
    let (vertex, a, b) = (point_param(request, "vertex")?, point_param(request, "a")?, point_param(request, "b")?);
    let value = angle_between(sub(a, vertex), sub(b, vertex)).ok_or(RefusalReason::DegenerateAnnotation)?;
    Ok(CommitOutcome::Measured(Measurement { quantity: Quantity::Angle, value }))
}

/// 📌️ Whether a measure commit asks to keep its value as a dimension.
pub fn keeps(request: &Request<'_, impl Fn(&str) -> String>) -> bool {
    request.params.get("keep").and_then(|value| value.as_bool()) == Some(true)
}

/// 📏️ The measured distance of two picked points kept as an aligned dimension standing off in the plane.
pub fn kept_distance(request: &Request<'_, impl Fn(&str) -> String>, a: Point, b: Point) -> Result<CommitOutcome, CommitRefusal> {
    let along = unit(sub(b, a)).ok_or(RefusalReason::DegenerateAnnotation)?;
    let side = unit(cross([0.0, 0.0, 1.0], along)).unwrap_or([1.0, 0.0, 0.0]);
    annotation(request, "aligned", &[a, b], scale(side, STAND_OFF), [0.0; 3], String::new())
}
