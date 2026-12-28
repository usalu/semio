//! 🏗️ Authored geometry inputs for CAD energy and structure estimates.

use std::collections::{HashMap, HashSet};

use semio_framework_3d_brep_engine::{Brep, BrepKernel, GeometryHandle, GeometryKind};
use semio_s_artifact_cad_cad_model::geometry::{CadGeometry, CadObject, import_geometry_handles};
use semio_s_artifact_stdio_semio_brep::schema::snapshot::{SemioBrepSnapshot, body::body_from_snapshot};

/// 📐️ Source granularity required by each authored statistic.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AecMeasure {
    Energy,
    Structure,
    Shape,
}

/// 🧮️ Aggregates in model-space metres without view-visibility filtering.
#[derive(Default)]
pub struct AecGeometryMeasures {
    pub solid_count: usize,
    pub volume: f64,
    pub area: f64,
    pub sizes: [f64; 3],
}

pub fn measure_shape_geometry(objects: &[CadObject], geometry: Option<&CadGeometry>) -> Option<AecGeometryMeasures> {
    measure_aec_geometry(objects, geometry, AecMeasure::Shape)
}

/// 📐️ Measures applicable objects using their referenced original topology. Unavailable geometry aborts the aggregate.
pub fn measure_aec_geometry<'a>(objects: impl IntoIterator<Item = &'a CadObject>, geometry: Option<&CadGeometry>, measure: AecMeasure) -> Option<AecGeometryMeasures> {
    let mut result = AecGeometryMeasures::default();
    let mut bounds = None;
    let mut authored = Vec::new();
    let mut seen_authored = HashSet::new();
    let mut seen_owned = HashSet::new();
    for object in objects {
        if let Some(id) = object.solid_handle.as_deref() {
            if let Some(snapshot) = geometry.and_then(|geometry| geometry.owned_breps.get(id)).and_then(|lease| lease.0.as_deref()) {
                let size = object.scale.unwrap_or([1.0; 3]);
                let orientation = object.orientation.unwrap_or([0.0, 0.0, 0.0, 1.0]);
                let identity = (id, object.origin.map(f64::to_bits), orientation.map(f64::to_bits), size.map(f64::to_bits));
                if seen_owned.insert(identity) {
                    measure_owned(snapshot, object.origin, orientation, size, measure, &mut result, &mut bounds)?;
                }
                continue;
            }
            if object.primitives.iter().all(|primitive| primitive.primitive_id.is_empty() || primitive.primitive_id == id) {
                return None;
            }
        }
        for primitive in &object.primitives {
            let id = primitive.primitive_id.as_str();
            if !id.is_empty() && seen_authored.insert(id) {
                authored.push(id);
            }
        }
    }
    if !authored.is_empty() {
        measure_authored(geometry?, &authored, measure, &mut result, &mut bounds)?;
    }
    if let Some((min, max)) = bounds {
        result.sizes = std::array::from_fn(|axis| max[axis] - min[axis]);
    }
    (result.volume.is_finite() && result.area.is_finite() && result.sizes.iter().all(|size| size.is_finite())).then_some(result)
}

fn measure_owned(snapshot: &SemioBrepSnapshot, origin: [f64; 3], orientation: [f64; 4], scale: [f64; 3], measure: AecMeasure, result: &mut AecGeometryMeasures, bounds: &mut Bounds) -> Option<()> {
    if !origin.into_iter().chain(orientation).chain(scale).all(f64::is_finite) {
        return None;
    }
    let mut kernel = Brep::new();
    let mut seen_faces = HashSet::new();
    let volume_scale = scale.into_iter().product::<f64>().abs();
    for root in kernel.merge_representation(body_from_snapshot(snapshot).ok()?) {
        match kernel.kind(&root).ok()? {
            GeometryKind::Solid => {
                result.solid_count += 1;
                result.volume += kernel.volume(&root).ok()? * volume_scale;
                if matches!(measure, AecMeasure::Energy | AecMeasure::Shape) {
                    for face in kernel.deconstruct(&root).ok()?.faces {
                        if seen_faces.insert(kernel.label(&face)?) {
                            result.area += scaled_face_area(&mut kernel, &face, scale)?;
                        }
                    }
                }
            }
            GeometryKind::Face if matches!(measure, AecMeasure::Energy | AecMeasure::Shape) => {
                if seen_faces.insert(kernel.label(&root)?) {
                    result.area += scaled_face_area(&mut kernel, &root, scale)?;
                }
            }
            _ => {}
        }
    }
    if matches!(measure, AecMeasure::Structure | AecMeasure::Shape) {
        for vertex in &snapshot.vertices {
            let local = [vertex.point.x * scale[0], vertex.point.y * scale[1], vertex.point.z * scale[2]];
            let point = placed_vertex(local, orientation, origin);
            extend_bounds(bounds, point)?;
        }
    }
    Some(())
}

