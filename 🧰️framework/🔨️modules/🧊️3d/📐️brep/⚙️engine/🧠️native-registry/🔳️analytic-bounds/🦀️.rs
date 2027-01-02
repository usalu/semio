//! 🔳️ Original exact axis intervals and funded box construction.

use super::*;
use semio_framework_3d_brep_analysis::{analytic_curve_bounds, nearest_analytic};

/// 🛡️ A one-sided proof tied to its original registry, revisions, and solid identities.
#[derive(Clone, Copy)]
pub struct DisjointSolidProof { owner: usize, identity: usize, shape_revision: u64, live_revision: u64, solids: [SolidId; 2] }

impl DisjointSolidProof {
    /// 🔎️ Rechecks this proof against both current original handles and their owner.
    pub fn is_current(&self, registry: &BrepRegistry, a: &str, b: &str) -> bool {
        self.owner == std::ptr::from_ref(registry) as usize
            && self.identity == registry.identity
            && self.shape_revision == registry.shape_mutation_revision
            && self.live_revision == registry.live_revision
            && registry.disjoint_solid_proof(a, b).is_some_and(|proof| proof.solids == self.solids)
    }
}

fn separated_bounds(a: [Pnt3; 2], b: [Pnt3; 2]) -> bool {
    let [a0, a1] = a.map(|p| [p.x, p.y, p.z]);
    let [b0, b1] = b.map(|p| [p.x, p.y, p.z]);
    if !(0..3).all(|i| [a0[i], a1[i], b0[i], b1[i]].into_iter().all(f64::is_finite)
        && a0[i] <= a1[i] && b0[i] <= b1[i]) { return false; }
    let scale = a0.into_iter().chain(a1).chain(b0).chain(b1).map(f64::abs).fold(1.0, f64::max);
    let margin = Tol::DEFAULT.value() + 64.0 * f64::EPSILON * scale;
    margin.is_finite() && (0..3).any(|i| {
        let gap = (b0[i] - a1[i]).max(a0[i] - b1[i]);
        gap.is_finite() && gap > margin
    })
}

impl BrepRegistry {
    /// 🧭️ Proves strict separation of two distinct live original primitive solids, or returns unknown.
    pub fn disjoint_solid_proof(&self, a: &str, b: &str) -> Option<DisjointSolidProof> {
        let source = |handle: &str| {
            let Entity::Solid(id, Some(SolidProvenance::Primitive(source))) = self.original_query_entity(handle).ok()? else { return None; };
            if !self.body.solids.contains(*id) || !matches!(source.primitive, SolidPrimitive::Box { .. } | SolidPrimitive::Sphere { .. } | SolidPrimitive::Cylinder { .. }) { return None; }
            Some(*id)
        };
        let solids = [source(a)?, source(b)?];
        if solids[0] == solids[1] || !separated_bounds(self.original_axis_bounds(a).ok()??, self.original_axis_bounds(b).ok()??) { return None; }
        Some(DisjointSolidProof { owner: std::ptr::from_ref(self) as usize, identity: self.identity, shape_revision: self.shape_mutation_revision, live_revision: self.live_revision, solids })
    }

    /// 🎟️ Quotes all original lookup paths for the selected analytic bound.
    pub fn analytic_bounds_depth(&self, handle: &str) -> Result<usize, ValueError> {
        let depth = self.tessellation_source_depth_demand(handle)?.max(1);
        match self.original_query_entity(handle)? {
            Entity::Solid(id, Some(_)) => Ok(depth.max(self.body.solids.next_remove_depth_demand(*id)?)),
            Entity::Face(_) => self.planar_face_boundary_depth(handle),
            Entity::Edge(_) => Ok(depth.max(self.original_intersection_curve_depth(handle)?)),
            _ => Ok(depth),
        }
    }

