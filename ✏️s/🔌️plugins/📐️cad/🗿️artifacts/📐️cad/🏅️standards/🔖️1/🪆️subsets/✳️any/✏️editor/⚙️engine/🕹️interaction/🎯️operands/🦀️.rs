//! 🎯️ Operands picked below the object: a vertex, edge or face id `<object>.<element>.<index>`, with
//! `~<handle>~<label>~<revision>` when the component carries a persistent label, which then decides the index.
//! @see [`super::scene::CommitScene`]

use super::scene::{add, cross, distance_between, dot, norm, operand_kind, rotate, sub, unit, CommitScene, OperandKind, Point};
use super::wires::{line_run, Run, JOINT};
use super::{CommitRefusal, RefusalReason};
use semio_framework_3d_brep_engine::{Brep, BrepKernel, GeometryHandle};
use semio_s_artifact_cad_cad_model::geometry::CadObject;
use semio_s_artifact_stdio_semio_brep::schema::snapshot::body::body_from_snapshot;

const FLAT: f64 = 1e-4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Element {
    Vertex,
    Edge,
    Face,
}

impl Element {
    fn parse(name: &str) -> Option<Self> {
        match name {
            "vertex" => Some(Self::Vertex),
            "edge" => Some(Self::Edge),
            "face" => Some(Self::Face),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Vertex => "vertex",
            Self::Edge => "edge",
            Self::Face => "face",
        }
    }
}

/// 🧩️ One picked component: its owning object, its index in the object's mesh and its world points (the vertex, the ends
/// of each edge segment, or the corners of each face triangle).
pub struct Component<'a> {
    pub object: &'a CadObject,
    pub element: Element,
    pub index: u32,
    pub points: Vec<Point>,
}

/// 📏️ What a picked component measures: where it is, how long an edge or how large a face is, and the radius of a
/// circular edge.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ComponentFacts {
    pub position: Point,
    pub length: Option<f64>,
    pub area: Option<f64>,
    pub radius: Option<f64>,
}

/// ⭕️ The radius of the circle every point of `line` lies on; `None` for a straight or otherwise shaped line.
fn circle_radius(line: &[Point]) -> Option<f64> {
    if line.len() < 4 {
        return None;
    }
    let (first, second, third) = (line[0], line[line.len() / 3], line[line.len() * 2 / 3]);
    let (a, b) = (sub(second, first), sub(third, first));
    let normal = cross(a, b);
    let twice_area = dot(normal, normal);
    if twice_area <= 1e-12 * dot(a, a) * dot(b, b) {
        return None;
    }
    let (ba, ab) = (cross(b, normal), cross(normal, a));
    let centre: Point = std::array::from_fn(|axis| first[axis] + (ba[axis] * dot(a, a) + ab[axis] * dot(b, b)) / (2.0 * twice_area));
    let radius = distance_between(centre, first);
    let flat = unit(normal)?;
    line.iter().all(|point| (distance_between(centre, *point) - radius).abs() <= radius * 1e-3 && dot(sub(*point, first), flat).abs() <= radius * 1e-3).then_some(radius)
}

fn welded(left: Point, right: Point) -> bool {
    distance_between(left, right) <= JOINT
}

