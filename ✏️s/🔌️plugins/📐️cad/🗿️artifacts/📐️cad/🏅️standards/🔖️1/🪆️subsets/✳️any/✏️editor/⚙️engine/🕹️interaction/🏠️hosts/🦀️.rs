//! 🏠️ An object's box in its own frame and the axis a hosted element sits on, read by the scene index and by commits.
//! @see [`super::construct::hosted`]

use super::construct::mitred_ends;
use super::distance;
use super::scene::{add, rotate, CommitScene, Point};
use semio_s_artifact_cad_cad_model::geometry::{CadGeometry, CadObject};
use semio_s_artifact_stdio_semio_brep::schema::snapshot::SemioBrepSnapshot;
use std::collections::{HashMap, HashSet};

/// 📐️ How close an end face reaches to the end of its box to count as that end, metres.
const END_REACH: f64 = 1e-6;

/// 🧮️ The fixture geometry's rows by id, so an object's primitives resolve to their points without scanning.
pub struct GeometryPoints<'a> {
    vertices: HashMap<&'a str, Point>,
    children: HashMap<&'a str, &'a [String]>,
}

impl<'a> GeometryPoints<'a> {
    pub fn new(geometry: &'a CadGeometry) -> Self {
        let vertices = geometry.vertices.iter().map(|vertex| (vertex.id.as_str(), vertex.position)).collect();
        let children = geometry
            .edges
            .iter()
            .map(|row| (row.id.as_str(), row.vertex_ids.as_slice()))
            .chain(geometry.wires.iter().map(|row| (row.id.as_str(), row.edge_ids.as_slice())))
            .chain(geometry.faces.iter().map(|row| (row.id.as_str(), row.wire_ids.as_slice())))
            .chain(geometry.shells.iter().map(|row| (row.id.as_str(), row.face_ids.as_slice())))
            .chain(geometry.solids.iter().map(|row| (row.id.as_str(), row.shell_ids.as_slice())))
            .collect();
        Self { vertices, children }
    }

    fn collect(&self, id: &str, seen: &mut HashSet<String>, points: &mut Vec<Point>) {
        if !seen.insert(id.to_string()) {
            return;
        }
        points.extend(self.vertices.get(id).copied());
        for child in self.children.get(id).copied().unwrap_or_default() {
            self.collect(child, seen, points);
        }
    }
}

fn bounds_of(points: impl IntoIterator<Item = Point>) -> Option<(Point, Point)> {
    points.into_iter().fold(None, |bounds, point| {
        let (low, high) = bounds.unwrap_or((point, point));
        Some((std::array::from_fn(|axis| low[axis].min(point[axis])), std::array::from_fn(|axis| high[axis].max(point[axis]))))
    })
}

/// 📦️ An object's box in its own frame: its owned topology, else its fixture primitives, else its typology extent.
pub fn local_box(object: &CadObject, geometry: Option<&CadGeometry>, points: Option<&GeometryPoints<'_>>) -> Option<(Point, Point)> {
    let owned = object.solid_handle.as_ref().and_then(|handle| geometry?.owned_meshes.get(handle)?.0.as_deref());
    if let Some(mesh) = owned.filter(|mesh| !mesh.positions.is_empty()) {
        return bounds_of(mesh.positions.chunks_exact(3).map(|p| [f64::from(p[0]), f64::from(p[1]), f64::from(p[2])]));
    }
    if let Some(points) = points {
        let (mut seen, mut found) = (HashSet::new(), Vec::new());
        for primitive in &object.primitives {
            points.collect(&primitive.primitive_id, &mut seen, &mut found);
        }
        if let Some(bounds) = bounds_of(found).filter(|(low, high)| distance(*low, *high) > 1e-9) {
            return Some(bounds);
        }
    }
    let extent = object.extent?;
    Some(match semio_s_artifact_cad_cad_inferences::typology_mesh_kind(&object.typology) {
        "cylinder" => {
            let radius = extent[0].max(extent[1]) * 0.5;
            ([-radius, -radius, 0.0], [radius, radius, extent[2]])
        }
        "sphere" => {
            let radius = extent[0].max(extent[1]).max(extent[2]) * 0.5;
            ([-radius; 3], [radius; 3])
        }
        _ => ([0.0; 3], extent),
    })
}

/// 🧱️ The own axis of a mitred part in its local frame: where its two ends cross mid-depth (`near` and `far` along `x`),
/// that `y`, and the depth. A part without an oblique end has none.
fn mitred_axis(topology: &SemioBrepSnapshot) -> Option<(f64, f64, f64, f64)> {
    let (low, high) = bounds_of(topology.vertices.iter().map(|vertex| [vertex.point.x, vertex.point.y, vertex.point.z]))?;
    let ends = mitred_ends(topology, low, high);
    if ends.is_empty() {
        return None;
    }
    let (near, far) = ends.into_iter().fold((low[0], high[0]), |(near, far), (from, to)| {
        let crossing = (from + to) * 0.5;
        (if from <= low[0] + END_REACH { crossing } else { near }, if to >= high[0] - END_REACH { crossing } else { far })
    });
    Some((near, far, (low[1] + high[1]) * 0.5, high[1] - low[1]))
}

/// 🧭️ The centre line of an object's local box in the world, at its base, and the thickness across it.
pub fn host_axis(scene: &CommitScene, object: &CadObject, low: Point, high: Point) -> (Point, Point, f64) {
    let scale = object.scale.unwrap_or([1.0; 3]);
    let orientation = object.orientation.unwrap_or([0.0, 0.0, 0.0, 1.0]);
    let place = |x: f64, y: f64| add(object.origin, rotate(orientation, [x * scale[0], y * scale[1], low[2] * scale[2]]));
    let (width, depth) = ((high[0] - low[0]) * scale[0].abs(), (high[1] - low[1]) * scale[1].abs());
    let center = [(low[0] + high[0]) * 0.5, (low[1] + high[1]) * 0.5];
    let own = object.solid_handle.as_ref().and_then(|handle| scene.geometry.as_ref()?.owned_breps.get(handle)).and_then(|lease| lease.0.as_deref());
    if let Some((near, far, middle, across)) = own.and_then(mitred_axis) {
        (place(near, middle), place(far, middle), across * scale[1].abs())
    } else if depth > width {
        (place(center[0], low[1]), place(center[0], high[1]), width)
    } else {
        (place(low[0], center[1]), place(high[0], center[1]), depth)
    }
}

/// 📏️ The axis start and end of the host `id` in the world, its thickness and its height.
pub fn host_span(scene: &CommitScene, id: &str) -> Option<(Point, Point, f64, f64)> {
    let object = scene.object(id)?;
    let points = scene.geometry.as_ref().map(GeometryPoints::new);
    let (low, high) = local_box(object, scene.geometry.as_ref(), points.as_ref())?;
    let (start, end, thickness) = host_axis(scene, object, low, high);
    Some((start, end, thickness, (high[2] - low[2]) * object.scale.unwrap_or([1.0; 3])[2].abs()))
}
