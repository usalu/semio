//! 🧲️ The document as the commit runner sees it: the session pane's objects plus the owned topology their breps name,
//! read into kernel operands (solids), wires (curve groups) and planar faces. Nothing here mutates the document —
//! a commit family reads operands through [`CommitScene`] and answers a [`super::CommitOutcome`].
//! @see [`super::commit_session`]

use super::results::CreatedObject;
use super::{CommitRefusal, RefusalReason};
use semio_framework_3d_brep_engine::{Brep, BrepKernel, GeometryHandle, GeometryKind};
use semio_s_artifact_cad_cad_model::geometry::{CadGeometry, CadObject};

pub type Point = [f64; 3];

/// 🧭️ What an object is to a commit family: a curve segment group, a surface sheet or a solid.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OperandKind {
    Curve,
    Surface,
    Solid,
}

impl OperandKind {
    /// 🏷️ The selection kind the interaction specs' `accept` lists name.
    pub fn selection_kind(self) -> &'static str {
        match self {
            Self::Curve => "wire",
            Self::Surface => "face",
            Self::Solid => "solid",
        }
    }
}

/// 〰️ One authored curve: the objects (bars) it persists as, in order, and the polyline through them.
#[derive(Clone, Debug, PartialEq)]
pub struct Wire {
    pub ids: Vec<String>,
    pub points: Vec<Point>,
    pub length: f64,
}

impl Wire {
    pub fn closed(&self) -> bool {
        self.points.len() > 3 && super::distance(self.points[0], self.points[self.points.len() - 1]) <= 1e-6
    }
}

/// 🧲️ The pane's objects and the owned topology their breps name.
#[derive(Clone, Default)]
pub struct CommitScene {
    pub objects: Vec<CadObject>,
    pub geometry: Option<CadGeometry>,
    /// 🕳️ The openings recorded on host elements, by element id.
    pub openings: std::collections::HashMap<String, Vec<Opening>>,
    positions: std::sync::OnceLock<std::collections::HashMap<String, usize>>,
    /// 🧭️ The construction plane the objects are placed in; commits are mapped back out of it.
    pub plane: super::work_plane::WorkPlane,
}

/// 🏷️ The attribute a host element records its openings under.
pub const OPENINGS_ATTRIBUTE: &str = "openings";

/// 🕳️ One recorded opening in fractions 0..1 of the host's length, along its axis from its start, and of its height,
/// so that it follows the host through moves, turns and scalings.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Opening {
    pub from: f64,
    pub to: f64,
    pub sill: f64,
    pub head: f64,
}

impl Opening {
    fn read(value: &semio_framework_value::DslValue) -> Option<Self> {
        let side = |key: &str| value.get(key).and_then(semio_framework_value::DslValue::as_f64).filter(|side| side.is_finite());
        Some(Self { from: side("from")?, to: side("to")?, sill: side("sill")?, head: side("head")? })
    }

    /// 📏️ The rectangle with its sides along the axis times `length` and its heights times `height`.
    pub fn scaled(&self, length: f64, height: f64) -> semio_framework_value::DslValue {
        let side = |key: &str, value: f64| (key.to_string(), semio_framework_value::DslValue::float(value));
        semio_framework_value::DslValue::object([side("from", self.from * length), side("to", self.to * length), side("sill", self.sill * height), side("head", self.head * height)])
    }

    /// 🪞️ The same opening seen from the other end of the axis.
    pub fn reversed(&self) -> Self {
        Self { from: 1.0 - self.to, to: 1.0 - self.from, ..*self }
    }
}

/// 📖️ The openings a recorded attribute text names; unreadable text names none.
pub fn openings_from_text(text: &str) -> Vec<Opening> {
    semio_framework_pack_json::from_json_str::<semio_framework_value::DslValue>(text, semio_framework_pack_json::JsonMemberPolicy::Reject)
        .ok()
        .and_then(|value| value.as_array().map(|rows| rows.iter().filter_map(Opening::read).collect()))
        .unwrap_or_default()
}

/// ✍️ The attribute that records `openings` on a host element.
pub fn openings_attribute(openings: &[Opening]) -> (String, semio_framework_value::DslValue) {
    (OPENINGS_ATTRIBUTE.to_string(), semio_framework_value::DslValue::Array(openings.iter().map(|opening| opening.scaled(1.0, 1.0)).collect()))
}

pub fn operand_kind(object: &CadObject) -> OperandKind {
    if object.typology.starts_with("spatial.shape.curve.") {
        OperandKind::Curve
    } else if object.typology.starts_with("spatial.shape.surface.") {
        OperandKind::Surface
    } else {
        OperandKind::Solid
    }
}

