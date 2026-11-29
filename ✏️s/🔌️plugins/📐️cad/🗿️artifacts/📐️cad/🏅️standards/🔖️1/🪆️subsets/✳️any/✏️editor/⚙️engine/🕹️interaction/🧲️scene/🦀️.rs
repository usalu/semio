//! 🧲️ The document as the commit runner sees it: the session pane's objects plus the owned topology their breps name,
//! read into kernel operands (solids), wires (curve groups) and planar faces. Nothing here mutates the document —
//! a commit family reads operands through [`CommitScene`] and answers a [`super::CommitOutcome`].
//! @see [`super::commit_session`]

use semio_framework_3d_brep_engine::{Brep, BrepKernel, GeometryHandle};
use semio_s_artifact_cad_cad_model::geometry::{CadGeometry, CadObject, CadObjectName};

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
}

impl Wire {
    pub fn closed(&self) -> bool {
        self.points.len() > 3 && super::distance(self.points[0], self.points[self.points.len() - 1]) <= 1e-6
    }

    pub fn length(&self) -> f64 {
        self.points.windows(2).map(|pair| super::distance(pair[0], pair[1])).sum()
    }
}

/// 🧲️ The pane's objects and the owned topology their breps name.
#[derive(Clone, Default)]
pub struct CommitScene {
    pub objects: Vec<CadObject>,
    pub geometry: Option<CadGeometry>,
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

pub fn norm(a: Point) -> f64 {
    dot(a, a).sqrt()
}

pub fn unit(a: Point) -> Option<Point> {
    let length = norm(a);
    (length > 1e-12).then(|| scale(a, 1.0 / length))
}

/// 📏️ The two end points of a bar object (`origin` to `origin + R·[length,0,0]`).
pub fn bar_endpoints(object: &CadObject) -> (Point, Point) {
    let length = object.extent.map_or(0.0, |extent| extent[0]);
    let orientation = object.orientation.unwrap_or([0.0, 0.0, 0.0, 1.0]);
    (object.origin, add(object.origin, rotate(orientation, [length, 0.0, 0.0])))
}

fn wire_key(object: &CadObject) -> Option<(String, u32)> {
    match &object.label {
        CadObjectName::Interaction { interaction_id, ordinal, part: Some(_) } => Some((interaction_id.clone(), *ordinal)),
        _ => None,
    }
}

fn wire_part(object: &CadObject) -> u32 {
    match &object.label {
        CadObjectName::Interaction { part: Some(part), .. } => *part,
        _ => 0,
    }
}

impl CommitScene {
    pub fn new(objects: Vec<CadObject>, geometry: Option<CadGeometry>) -> Self {
        Self { objects, geometry }
    }

    pub fn object(&self, id: &str) -> Option<&CadObject> {
        self.objects.iter().find(|object| object.id == id)
    }

    /// ➕️ This scene with `created` objects the running commit already produced (a delegated call's result).
    pub fn with_created(&self, created: &[CadObject]) -> Self {
        let mut next = self.clone();
        next.objects.extend(created.iter().cloned());
        next
    }

    /// 📦️ The world-space axis-aligned bounds of an object's placed extent (a curve's bounds are its points').
    pub fn bounds(&self, id: &str) -> Option<(Point, Point)> {
        let object = self.object(id)?;
        let points: Vec<Point> = if operand_kind(object) == OperandKind::Curve {
            self.wire_of(id)?.points
        } else {
            let extent = object.extent?;
            let orientation = object.orientation.unwrap_or([0.0, 0.0, 0.0, 1.0]);
            (0..8).map(|mask| add(object.origin, rotate(orientation, [if mask & 1 == 0 { 0.0 } else { extent[0] }, if mask & 2 == 0 { 0.0 } else { extent[1] }, if mask & 4 == 0 { 0.0 } else { extent[2] }]))).collect()
        };
        let first = *points.first()?;
        Some(points.iter().fold((first, first), |(low, high), point| ([low[0].min(point[0]), low[1].min(point[1]), low[2].min(point[2])], [high[0].max(point[0]), high[1].max(point[1]), high[2].max(point[2])])))
    }

    /// 🎯️ The centre of an object's bounds.
    pub fn center(&self, id: &str) -> Option<Point> {
        let (low, high) = self.bounds(id)?;
        Some(scale(add(low, high), 0.5))
    }

    /// 〰️ The wire the curve object `id` belongs to: the bars sharing its interaction and ordinal, in part order, as
    /// far as each starts where the one before ends (a stale ordinal shared by an unrelated curve starts a wire of its own).
    pub fn wire_of(&self, id: &str) -> Option<Wire> {
        let object = self.object(id).filter(|object| operand_kind(object) == OperandKind::Curve)?;
        let mut members: Vec<&CadObject> = match wire_key(object) {
            Some(key) => self.objects.iter().filter(|candidate| operand_kind(candidate) == OperandKind::Curve && wire_key(candidate).as_ref() == Some(&key)).collect(),
            None => vec![object],
        };
        members.sort_by_key(|member| wire_part(member));
        let mut chains: Vec<Vec<&CadObject>> = Vec::new();
        for member in members {
            let (start, _) = bar_endpoints(member);
            match chains.last_mut() {
                Some(chain) if chain.last().is_some_and(|last| super::distance(bar_endpoints(last).1, start) <= 1e-6) => chain.push(member),
                _ => chains.push(vec![member]),
            }
        }
        let chain = chains.into_iter().find(|chain| chain.iter().any(|member| member.id == id))?;
        let mut points = Vec::new();
        for member in &chain {
            let (start, end) = bar_endpoints(member);
            if points.is_empty() {
                points.push(start);
            }
            points.push(end);
        }
        Some(Wire { ids: chain.iter().map(|member| member.id.clone()).collect(), points })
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
        let extent = object.extent?;
        let orientation = object.orientation.unwrap_or([0.0, 0.0, 0.0, 1.0]);
        let corner = |x: f64, y: f64| add(object.origin, rotate(orientation, [x * extent[0], y * extent[1], 0.0]));
        Some([corner(0.0, 0.0), corner(1.0, 0.0), corner(1.0, 1.0), corner(0.0, 1.0)])
    }

    /// 🧊️ The kernel solids the object `id` places in the world.
    pub fn solids(&self, kernel: &mut Brep, id: &str) -> Vec<GeometryHandle> {
        self.object(id).map(|object| semio_s_artifact_cad_cad_inferences::pane_world_solids(kernel, std::slice::from_ref(object), self.geometry.as_ref())).unwrap_or_default()
    }

    /// 🧊️ One kernel solid per selected solid object (curves and sheets are refused), fused when an object holds several.
    pub fn solid_operands(&self, kernel: &mut Brep, ids: &[String]) -> Result<Vec<GeometryHandle>, String> {
        let mut operands = Vec::new();
        for id in ids {
            let object = self.object(id).ok_or_else(|| format!("object {id} is not in the document"))?;
            if operand_kind(object) != OperandKind::Solid {
                return Err(format!("{id} is not a solid"));
            }
            let mut handles = self.solids(kernel, id).into_iter();
            let first = handles.next().ok_or_else(|| format!("{id} has no kernel solid"))?;
            let fused = handles.try_fold(first, |fused, next| kernel.fuse(&fused, &next)).map_err(|error| error.to_string())?;
            operands.push(fused);
        }
        Ok(operands)
    }
}
