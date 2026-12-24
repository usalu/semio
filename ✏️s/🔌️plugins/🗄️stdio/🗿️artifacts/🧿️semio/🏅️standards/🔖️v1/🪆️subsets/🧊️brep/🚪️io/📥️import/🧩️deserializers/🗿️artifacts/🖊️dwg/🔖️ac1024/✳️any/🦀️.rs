//! 📥️ `dwg` (ac1024) → `s.stdio.semio/v1/brep` — lines, circles, arcs, splines and open polylines become edges on
//! shared vertices, and every `3DFACE` and polyface mesh face becomes a planar face bounded by straight edges.
//! Points, texts, ellipses and bulged polyline segments have no exact counterpart and are counted as left out.

use semio_s_artifact_stdio_semio_brep::schema::snapshot::{BrepCurve, BrepEdge, BrepFace, BrepLoop, BrepLoopEdge, BrepSurface, BrepVertex, SemioBrepSnapshot, STDIO_SEMIOBREP_DOCUMENT_SCHEMA};
use semio_s_artifact_stdio_semio_base::schema::geometry::SemioPoint3;
use {semio_plugin::ArtifactDeserializer,semio_framework_artifact_reference::Dialect,semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};
use semio_s_artifact_stdio_dwg_geometry::standards::v_ac1024::subsets::any::schema::geometry::{object_axes, DwgDrawing, DwgGeometry};
use semio_s_artifact_stdio_dwg_snapshot::standards::v_ac1024::subsets::any::schema::snapshot::DwgSnapshot;

const FROM_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.dwg", standard: StandardId("ac1024"), subset: SubsetId::ANY };
const INTO_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.semio", standard: StandardId("v1"), subset: SubsetId("brep") };
const TOLERANCE: f64 = 1e-9;

//#region 🔖️Topology
#[derive(Default)]
struct Builder {
    brep: SemioBrepSnapshot,
    vertices: std::collections::HashMap<[i64; 3], String>,
    lines: std::collections::HashMap<(String, String), String>,
}

fn point(at: [f64; 3]) -> SemioPoint3 {
    SemioPoint3 { x: at[0], y: at[1], z: at[2] }
}