impl Component<'_> {
    /// 📏️ The measures of the component; an edge or face is placed at its length or area weighted middle.
    pub fn facts(&self) -> ComponentFacts {
        let weighted = |parts: Vec<(f64, Point)>| {
            let total: f64 = parts.iter().map(|(weight, _)| weight).sum();
            let middle: Point = std::array::from_fn(|axis| parts.iter().map(|(weight, point)| weight * point[axis]).sum::<f64>() / total.max(f64::MIN_POSITIVE));
            (total, middle)
        };
        let mean = |points: &[Point]| -> Point { std::array::from_fn(|axis| points.iter().map(|point| point[axis]).sum::<f64>() / points.len() as f64) };
        match self.element {
            Element::Vertex => ComponentFacts { position: self.points[0], length: None, area: None, radius: None },
            Element::Edge => {
                let (length, position) = weighted(self.points.chunks_exact(2).map(|side| (distance_between(side[0], side[1]), mean(side))).collect());
                ComponentFacts { position, length: Some(length), area: None, radius: circle_radius(&self.polyline()) }
            }
            Element::Face => {
                let (area, position) = weighted(self.points.chunks_exact(3).map(|triangle| (norm(cross(sub(triangle[1], triangle[0]), sub(triangle[2], triangle[0]))) * 0.5, mean(triangle))).collect());
                ComponentFacts { position, length: None, area: Some(area), radius: None }
            }
        }
    }

    /// 〰️ The points along an edge, joints once.
    pub fn polyline(&self) -> Vec<Point> {
        let mut line: Vec<Point> = Vec::new();
        for point in &self.points {
            if !line.last().is_some_and(|last| welded(*last, *point)) {
                line.push(*point);
            }
        }
        line
    }

    pub fn normal(&self) -> Option<Point> {
        self.points.chunks_exact(3).find_map(|triangle| unit(cross(sub(triangle[1], triangle[0]), sub(triangle[2], triangle[0]))))
    }

    pub fn flat(&self) -> bool {
        let size = self.points.iter().map(|point| distance_between(*point, self.points[0])).fold(0.0, f64::max);
        let far = self.points.iter().flatten().fold(0.0_f64, |far, side| far.max(side.abs()));
        let slack = (size * 1e-3).min(FLAT).max(far * 2.5e-7);
        self.normal().is_some_and(|normal| self.points.iter().all(|point| dot(sub(*point, self.points[0]), normal).abs() <= slack))
    }

    pub fn area(&self) -> f64 {
        self.points.chunks_exact(3).map(|triangle| norm(cross(sub(triangle[1], triangle[0]), sub(triangle[2], triangle[0]))) * 0.5).sum()
    }

    /// 🔲️ The corners of a flat face bounded by one loop, in the winding of its triangles.
    pub fn outline(&self) -> Option<Vec<Point>> {
        if !self.flat() {
            return None;
        }
        let sides: Vec<(Point, Point)> = self.points.chunks_exact(3).flat_map(|triangle| [(triangle[0], triangle[1]), (triangle[1], triangle[2]), (triangle[2], triangle[0])]).collect();
        let mut open: Vec<(Point, Point)> = sides.iter().filter(|(from, to)| !sides.iter().any(|(other_from, other_to)| welded(*other_from, *to) && welded(*other_to, *from))).copied().collect();
        let (start, mut end) = open.pop()?;
        let mut ring = vec![start];
        while !welded(end, start) {
            let next = open.iter().position(|(from, _)| welded(*from, end))?;
            ring.push(end);
            end = open.swap_remove(next).1;
        }
        if !open.is_empty() {
            return None;
        }
        let count = ring.len();
        let corners: Vec<Point> = (0..count).filter(|at| unit(cross(sub(ring[*at], ring[(*at + count - 1) % count]), sub(ring[(*at + 1) % count], ring[*at]))).is_some()).map(|at| ring[at]).collect();
        (corners.len() >= 3).then_some(corners)
    }
}