fn scaled_face_area(kernel: &mut Brep, face: &GeometryHandle, scale: [f64; 3]) -> Option<f64> {
    if scale[0].abs() == scale[1].abs() && scale[0].abs() == scale[2].abs() {
        return Some(kernel.area(face).ok()? * scale[0].powi(2));
    }
    let scaled = kernel.scale_axes(face, scale, [0.0; 3]).ok()?;
    kernel.area(&scaled).ok()
}

fn placed_vertex(point: [f64; 3], [x, y, z, w]: [f64; 4], origin: [f64; 3]) -> [f64; 3] {
    let cross = |[a, b, c]: [f64; 3]| [y * c - z * b, z * a - x * c, x * b - y * a];
    let first = cross(point).map(|value| 2.0 * value);
    let second = cross(first);
    std::array::from_fn(|axis| origin[axis] + point[axis] + w * first[axis] + second[axis])
}

type Bounds = Option<([f64; 3], [f64; 3])>;

fn extend_bounds(bounds: &mut Bounds, point: [f64; 3]) -> Option<()> {
    if point.iter().any(|value| !value.is_finite()) {
        return None;
    }
    let (min, max) = bounds.get_or_insert((point, point));
    for axis in 0..3 {
        min[axis] = min[axis].min(point[axis]);
        max[axis] = max[axis].max(point[axis]);
    }
    Some(())
}

