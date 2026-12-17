//! 🕳️ Exact rectangular stock with a through-bore and one coaxial conical mouth.

use semio_framework_3d_brep_solid_boundaries::conical_frustum::ConicalFrustum;
use semio_framework_3d_brep_construction::primitives::{planar_pcurve, PrimitiveEdge, PrimitiveTrim, SolidPrimitive};
use semio_framework_3d_brep_surface::Surface;
use semio_framework_3d_brep_tolerance::Tol;
use semio_framework_3d_brep_vector::{Pnt3, matrix::Frame3};

/// 🕳️ Bounded exact topology of a concentric countersink in rectangular stock.
#[derive(Clone, Copy)]
pub struct CountersunkBore {
    stock: SolidPrimitive,
    cylinder: SolidPrimitive,
    cone: ConicalFrustum,
    pub volume: f64,
}

impl CountersunkBore {
    /// 🎟️ Admits a finite, strictly interior through-bore and conical mouth.
    pub fn new(stock: SolidPrimitive, center: [f64; 2], bore: f64, top: f64, depth: f64) -> Option<Self> {
        let SolidPrimitive::Box { origin, width, depth: width_y, height } = stock else { return None };
        stock.validate().ok()?;
        let tol = Tol::DEFAULT.value();
        if !center.into_iter().chain([bore, top, depth]).all(f64::is_finite) || bore <= tol || depth <= tol || depth >= height - tol
            || center[0] - top <= origin.x + tol || center[0] + top >= origin.x + width - tol
            || center[1] - top <= origin.y + tol || center[1] + top >= origin.y + width_y - tol { return None; }
        let frame = Frame3 { origin: Pnt3::new(center[0], center[1], origin.z), ..Frame3::WORLD };
        let cylinder = SolidPrimitive::Cylinder { frame, radius: bore, height: height - depth };
        let cone_frame = Frame3 { origin: Pnt3::new(center[0], center[1], origin.z + height - depth), ..Frame3::WORLD };
        let cone = ConicalFrustum::new(cone_frame, [bore, top], depth)?;
        let volume = stock.volume() - cylinder.volume() - cone.volume;
        if !volume.is_finite() || volume <= 0.0 { return None; }
        Some(Self { stock, cylinder, cone, volume })
    }

    pub fn vertex(self, index: usize) -> Pnt3 {
        match index { 0..=7 => self.stock.vertex(index), 8..=9 => self.cylinder.vertex(index - 8), _ => self.cone.vertex(1) }
    }

    pub fn edge(self, index: usize) -> PrimitiveEdge {
        if index < 12 { return self.stock.edge(index); }
        if index < 15 { let mut edge = self.cylinder.edge(index - 12); edge.vertices = edge.vertices.map(|i| i + 8); return edge; }
        let mut edge = self.cone.edge(if index == 15 { 1 } else { 2 });
        edge.vertices = edge.vertices.map(|i| i + 9);
        edge
    }

    pub fn surface(self, face: usize) -> Surface {
        match face { 0..=5 => self.stock.surface(face), 6 => self.cylinder.surface(0), _ => self.cone.surface(0) }
    }

    pub fn trim(self, ring: usize, member: usize) -> PrimitiveTrim {
        if ring < 6 { return self.stock.trim(ring, member); }
        if ring == 6 { let mut trim = self.cylinder.trim(0, member); trim.edge += 12; return trim; }
        if ring == 7 {
            let mut trim = self.cone.trim(0, member);
            trim.edge = match trim.edge { 0 => 13, 1 => 15, _ => 16 };
            return trim;
        }
        let top = ring == 9;
        let edge = if top { 15 } else { 12 };
        let spec = self.edge(edge);
        let Surface::Plane { frame } = self.stock.surface(usize::from(top)) else { unreachable!() };
        PrimitiveTrim { edge, forward: !top, curve: planar_pcurve(&spec.curve, frame), range: spec.range }
    }
}
