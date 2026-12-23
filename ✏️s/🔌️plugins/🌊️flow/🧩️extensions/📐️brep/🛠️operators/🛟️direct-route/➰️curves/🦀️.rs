//! ➰️ Stepped plans behind the curve, surface, intersection, evaluation and convex hull operators. Keys: Interpolate, Approximate, Polyline, Helix, NurbsGrid, Coons, ConvexHull, CurveCurve, CurveSurface, SurfaceSurface, Point, Tangent, Domain, Curvature, SurfacePoint, SurfaceNormal, CurveClosestParameter, SurfaceClosestUv.

use super::super::staged::Plan;

/// 🗺️ The stepped plan of `operation`; without one it runs as one announced kernel call.
pub(super) fn plan(_operation: &str) -> Option<Plan> {
    None
}