#[derive(Clone, Copy)]
enum AuthoredNode<'a> {
    Point([f64; 3]),
    Edge(&'a [String], bool),
    Wire(&'a [String]),
    Face(&'a [String], bool),
    Shell(&'a [String]),
    Solid(&'a [String]),
}

impl<'a> AuthoredNode<'a> {
    fn children(self) -> &'a [String] {
        match self {
            Self::Point(_) => &[],
            Self::Edge(children, _) | Self::Wire(children) | Self::Face(children, _) | Self::Shell(children) | Self::Solid(children) => children,
        }
    }
}

fn measure_authored(geometry: &CadGeometry, roots: &[&str], measure: AecMeasure, result: &mut AecGeometryMeasures, bounds: &mut Bounds) -> Option<()> {
    use AuthoredNode::*;

    let mut nodes = HashMap::new();
    nodes.extend(geometry.vertices.iter().map(|row| (row.id.as_str(), Point(row.position))));
    nodes.extend(geometry.edges.iter().map(|row| (row.id.as_str(), Edge(&row.vertex_ids, row.curve.kind == "line"))));
    nodes.extend(geometry.wires.iter().map(|row| (row.id.as_str(), Wire(&row.edge_ids))));
    nodes.extend(geometry.faces.iter().map(|row| (row.id.as_str(), Face(&row.wire_ids, row.surface.kind == "plane"))));
    nodes.extend(geometry.shells.iter().map(|row| (row.id.as_str(), Shell(&row.face_ids))));
    nodes.extend(geometry.solids.iter().map(|row| (row.id.as_str(), Solid(&row.shell_ids))));
    for anchor in &geometry.anchors {
        if let Some((id, [x, y, z])) = anchor.get("id").and_then(|value| value.as_str()).zip(anchor.get("position").and_then(|value| value.as_array())) {
            nodes.insert(id, Point([x.as_f64()?, y.as_f64()?, z.as_f64()?]));
        }
    }
    let mut solids = Vec::new();
    let mut faces = Vec::new();
    let mut seen_faces = HashSet::new();
    let mut seen_points = HashSet::new();
    for &root in roots {
        match nodes.get(root)? {
            Solid(shells) => {
                let [shell] = *shells else { return None };
                let Shell(members) = *nodes.get(shell.as_str())? else { return None };
                solids.push(root);
                faces.extend(members.iter().map(String::as_str).filter(|id| seen_faces.insert(*id)));
            }
            Face(_, _) if matches!(measure, AecMeasure::Energy | AecMeasure::Shape) && seen_faces.insert(root) => faces.push(root),
            _ => {}
        }
        if matches!(measure, AecMeasure::Structure | AecMeasure::Shape) {
            visit_authored_points(root, &nodes, &mut seen_points, bounds)?;
        }
    }
    result.solid_count += solids.len();
    if solids.is_empty() && faces.is_empty() {
        return Some(());
    }
    for &face in &faces {
        let Face([wire], true) = *nodes.get(face)? else { return None };
        let Wire(edges) = *nodes.get(wire.as_str())? else { return None };
        if !edges.iter().all(|id| matches!(nodes.get(id.as_str()), Some(Edge(_, true)))) {
            return None;
        }
    }
    let mut kernel = Brep::new();
    let handles = import_geometry_handles(&mut kernel, geometry);
    for id in solids {
        result.volume += kernel.volume(&GeometryHandle(handles.get(id)?.clone())).ok()?;
    }
    if matches!(measure, AecMeasure::Energy | AecMeasure::Shape) {
        for id in faces {
            result.area += kernel.area(&GeometryHandle(handles.get(id)?.clone())).ok()?;
        }
    }
    Some(())
}

fn visit_authored_points<'a>(id: &'a str, nodes: &HashMap<&'a str, AuthoredNode<'a>>, seen: &mut HashSet<&'a str>, bounds: &mut Bounds) -> Option<()> {
    if !seen.insert(id) {
        return Some(());
    }
    let node = *nodes.get(id)?;
    if let AuthoredNode::Point(point) = node {
        return extend_bounds(bounds, point);
    }
    for child in node.children() {
        visit_authored_points(child, nodes, seen, bounds)?;
    }
    Some(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use semio_framework_3d_brep_engine::BrepSession;
    use semio_framework_value::retirement::arc_custody::ArcLease;
    use semio_s_artifact_cad_cad_model::geometry::{CadEdge, CadEdgeCurve, CadFace, CadObjectName, CadPlaneSurface, CadVertex, CadWire};
    use semio_s_artifact_stdio_semio_brep::schema::snapshot::body::snapshot_from_body;
    use std::sync::Arc;

    #[test]
    fn authored_planar_face_contributes_surface_area_to_shape() {
        let fixture = include_str!("🧪️tests/authored-face.csv");
        let mut lines = fixture.lines().skip(1);
        let mut geometry = CadGeometry::default();
        for (index, line) in lines.by_ref().take(4).enumerate() {
            let position: Vec<f64> = line.split(',').map(|cell| cell.parse().unwrap()).collect();
            geometry.vertices.push(CadVertex { id: format!("vertex-{index}"), position: position.try_into().unwrap() });
        }
        for index in 0..geometry.vertices.len() {
            let next = (index + 1) % geometry.vertices.len();
            geometry.edges.push(CadEdge {
                id: format!("edge-{index}"),
                vertex_ids: vec![geometry.vertices[index].id.clone(), geometry.vertices[next].id.clone()],
                curve: CadEdgeCurve { kind: "line".into(), ..Default::default() },
            });
        }
        geometry.wires.push(CadWire { id: "wire".into(), edge_ids: geometry.edges.iter().map(|edge| edge.id.clone()).collect() });
        geometry.faces.push(CadFace {
            id: "face".into(),
            wire_ids: vec!["wire".into()],
            surface: CadPlaneSurface { kind: "plane".into(), origin: [0.0; 3], normal: [0.0, 0.0, 1.0] },
        });
        let expected: f64 = lines.next().unwrap().strip_prefix("area,").unwrap().parse().unwrap();
        let mut shape = AecGeometryMeasures::default();
        measure_authored(&geometry, &["face"], AecMeasure::Shape, &mut shape, &mut None).unwrap();
        assert!((shape.area - expected).abs() < 1e-8);
    }

    #[test]
    fn original_snapshot_measures_ignore_visibility_and_deduplicate_references() {
        let fixture = include_str!("../../../✏️editor/📌️panels/🔍️inspection/🏗️aec-stats/🧪️tests/🧫️fixtures/🔣️.csv");
        let row: Vec<_> = fixture.lines().find(|line| line.starts_with("scaled-envelope,")).unwrap().split(',').collect();
        let number = |column: usize| row[column].parse::<f64>().unwrap();
        let unit = std::f64::consts::FRAC_1_SQRT_2;
        let mut kernel = BrepSession::new();
        kernel.box_prim_sync(1.0, 1.0, 1.0).unwrap();
        let snapshot = snapshot_from_body(kernel.tessellation_body());
        let mut geometry = CadGeometry::default();
        geometry.owned_breps.insert("cube".into(), ArcLease::new(Arc::new(snapshot)));
        let object = CadObject {
            id: "cube-element".into(),
            label: CadObjectName::literal("Cube"),
            typology: "energy.energy.hull".into(),
            visible: false,
            locked: false,
            origin: [18.0, 0.0, 9.0],
            orientation: Some([0.0, 0.0, unit, unit]),
            scale: Some([number(5), number(6), number(7)]),
            mesh_url: None,
            extent: None,
            solid_handle: Some("cube".into()),
            primitives: Vec::new(),
            styling: Default::default(),
        };
        let energy = measure_aec_geometry([&object, &object], Some(&geometry), AecMeasure::Energy).unwrap();
        assert!((energy.volume - number(3)).abs() < 1e-8);
        assert!((energy.area - number(4)).abs() < 1e-8);
        let structure = measure_aec_geometry([&object], Some(&geometry), AecMeasure::Structure).unwrap();
        assert!((structure.volume - number(3)).abs() < 1e-8);
        for (size, expected) in structure.sizes.into_iter().zip([number(6), number(5), number(7)]) {
            assert!((size - expected).abs() < 1e-8);
        }
        let shape = measure_shape_geometry(&[object.clone()], Some(&geometry)).unwrap();
        assert_eq!(shape.solid_count, 1);
        assert!((shape.volume - number(3)).abs() < 1e-8);
        assert!((shape.area - number(4)).abs() < 1e-8);
        for (size, expected) in shape.sizes.into_iter().zip([number(6), number(5), number(7)]) {
            assert!((size - expected).abs() < 1e-8);
        }
        assert!(measure_aec_geometry([&object], None, AecMeasure::Energy).is_none());
        assert!(measure_shape_geometry(&[object], None).is_none());
    }
}
