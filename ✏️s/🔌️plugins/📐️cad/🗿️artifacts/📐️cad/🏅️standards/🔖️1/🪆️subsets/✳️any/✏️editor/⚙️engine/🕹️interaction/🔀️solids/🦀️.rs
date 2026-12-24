//! 🔀️ Solid edits of the commit runner: the cutting planes and half spaces of split and trim ([`super::edits`] runs both), and
//! exploding a solid into its planar faces — every result computed by the framework brep kernel and persisted as exact topology.
//! @see [`super::commit_session`]

use super::{CommitRefusal, RefusalReason};
use super::operands::Element;
use super::results::{derived_results, Replacement};
use super::scene::{cross, dot, sub, unit, CommitScene, OperandKind, Point};
use super::{CommitOutcome, Request};
use semio_framework_3d_brep_engine::{Brep, BrepKernel, GeometryHandle};

/// ✂️ The plane an object cuts with: a plane object's own plane, or the vertical plane through a curve's end points.
pub fn cutting_plane(scene: &CommitScene, id: &str) -> Result<(Point, Point), CommitRefusal> {
    if let Some(component) = scene.component(id) {
        let kind = super::scene::operand_kind(component.object);
        if kind == OperandKind::Curve || component.object.typology == "spatial.shape.surface.plane" {
            return cutting_plane(scene, &component.object.id);
        }
        return match component.element {
            Element::Face => component.normal().filter(|_| component.flat()).map(|normal| (component.points[0], normal)).ok_or_else(|| RefusalReason::NotPlaneSurface.of(id)),
            Element::Edge => {
                let line = component.polyline();
                let (start, end) = line.first().zip(line.last()).ok_or_else(|| RefusalReason::NotACutter.of(id))?;
                let normal = unit(cross(sub(*end, *start), [0.0, 0.0, 1.0])).ok_or(RefusalReason::VerticalCutter)?;
                Ok((*start, normal))
            }
            Element::Vertex => Err(RefusalReason::NotACutter.of(id)),
        };
    }
    if let Some([a, b, _, d]) = scene.plane_corners(id) {
        let normal = unit(cross(sub(b, a), sub(d, a))).ok_or(RefusalReason::DegeneratePlane)?;
        return Ok((a, normal));
    }
    let wire = scene.wire_of(id).ok_or_else(|| RefusalReason::NotACutter.of(id))?;
    let (start, end) = (wire.points[0], wire.points[wire.points.len() - 1]);
    let normal = unit(cross(sub(end, start), [0.0, 0.0, 1.0])).ok_or(RefusalReason::VerticalCutter)?;
    Ok((start, normal))
}

pub fn cutting_planes(scene: &CommitScene, ids: &[String]) -> Result<Vec<(Point, Point)>, CommitRefusal> {
    if ids.is_empty() {
        return Err(RefusalReason::SelectCutter.into());
    }
    ids.iter().map(|id| cutting_plane(scene, id)).collect()
}

/// 📐️ Whether the plane runs through the box `bounds`.
pub fn crosses(bounds: ([f64; 3], [f64; 3]), origin: Point, normal: Point) -> bool {
    let corner = |mask: usize| [if mask & 1 == 0 { bounds.0[0] } else { bounds.1[0] }, if mask & 2 == 0 { bounds.0[1] } else { bounds.1[1] }, if mask & 4 == 0 { bounds.0[2] } else { bounds.1[2] }];
    let distances: Vec<f64> = (0..8).map(|mask| dot(sub(corner(mask), origin), normal)).collect();
    let (low, high) = distances.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(low, high), value| (low.min(*value), high.max(*value)));
    low < -1e-7 && high > 1e-7
}

/// 🧱️ An axis-boxed slab on one side of the plane (`side` is `1.0` along the normal, `-1.0` against it): a six-face box whose face lies exactly in the plane, `reach` wide (twice the diagonal of `bounds` plus the distance to the plane), so intersecting a solid with it keeps that side whatever the solid is built from.
pub fn half_space(kernel: &mut Brep, bounds: ([f64; 3], [f64; 3]), origin: Point, normal: Point, side: f64) -> Result<GeometryHandle, CommitRefusal> {
    let center = [0, 1, 2].map(|i| (bounds.0[i] + bounds.1[i]) / 2.0);
    let apart = sub(center, origin);
    let reach = 2.0 * (0..3).map(|i| (bounds.1[i] - bounds.0[i]).powi(2)).sum::<f64>().sqrt() + dot(apart, apart).sqrt() + 1.0;
    let slab = kernel.box_prim_sync(2.0 * reach, 2.0 * reach, reach).map_err(CommitRefusal::from)?;
    let slab = kernel.translate_sync(&slab, [-reach, -reach, if side < 0.0 { -reach } else { 0.0 }]).map_err(CommitRefusal::from)?;
    let axis = cross([0.0, 0.0, 1.0], normal);
    let sine = dot(axis, axis).sqrt();
    let slab = if sine > 1e-9 {
        kernel.rotate_sync(&slab, axis.map(|component| component / sine), sine.atan2(normal[2])).map_err(CommitRefusal::from)?
    } else if normal[2] < 0.0 {
        kernel.rotate_sync(&slab, [1.0, 0.0, 0.0], std::f64::consts::PI).map_err(CommitRefusal::from)?
    } else {
        slab
    };
    kernel.translate_sync(&slab, origin).map_err(CommitRefusal::from)
}

/// 💥️ Explodes each selected planar-faced solid into one sheet per face.
pub fn explode_solids(request: &Request<'_, impl Fn(&str) -> String>, targets: &[String]) -> Result<Option<CommitOutcome>, CommitRefusal> {
    let scene = request.scene;
    let ids: Vec<&String> = targets.iter().filter(|id| scene.object(id).is_some_and(|object| super::scene::operand_kind(object) == OperandKind::Solid)).collect();
    if ids.is_empty() {
        return Ok(None);
    }
    let mut created = Vec::new();
    for id in &ids {
        let mut kernel = Brep::new();
        let solid = scene.solid_operands(&mut kernel, std::slice::from_ref(*id))?.into_iter().next().ok_or_else(|| RefusalReason::NoKernelSolid.of(id))?;
        let (positions, loops) = kernel.solid_face_loops_sync(&solid).map_err(CommitRefusal::from)?;
        for (outer, holes) in &loops {
            let points: Vec<Point> = outer.iter().map(|index| positions[*index as usize].map(f64::from)).collect();
            let planar = points.len() >= 3 && unit(cross(sub(points[1], points[0]), sub(points[2], points[0]))).is_some_and(|normal| points.iter().all(|point| dot(sub(*point, points[0]), normal).abs() < 1e-5));
            if !holes.is_empty() || !planar {
                return Err(RefusalReason::ExplodeNeedsPlanarFaces.into());
            }
            let mut faces = Brep::new();
            let face = faces.planar_face_from_points(&points).map_err(CommitRefusal::from)?;
            let name = request.name.with_part(u32::try_from(created.len() + 1).unwrap_or(u32::MAX));
            created.extend(derived_results(&mut faces, &[face], request.typology, &name, request.next_id)?);
        }
    }
    let consumed = ids.into_iter().cloned().collect();
    Ok(Some(CommitOutcome::Replace(Replacement::new(created, consumed))))
}