impl CommitScene {
    /// 🧩️ The component `id` names, unless it names an object.
    pub fn component(&self, id: &str) -> Option<Component<'_>> {
        if self.object(id).is_some() {
            return None;
        }
        let mut parts = id.split('~');
        let (stem, index) = parts.next()?.rsplit_once('.')?;
        let (object_id, element) = stem.rsplit_once('.')?;
        let element = Element::parse(element)?;
        let object = self.object(object_id)?;
        let mesh = semio_s_artifact_cad_cad_inferences::object_mesh_data(object, self.geometry.as_ref());
        let index = match parts.nth(1) {
            Some(label) => u32::try_from(mesh.component_references.get(element.name())?.iter().position(|held| held.as_str() == label)?).ok()?,
            None => index.parse::<u32>().ok()?,
        };
        let scale = semio_s_artifact_cad_cad_inferences::object_scale_json(object);
        let orientation = object.orientation.unwrap_or([0.0, 0.0, 0.0, 1.0]);
        let world = |values: &[f32], at: usize| add(object.origin, rotate(orientation, std::array::from_fn(|axis| f64::from(values[at * 3 + axis]) * scale[axis])));
        let points: Vec<Point> = match element {
            Element::Vertex => mesh.vertex_ids.iter().enumerate().filter(|(_, held)| **held == index).map(|(at, _)| world(&mesh.positions, at)).collect(),
            Element::Edge => mesh.edge_ids.iter().enumerate().filter(|(_, held)| **held == index).flat_map(|(at, _)| [world(&mesh.edge_positions, at * 2), world(&mesh.edge_positions, at * 2 + 1)]).collect(),
            Element::Face => mesh.indices.chunks_exact(3).zip(mesh.face_ids.iter()).filter(|(_, held)| **held == index).flat_map(|(triangle, _)| triangle.iter().map(|corner| world(&mesh.positions, *corner as usize)).collect::<Vec<_>>()).collect(),
        };
        (!points.is_empty()).then_some(Component { object, element, index, points })
    }

    /// 🧊️ The objects the operands belong to, each once: a component stands for its owner.
    pub fn operand_objects(&self, ids: Vec<String>) -> Vec<String> {
        let mut objects: Vec<String> = Vec::new();
        for id in ids {
            let object = self.component(&id).map_or(id, |component| component.object.id.clone());
            if !objects.contains(&object) {
                objects.push(object);
            }
        }
        objects
    }

    /// 〰️ The curve a picked edge stands for: the whole curve object, or the line along an edge of a solid or surface.
    pub fn picked_edge_run(&self, id: &str) -> Option<Run> {
        let component = self.component(id).filter(|component| component.element == Element::Edge)?;
        if operand_kind(component.object) == OperandKind::Curve {
            Some(self.curve_pieces(component.object))
        } else {
            Some(line_run(&component.polyline(), false))
        }
    }

    /// 🎯️ The exact kernel face of a picked face of an unscaled owned brep; `None` when the object has no such brep.
    pub fn exact_face(&self, kernel: &mut Brep, face: &Component<'_>) -> Option<Result<GeometryHandle, CommitRefusal>> {
        let object = face.object;
        if semio_s_artifact_cad_cad_inferences::object_scale_json(object).iter().any(|factor| (factor - 1.0).abs() > 1e-12) {
            return None;
        }
        let snapshot = object.solid_handle.as_ref().and_then(|handle| self.geometry.as_ref()?.owned_breps.get(handle)).and_then(|lease| lease.0.as_deref())?;
        let mut adopted = || -> Result<GeometryHandle, CommitRefusal> {
            let body = body_from_snapshot(snapshot).map_err(|error| RefusalReason::Kernel.of(format!("{error:?}")))?;
            let held = body.faces.ids().nth(face.index as usize).ok_or_else(|| RefusalReason::NotInDocument.of(&object.id))?;
            let mut shape = kernel.adopt_face_sync(&body, held).map_err(CommitRefusal::from)?;
            let [x, y, z, w] = object.orientation.unwrap_or([0.0, 0.0, 0.0, 1.0]);
            let sine = norm([x, y, z]);
            if sine > 1e-12 {
                shape = kernel.rotate_sync(&shape, [x / sine, y / sine, z / sine], 2.0 * sine.atan2(w)).map_err(CommitRefusal::from)?;
            }
            kernel.translate_sync(&shape, object.origin).map_err(CommitRefusal::from)
        };
        Some(adopted())
    }

    /// 🟨️ The kernel face a surface operand names: a plane object, or a picked face that is exact or flat.
    pub fn face_operand(&self, kernel: &mut Brep, id: &str) -> Result<GeometryHandle, CommitRefusal> {
        let refused = || RefusalReason::NotPlaneSurface.of(id);
        let owner = self.component(id).map_or_else(|| id.to_string(), |component| component.object.id.clone());
        if let Some(corners) = self.plane_corners(&owner) {
            return kernel.planar_face_from_points(&corners).map_err(CommitRefusal::from);
        }
        let face = self.component(id).filter(|component| component.element == Element::Face).ok_or_else(refused)?;
        if let Some(exact) = self.exact_face(kernel, &face) {
            return exact;
        }
        let outline = face.outline().ok_or_else(refused)?;
        kernel.planar_face_from_points(&outline).map_err(CommitRefusal::from)
    }
}
