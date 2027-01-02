//! 🕳️ Exact boundaries for bounded, disjoint through-bores in rectangular stock.
use super::{BoreBoundary, ValueError, unsupported};
use semio_framework_3d_brep_construction::primitives::{PrimitiveEdge, PrimitiveTrim, SolidPrimitive};
use semio_framework_3d_brep_representation::contract::BorePreviewSource;
use semio_framework_3d_brep_surface::Surface;
use semio_framework_3d_brep_tolerance::Tol;
use semio_framework_3d_brep_vector::Pnt3;

/// 🔢️ Bounds certification work and topology size.
pub const MAX_THROUGH_BORES: usize = 64;
/// 🕳️ Ordered, pairwise-disjoint through-bore boundaries in rectangular stock.
pub struct MultiBoreBoundary { stock: SolidPrimitive, profiles: [([f64; 2], f64); MAX_THROUGH_BORES], count: usize, volume: f64, rings: [usize; 6 + 3 * MAX_THROUGH_BORES] }
impl MultiBoreBoundary {
    /// 🧭️ Certifies full-depth, axis-parallel cylindrical tools in their supplied order.
    pub fn new(stock: SolidPrimitive, tools: &[SolidPrimitive]) -> Result<Self, ValueError> {
        if tools.is_empty() || tools.len() > MAX_THROUGH_BORES { return Err(unsupported()); }
        let mut profiles = [([0., 0.], 0.); MAX_THROUGH_BORES];
        for (index, &tool) in tools.iter().enumerate() {
            tool.validate().map_err(|_| unsupported())?;
            let source = BoreBoundary::new(stock, tool)?.preview_source(0);
            if !source.is_open(false) || !source.is_open(true) { return Err(unsupported()); }
            profiles[index] = (source.center, source.radius);
        }
        Self::from_profiles(stock, &profiles[..tools.len()])
    }
    /// ⭕️ Certifies profiles spanning the entire height of the stock.
    pub fn from_profiles(stock: SolidPrimitive, profiles: &[([f64; 2], f64)]) -> Result<Self, ValueError> {
        if profiles.is_empty() || profiles.len() > MAX_THROUGH_BORES { return Err(unsupported()); }
        let tol = Tol::DEFAULT.value();
        let mut removed = 0.0;
        for (i, &(center, radius)) in profiles.iter().enumerate() {
            let source = BoreBoundary::from_profile(stock, center, radius)?.preview_source(0);
            for &(other, other_radius) in &profiles[..i] {
                let distance = (center[0] - other[0]).hypot(center[1] - other[1]);
                let clearance = distance - radius - other_radius;
                if !clearance.is_finite() || clearance <= tol { return Err(unsupported()); }
            }
            removed += std::f64::consts::PI * radius * radius * source.dimensions[2];
        }
        let volume = stock.volume() - removed;
        if !volume.is_finite() || volume <= 0.0 { return Err(unsupported()); }
        let mut stored = [([0., 0.], 0.); MAX_THROUGH_BORES];
        stored[..profiles.len()].copy_from_slice(profiles);
        let mut rings = [1; 6 + 3 * MAX_THROUGH_BORES];
        rings[..6 + profiles.len()].fill(4);
        Ok(Self { stock, profiles: stored, count: profiles.len(), volume, rings })
    }
    fn bore(&self, index: usize) -> BoreBoundary {
        assert!(index < self.count);
        let (center, radius) = self.profiles[index];
        BoreBoundary::from_profile(self.stock, center, radius).expect("certified bore profile")
    }
    /// 🔢️ Number of circular through-bores.
    pub fn bore_count(&self) -> usize { self.count }
    /// 🪢️ Ring sizes in stock, walls, lower cap, upper cap order.
    pub fn ring_sizes(&self) -> &[usize] { &self.rings[..6 + 3 * self.count] }
    /// 💾️ Heap capacity held by the ordered bore boundaries.
    pub fn retained_bytes(&self) -> usize { 0 }
    /// 📦️ Original rectangular stock.
    pub fn stock(&self) -> SolidPrimitive { self.stock }
    /// ⚖️ Analytic volume in floating-point arithmetic.
    pub fn volume(&self) -> f64 { self.volume }
    /// 🧾️ Ordered bore geometry; its volume is that of the corresponding single-bore stock.
    pub fn bore_source(&self, index: usize, first_label: u64) -> BorePreviewSource { self.bore(index).preview_source(first_label) }
    /// 📍️ Stock vertices precede two vertices per bore.
    pub fn vertex(&self, index: usize) -> Pnt3 {
        if index < 8 { self.stock.vertex(index) } else { self.bore((index - 8) / 2).vertex(8 + (index - 8) % 2) }
    }
    /// 🧵️ Stock edges precede three analytic edges per bore.
    pub fn edge(&self, index: usize) -> PrimitiveEdge {
        if index < 12 { return self.stock.edge(index); }
        let bore = (index - 12) / 3;
        let mut edge = self.bore(bore).edge(12 + (index - 12) % 3);
        edge.vertices = edge.vertices.map(|vertex| vertex + 2 * bore);
        edge
    }
    /// 🧱️ Six stock planes precede one cylindrical wall per bore.
    pub fn surface(&self, face: usize) -> Surface {
        if face < 6 { self.stock.surface(face) } else { self.bore(face - 6).surface(6) }
    }
    /// 🪡️ Six stock rings precede all wall, bottom and then top rings.
    pub fn trim(&self, ring: usize, member: usize) -> PrimitiveTrim {
        if ring < 6 { return self.stock.trim(ring, member); }
        let n = self.count;
        let offset = ring - 6;
        let bore = offset % n;
        let mut trim = self.bore(bore).trim(6 + offset / n, member);
        trim.edge += 3 * bore;
        trim
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use semio_framework_3d_brep_curve::Curve3;
    use semio_framework_3d_brep_vector::{Vec3, matrix::Frame3};

    #[test]
    fn vectors_and_analytic_topology() {
        let vectors: serde_json::Value = serde_json::from_str(include_str!("cases.json")).unwrap();
        for case in vectors.as_array().unwrap() {
            let d = case["dimensions"].as_array().unwrap();
            let stock = SolidPrimitive::axis_box(d[0].as_f64().unwrap(), d[1].as_f64().unwrap(), d[2].as_f64().unwrap());
            let profiles: Vec<_> = case["profiles"].as_array().unwrap().iter().map(|p| ([p[0].as_f64().unwrap(), p[1].as_f64().unwrap()], p[2].as_f64().unwrap())).collect();
            let result = MultiBoreBoundary::from_profiles(stock, &profiles);
            if !case["accepted"].as_bool().unwrap() { assert!(result.is_err(), "{}", case["id"]); continue; }
            let boundary = result.unwrap();
            let expected = case["volume"].as_f64().unwrap();
            assert!((boundary.volume() - expected).abs() < 1e-10, "{}", case["id"]);
            assert_eq!(boundary.bore_count(), profiles.len());
            assert_eq!(boundary.retained_bytes(), 0);
            let n = profiles.len();
            for i in 0..n {
                assert!(matches!(boundary.surface(6 + i), Surface::Cylinder { .. }));
                for j in 0..2 {
                    let edge = boundary.edge(12 + 3 * i + j);
                    assert!(matches!(edge.curve, Curve3::Circle { .. }));
                    assert_eq!(edge.vertices, [8 + 2 * i + j, 8 + 2 * i + j]);
                    assert_eq!(boundary.trim(6 + n * (j + 1) + i, 0).edge, 12 + 3 * i + j);
                }
            }
        }
    }

    #[test]
    fn tools_require_finite_parallel_through_spans_and_bounded_count() {
        let stock = SolidPrimitive::axis_box(10., 10., 4.);
        let cylinder = |origin, z, height| SolidPrimitive::Cylinder { frame: Frame3::from_normal(origin, z).unwrap(), radius: 1., height };
        let through = cylinder(Pnt3::new(3., 3., -1.), Vec3::Z, 6.);
        let reversed = cylinder(Pnt3::new(7., 7., 5.), -Vec3::Z, 6.);
        assert!(MultiBoreBoundary::new(stock, &[through, reversed]).is_ok());
        assert!(MultiBoreBoundary::new(stock, &[cylinder(Pnt3::new(3., 3., 0.), Vec3::Z, 2.)]).is_err());
        assert!(MultiBoreBoundary::new(stock, &[cylinder(Pnt3::new(3., 3., -1.), Vec3::X, 6.)]).is_err());
        assert!(MultiBoreBoundary::from_profiles(stock, &[]).is_err());
        assert!(MultiBoreBoundary::from_profiles(stock, &vec![([3., 3.], 1.); MAX_THROUGH_BORES + 1]).is_err());
        assert!(MultiBoreBoundary::from_profiles(stock, &[([f64::NAN, 3.], 1.)]).is_err());
        assert!(MultiBoreBoundary::from_profiles(stock, &[([3., 3.], f64::INFINITY)]).is_err());
    }
}
