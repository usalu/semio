//! 📤️ `s.stdio.semio/v1/brep` → `dwg` (ac1024) — the exact wireframe: straight edges become `LINE`, circular edges
//! `CIRCLE` or `ARC` in the plane of their axis, NURBS edges `SPLINE`, and planar faces with three or four straight
//! sides `3DFACE`. DWG has no open surface record here, so every other face, and every elliptical edge (the B-rep
//! ellipse states no major axis direction), is counted by [`brep_dwg_losses`].

use semio_s_artifact_stdio_semio_brep::schema::snapshot::{BrepCurve, BrepFace, BrepSurface, SemioBrepSnapshot};
use semio_s_artifact_stdio_semio_base::schema::geometry::SemioPoint3;
use {semio_plugin::ArtifactSerializer,semio_framework_artifact_reference::Dialect,semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};
use semio_s_artifact_stdio_dwg_geometry::standards::v_ac1024::subsets::any::schema::geometry::{object_axes, DwgColor, DwgDrawing, DwgEntity, DwgGeometry};
use semio_s_artifact_stdio_dwg_snapshot::standards::v_ac1024::subsets::any::schema::snapshot::DwgSnapshot;

const FROM_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.semio", standard: StandardId("v1"), subset: SubsetId("brep") };
const INTO_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.dwg", standard: StandardId("ac1024"), subset: SubsetId::ANY };

//#region 🔖️Frame
fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
//#endregion 🔖️Frame

//#region 🔖️Wireframe
fn triple(point: SemioPoint3) -> [f64; 3] {
    [point.x, point.y, point.z]
}

fn corners(brep: &SemioBrepSnapshot, face: &BrepFace) -> Option<[[f64; 3]; 4]> {
    if !matches!(face.surface, BrepSurface::Plane { .. }) || !face.inner_loops.is_empty() {
        return None;
    }
    let outer = brep.loops.iter().find(|candidate| candidate.id == face.outer_loop)?;
    let points = outer
        .edges
        .iter()
        .map(|used| {
            let edge = brep.edges.iter().find(|edge| edge.id == used.edge).filter(|edge| matches!(edge.curve, BrepCurve::Line { .. }))?;
            let start = if used.orientation { &edge.start_vertex } else { &edge.end_vertex };
            brep.vertices.iter().find(|vertex| &vertex.id == start).map(|vertex| triple(vertex.point))
        })
        .collect::<Option<Vec<_>>>()?;
    match points[..] {
        [a, b, c] => Some([a, b, c, c]),
        [a, b, c, d] => Some([a, b, c, d]),
        _ => None,
    }
}

/// 🩹️ How many elliptical edges and how many faces the DWG wireframe cannot hold.
pub fn brep_dwg_losses(brep: &SemioBrepSnapshot) -> (usize, usize) {
    (brep.edges.iter().filter(|edge| matches!(edge.curve, BrepCurve::Ellipse { .. })).count(), brep.faces.iter().filter(|face| corners(brep, face).is_none()).count())
}

/// 🕸️ The DWG wireframe of `brep`.
pub fn brep_to_dwg_drawing(brep: &SemioBrepSnapshot) -> Result<DwgDrawing, String> {
    let point = |id: &str| brep.vertices.iter().find(|vertex| vertex.id == id).map(|vertex| triple(vertex.point)).ok_or_else(|| format!("semio/brep→dwg: edge names the unknown vertex {id:?}"));
    let mut drawing = DwgDrawing::default();
    let layer = drawing.ensure_layer("0");
    for edge in &brep.edges {
        let (start, end) = (point(&edge.start_vertex)?, point(&edge.end_vertex)?);
        let geometry = match &edge.curve {
            BrepCurve::Line { .. } => DwgGeometry::Line { start, end },
            BrepCurve::Circle { center, axis, radius } => {
                let [x, y, normal] = object_axes(triple(*axis));
                let center = triple(*center);
                let local = [dot(center, x), dot(center, y), dot(center, normal)];
                if edge.start_vertex == edge.end_vertex {
                    DwgGeometry::Circle { center: local, radius: *radius, normal }
                } else {
                    let angle = |at: [f64; 3]| {
                        let offset = [at[0] - center[0], at[1] - center[1], at[2] - center[2]];
                        dot(offset, y).atan2(dot(offset, x)).rem_euclid(std::f64::consts::TAU)
                    };
                    DwgGeometry::Arc { center: local, radius: *radius, start_angle: angle(start), end_angle: angle(end), normal }
                }
            }
            BrepCurve::Nurbs { control_points, weights, degree, knots } => DwgGeometry::Spline { degree: *degree, control_points: control_points.iter().copied().map(triple).collect(), knots: knots.clone(), weights: weights.clone() },
            BrepCurve::Ellipse { .. } => continue,
        };
        drawing.entities.push(DwgEntity { layer, color: DwgColor::ByLayer, geometry });
    }
    drawing.entities.extend(brep.faces.iter().filter_map(|face| corners(brep, face)).map(|corners| DwgEntity { layer, color: DwgColor::ByLayer, geometry: DwgGeometry::Face3d { corners } }));
    Ok(drawing)
}
//#endregion 🔖️Wireframe

//#region 🔖️Serializer
pub struct SemioBrepToDwg;

impl ArtifactSerializer for SemioBrepToDwg {
    type From = SemioBrepSnapshot;
    type Into = DwgSnapshot;
    const FROM: Dialect = FROM_DIALECT;
    const INTO: Dialect = INTO_DIALECT;

    async fn serialize(from: &Self::From) -> Result<Self::Into, store::PackError> {
        brep_to_dwg_drawing(from).and_then(|drawing| DwgSnapshot::from_drawing(&drawing)).map_err(|detail| store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, detail)))
    }
}
//#endregion 🔖️Serializer