    /// 📦️ Reads exact world extrema of one original finite analytic geometry.
    pub fn original_axis_bounds(&self, handle: &str) -> Result<Option<[Pnt3; 2]>, ValueError> {
        let bounds = |curve: &Curve3, range| analytic_curve_bounds(curve, range).map(|aabb| [pnt(aabb.min), pnt(aabb.max)]);
        Ok(match self.original_query_entity(handle)? {
            Entity::Solid(id, Some(provenance)) if self.body.solids.contains(*id) => match provenance {
                SolidProvenance::Primitive(source) => Some(source.primitive.axis_aligned_bounds()),
                SolidProvenance::MultiBore { stock, .. } => Some(stock.axis_aligned_bounds()),
                SolidProvenance::RoundedBox(source,_) => Some(source.bounds().map(pnt)),
                SolidProvenance::ClippedBox(source) => source.bounds(),
                SolidProvenance::Bore(source) => {
                    let origin = pnt(source.origin);
                    Some([origin, origin + vec3(source.dimensions)])
                }
                SolidProvenance::SphericalShell(shell,_) => Some(nearest_analytic::spherical_shell_bounds(*shell)),
                SolidProvenance::SphericalCaps(caps,_) => Some(nearest_analytic::spherical_caps_bounds(*caps)),
                SolidProvenance::SphericalTorusCut(shape,_) => Some(shape.bounds()),
                SolidProvenance::SphericalCornerBox(shape,_) => Some(shape.bounds()),
                SolidProvenance::Frustum(shape,_) => Some(nearest_analytic::frustum_bounds(shape.frame,shape.radii,shape.height)),
                SolidProvenance::PlanarBoundary(..) | SolidProvenance::Orthogonal(_) | SolidProvenance::PlacedOrthogonal(..) | SolidProvenance::CircularPrism(..) | SolidProvenance::TorusSector(..) | SolidProvenance::Annular(..) => None,
            },
            Entity::Curve(curve, _) => bounds(curve, curve.domain()),
            Entity::Edge(id) => {
                let edge = self.body.edges.get(*id).ok_or_else(|| ValueError::invariant("live bounds edge is missing"))?;
                let curve = self.body.curves3.get(edge.curve).ok_or_else(|| ValueError::invariant("live bounds curve is missing"))?;
                bounds(curve, edge.range)
            }
            Entity::Face(id) => self.conic_face_boundary(*id).and_then(|(curve, _, _)| bounds(curve, curve.domain())),
            Entity::Surface(Surface::Sphere { frame, radius }, _) => {
                let extent = NativeVec3::new(*radius, *radius, *radius);
                Some([frame.origin + -extent, frame.origin + extent])
            }
            Entity::Surface(Surface::Torus { frame, major_radius, minor_radius }, _) =>
                Some(SolidPrimitive::Torus { frame: *frame, major: *major_radius, minor: *minor_radius }.axis_aligned_bounds()),
            _ => None,
        })
    }

    /// 🧱️ Plans a solid covering a bounded analytic source's exact world-axis interval.
    pub fn plan_analytic_bounds(&mut self, handle: &str) -> Result<SolidPublication, ValueError> {
        let [min, max] = self.original_axis_bounds(handle)?.ok_or_else(|| ValueError::literal(
            ValueRefusalKind::UnsupportedOwner, "original Bounding Box requires finite analytic geometry",
        ))?;
        let span = max - min;
        if [span.x, span.y, span.z].into_iter().any(|axis| !axis.is_finite() || axis <= Tol::DEFAULT.value()) {
            return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "bounding box has a collapsed or nonfinite extent"));
        }
        self.plan_solid_primitive(SolidPrimitive::Box { origin: min, width: span.x, depth: span.y, height: span.z })
    }
}

#[cfg(test)]
mod disjoint_tests {
    use super::*;

    #[test]
    fn bounds_table_is_one_sided() {
        for row in include_str!("disjoint-bounds.csv").lines().skip(1) {
            let columns: Vec<_> = row.split(',').collect();
            let values: Vec<f64> = columns[1..13].iter().map(|value| value.parse().unwrap()).collect();
            let point = |i| Pnt3::new(values[i], values[i + 1], values[i + 2]);
            assert_eq!(separated_bounds([point(0), point(3)], [point(6), point(9)]), columns[13] == "true", "{}", columns[0]);
        }
    }
}