fn difference(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

impl Builder {
    fn vertex(&mut self, at: [f64; 3]) -> String {
        let key = at.map(|value| (value / TOLERANCE).round() as i64);
        if let Some(id) = self.vertices.get(&key) {
            return id.clone();
        }
        let id = format!("v{}", self.brep.vertices.len() + 1);
        self.brep.vertices.push(BrepVertex { id: id.clone(), point: point(at), tol: TOLERANCE });
        self.vertices.insert(key, id.clone());
        id
    }

    fn edge(&mut self, start_vertex: String, end_vertex: String, curve: BrepCurve) -> String {
        let id = format!("e{}", self.brep.edges.len() + 1);
        self.brep.edges.push(BrepEdge { id: id.clone(), start_vertex, end_vertex, curve, tol: TOLERANCE });
        id
    }

    fn line(&mut self, from: [f64; 3], to: [f64; 3]) -> Option<BrepLoopEdge> {
        let (start, end) = (self.vertex(from), self.vertex(to));
        if start == end {
            return None;
        }
        if let Some(edge) = self.lines.get(&(end.clone(), start.clone())) {
            return Some(BrepLoopEdge { edge: edge.clone(), orientation: false });
        }
        if let Some(edge) = self.lines.get(&(start.clone(), end.clone())) {
            return Some(BrepLoopEdge { edge: edge.clone(), orientation: true });
        }
        let edge = self.edge(start.clone(), end.clone(), BrepCurve::Line { origin: point(from), direction: point(difference(to, from)) });
        self.lines.insert((start, end), edge.clone());
        Some(BrepLoopEdge { edge, orientation: true })
    }

    fn face(&mut self, corners: &[[f64; 3]]) {
        let edges: Vec<_> = (0..corners.len()).filter_map(|index| self.line(corners[index], corners[(index + 1) % corners.len()])).collect();
        if edges.len() < 3 {
            return;
        }
        let normal = (0..corners.len()).fold([0.0; 3], |sum, index| {
            let (a, b) = (corners[index], corners[(index + 1) % corners.len()]);
            [sum[0] + (a[1] - b[1]) * (a[2] + b[2]), sum[1] + (a[2] - b[2]) * (a[0] + b[0]), sum[2] + (a[0] - b[0]) * (a[1] + b[1])]
        });
        let length = normal.iter().map(|value| value * value).sum::<f64>().sqrt().max(f64::MIN_POSITIVE);
        let outer_loop = format!("l{}", self.brep.loops.len() + 1);
        self.brep.loops.push(BrepLoop { id: outer_loop.clone(), edges });
        self.brep.faces.push(BrepFace { id: format!("f{}", self.brep.faces.len() + 1), outer_loop, inner_loops: Vec::new(), surface: BrepSurface::Plane { origin: point(corners[0]), normal: point(normal.map(|value| value / length)) }, orientation: true, tol: TOLERANCE });
    }

    fn circular(&mut self, center: [f64; 3], radius: f64, normal: [f64; 3], angles: Option<(f64, f64)>) {
        let [x, y, n] = object_axes(normal);
        let world = |local: [f64; 3]| [0, 1, 2].map(|axis| x[axis] * local[0] + y[axis] * local[1] + n[axis] * local[2]);
        let at = |angle: f64| world([center[0] + radius * angle.cos(), center[1] + radius * angle.sin(), center[2]]);
        let (start, end) = angles.unwrap_or((0.0, 0.0));
        let (start, end) = (self.vertex(at(start)), self.vertex(at(end)));
        self.edge(start, end, BrepCurve::Circle { center: point(world(center)), axis: point(n), radius });
    }
}

/// 🧊️ The B-rep of a DWG drawing and the number of entities it left out.
pub fn brep_from_dwg_drawing(drawing: &DwgDrawing) -> (SemioBrepSnapshot, usize) {
    let mut builder = Builder::default();
    let mut left_out = 0;
    for entity in &drawing.entities {
        match &entity.geometry {
            DwgGeometry::Line { start, end } => {
                builder.line(*start, *end);
            }
            DwgGeometry::Circle { center, radius, normal } => builder.circular(*center, *radius, *normal, None),
            DwgGeometry::Arc { center, radius, start_angle, end_angle, normal } => builder.circular(*center, *radius, *normal, Some((*start_angle, *end_angle))),
            DwgGeometry::Spline { degree, control_points, knots, weights } => match (control_points.first(), control_points.last()) {
                (Some(first), Some(last)) => {
                    let (start, end) = (builder.vertex(*first), builder.vertex(*last));
                    builder.edge(start, end, BrepCurve::Nurbs { control_points: control_points.iter().copied().map(point).collect(), weights: if weights.is_empty() { vec![1.0; control_points.len()] } else { weights.clone() }, degree: *degree, knots: knots.clone() });
                }
                _ => left_out += 1,
            },
            DwgGeometry::Polyline3d { closed, vertices } => {
                for index in 0..vertices.len().saturating_sub(usize::from(!closed)) {
                    builder.line(vertices[index], vertices[(index + 1) % vertices.len()]);
                }
            }
            DwgGeometry::LwPolyline { closed, elevation, vertices, bulges } if bulges.iter().all(|bulge| *bulge == 0.0) => {
                for index in 0..vertices.len().saturating_sub(usize::from(!closed)) {
                    let (a, b) = (vertices[index], vertices[(index + 1) % vertices.len()]);
                    builder.line([a[0], a[1], *elevation], [b[0], b[1], *elevation]);
                }
            }
            DwgGeometry::Face3d { corners } => builder.face(if corners[2] == corners[3] { &corners[..3] } else { &corners[..] }),
            DwgGeometry::PolyfaceMesh { vertices, faces } => {
                for face in faces {
                    let corners: Vec<_> = face.iter().filter(|index| **index != 0).filter_map(|index| vertices.get(index.unsigned_abs() as usize - 1).copied()).collect();
                    builder.face(&corners);
                }
            }
            DwgGeometry::Point { .. } | DwgGeometry::Text { .. } | DwgGeometry::Ellipse { .. } | DwgGeometry::LwPolyline { .. } => left_out += 1,
        }
    }
    let mut brep = builder.brep;
    brep.schema = STDIO_SEMIOBREP_DOCUMENT_SCHEMA.into();
    brep.next_label = 1 + [brep.vertices.len(), brep.edges.len(), brep.loops.len(), brep.faces.len()].into_iter().max().unwrap_or(0) as u64;
    (brep, left_out)
}
//#endregion 🔖️Topology

//#region 🔖️Deserializer
pub struct SemioBrepFromDwg;

impl ArtifactDeserializer for SemioBrepFromDwg {
    type From = DwgSnapshot;
    type Into = SemioBrepSnapshot;
    const FROM: Dialect = FROM_DIALECT;
    const INTO: Dialect = INTO_DIALECT;

    async fn deserialize(from: &Self::From) -> Result<Self::Into, store::PackError> {
        let drawing = from.drawing.to_native().map_err(|detail| store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, detail)))?;
        Ok(brep_from_dwg_drawing(&drawing).0)
    }
}
//#endregion 🔖️Deserializer