pub fn rotate(orientation: [f64; 4], vector: Point) -> Point {
    let [x, y, z, w] = orientation;
    let u = [x, y, z];
    let cross = |a: Point, b: Point| [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
    let t = cross(u, vector);
    let t = [2.0 * t[0], 2.0 * t[1], 2.0 * t[2]];
    let c = cross(u, t);
    [vector[0] + w * t[0] + c[0], vector[1] + w * t[1] + c[1], vector[2] + w * t[2] + c[2]]
}

pub fn add(a: Point, b: Point) -> Point {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

pub fn sub(a: Point, b: Point) -> Point {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

pub fn scale(a: Point, factor: f64) -> Point {
    [a[0] * factor, a[1] * factor, a[2] * factor]
}

pub fn dot(a: Point, b: Point) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

pub fn cross(a: Point, b: Point) -> Point {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

pub fn distance_between(a: Point, b: Point) -> f64 {
    norm(sub(a, b))
}

pub fn norm(a: Point) -> f64 {
    dot(a, a).sqrt()
}

pub fn unit(a: Point) -> Option<Point> {
    let length = norm(a);
    (length > 1e-12).then(|| scale(a, 1.0 / length))
}

/// 📐️ The object's extent as placed: its authored extent times its scale.
fn scaled_extent(object: &CadObject) -> Option<Point> {
    let factors = object.scale.unwrap_or([1.0; 3]);
    object.extent.map(|extent| [extent[0] * factors[0], extent[1] * factors[1], extent[2] * factors[2]])
}

impl CommitScene {
    pub fn new(objects: Vec<CadObject>, geometry: Option<CadGeometry>) -> Self {
        Self { objects, geometry, openings: std::collections::HashMap::new(), positions: Default::default(), plane: Default::default() }
    }

    /// 🧭️ The same scene as seen from the construction plane `plane`.
    pub fn on_plane(self, plane: super::work_plane::WorkPlane) -> Self {
        let mut scene = plane.scene_to_local(self);
        scene.plane = plane;
        scene
    }

    /// 🕳️ The same scene with the openings its host elements record.
    pub fn with_openings(mut self, openings: std::collections::HashMap<String, Vec<Opening>>) -> Self {
        self.openings = openings;
        self
    }

    /// 🔎️ The object `id` by an index built on the first lookup; an id the index no longer places is searched for.
    pub fn object(&self, id: &str) -> Option<&CadObject> {
        let positions = self.positions.get_or_init(|| self.objects.iter().enumerate().map(|(at, object)| (object.id.clone(), at)).collect());
        positions.get(id).and_then(|at| self.objects.get(*at)).filter(|object| object.id == id).or_else(|| self.objects.iter().find(|object| object.id == id))
    }

    /// ➕️ This scene with `created` objects the running commit already produced (a delegated call's result).
    pub fn with_created(&self, created: &[CreatedObject]) -> Self {
        let mut next = self.clone();
        next.positions = Default::default();
        for created in created {
            let mut object = created.object.clone();
            if let Some(snapshot) = &created.geometry {
                let geometry = next.geometry.get_or_insert_with(CadGeometry::default);
                if let Ok(mesh) = semio_s_artifact_cad_cad_model::geometry::mesh_from_owned_brep(snapshot) {
                    geometry.owned_breps.insert(object.id.clone(), semio_framework_value::retirement::arc_custody::ArcLease::new(std::sync::Arc::new(snapshot.clone())));
                    geometry.owned_meshes.insert(object.id.clone(), semio_framework_value::retirement::arc_custody::ArcLease::new(std::sync::Arc::new(mesh)));
                    object.solid_handle = Some(object.id.clone());
                }
            }
            next.objects.retain(|known| known.id != object.id);
            next.objects.push(object);
        }
        next
    }

    /// 📦️ The world-space axis-aligned bounds of an object's placed extent (a curve's bounds are its points').
    pub fn bounds(&self, id: &str) -> Option<(Point, Point)> {
        let object = self.object(id)?;
        let points: Vec<Point> = if operand_kind(object) == OperandKind::Curve {
            self.wire_of(id)?.points
        } else {
            let (low, high) = self.own_bounds(object)?;
            let orientation = object.orientation.unwrap_or([0.0, 0.0, 0.0, 1.0]);
            let factors = object.scale.unwrap_or([1.0; 3]);
            (0..8).map(|mask| add(object.origin, rotate(orientation, std::array::from_fn(|axis| factors[axis] * if mask >> axis & 1 == 0 { low[axis] } else { high[axis] })))).collect()
        };
        let first = *points.first()?;
        Some(points.iter().fold((first, first), |(low, high), point| ([low[0].min(point[0]), low[1].min(point[1]), low[2].min(point[2])], [high[0].max(point[0]), high[1].max(point[1]), high[2].max(point[2])])))
    }

    /// 📦️ The bounds of an object in its own frame, unscaled: of its owned topology where it has one; else of the primitive
    /// its typology and extent describe, a cylinder standing on its origin and a sphere lying about it.
    fn own_bounds(&self, object: &CadObject) -> Option<(Point, Point)> {
        let owned = object.solid_handle.as_ref().and_then(|handle| self.geometry.as_ref()?.owned_breps.get(handle)).and_then(|lease| lease.0.as_deref());
        if let Some(bounds) = owned.and_then(semio_s_artifact_cad_cad_model::geometry::owned_brep_bounds) {
            return Some(bounds);
        }
        let [width, depth, height] = object.extent?;
        Some(match semio_s_artifact_cad_cad_inferences::typology_mesh_kind(&object.typology) {
            "cylinder" => ([-width * 0.5, -depth * 0.5, 0.0], [width * 0.5, depth * 0.5, height]),
            "sphere" => ([-width * 0.5, -depth * 0.5, -height * 0.5], [width * 0.5, depth * 0.5, height * 0.5]),
            _ => ([0.0; 3], [width, depth, height]),
        })
    }

    /// 🎯️ The centre of an object's bounds.
    pub fn center(&self, id: &str) -> Option<Point> {
        let (low, high) = self.bounds(id)?;
        Some(scale(add(low, high), 0.5))
    }

    /// 〰️ The curve object `id` as a wire.
    pub fn wire_of(&self, id: &str) -> Option<Wire> {
        super::wires::wire_from(id, &self.curve_run(id)?)
    }

    /// 〰️ The distinct wires the objects `ids` belong to, in selection order.
    pub fn wires(&self, ids: &[String]) -> Vec<Wire> {
        let mut wires: Vec<Wire> = Vec::new();
        for id in ids {
            if let Some(wire) = self.wire_of(id) {
                if !wires.iter().any(|known| known.ids == wire.ids) {
                    wires.push(wire);
                }
            }
        }
        wires
    }

    /// ▭ The rectangle a plane object spans, in world space.
    pub fn plane_corners(&self, id: &str) -> Option<[Point; 4]> {
        let object = self.object(id).filter(|object| object.typology == "spatial.shape.surface.plane")?;
        let extent = scaled_extent(object)?;
        let orientation = object.orientation.unwrap_or([0.0, 0.0, 0.0, 1.0]);
        let corner = |x: f64, y: f64| add(object.origin, rotate(orientation, [x * extent[0], y * extent[1], 0.0]));
        Some([corner(0.0, 0.0), corner(1.0, 0.0), corner(1.0, 1.0), corner(0.0, 1.0)])
    }

    /// 🧊️ The kernel solids the object `id` places in the world.
    pub fn solids(&self, kernel: &mut Brep, id: &str) -> Vec<GeometryHandle> {
        self.object(id).map(|object| semio_s_artifact_cad_cad_inferences::pane_world_solids(kernel, std::slice::from_ref(object), self.geometry.as_ref())).unwrap_or_default()
    }

    /// 🧊️ One kernel solid per selected solid object (curves and sheets are refused), fused when an object holds several.
    pub fn solid_operands(&self, kernel: &mut Brep, ids: &[String]) -> Result<Vec<GeometryHandle>, CommitRefusal> {
        let mut operands = Vec::new();
        for id in ids {
            let object = self.object(id).ok_or_else(|| RefusalReason::NotInDocument.of(id))?;
            if operand_kind(object) != OperandKind::Solid {
                return Err(RefusalReason::NotSolid.of(id));
            }
            let handles = self.solids(kernel, id);
            if handles.iter().any(|handle| matches!(kernel.kind(handle), Ok(GeometryKind::Shell | GeometryKind::Face))) {
                return Err(RefusalReason::NotSolid.of(id));
            }
            let mut handles = handles.into_iter();
            let first = handles.next().ok_or_else(|| RefusalReason::NoKernelSolid.of(id))?;
            let fused = handles.try_fold(first, |fused, next| kernel.fuse(&fused, &next)).map_err(CommitRefusal::from)?;
            operands.push(fused);
        }
        Ok(operands)
    }
}
