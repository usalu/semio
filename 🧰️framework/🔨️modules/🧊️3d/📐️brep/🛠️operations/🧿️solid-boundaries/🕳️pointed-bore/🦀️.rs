//! 🕳️ A rectangular solid with one top-entry cylindrical bore and conical floor.

use semio_framework_3d_brep_construction::primitives::{planar_pcurve, PrimitiveEdge, PrimitiveTrim, SolidPrimitive};
use semio_framework_3d_brep_surface::Surface;
use semio_framework_3d_brep_tolerance::Tol;
use semio_framework_3d_brep_vector::{Pnt3, Vec3, matrix::Frame3};

/// 📐️ A bounded pointed pilot boundary with a shared cylinder and cone rim.
#[derive(Clone, Copy)]
pub struct PointedBore {
    stock: SolidPrimitive,
    shaft: SolidPrimitive,
    point: SolidPrimitive,
    pub volume: f64,
}

impl PointedBore {
    /// 🎟️ Requires a finite interior pilot with an intact web beneath its apex.
    pub fn new(stock: SolidPrimitive, center: [f64; 2], radius: f64, shoulder_z: f64, tip_z: f64) -> Option<Self> {
        let SolidPrimitive::Box { origin, width, depth, height } = stock else { return None };
        stock.validate().ok()?;
        let top = origin.z + height;
        let tolerance = Tol::DEFAULT.value();
        let lengths = [center[0] - radius - origin.x, origin.x + width - center[0] - radius,
            center[1] - radius - origin.y, origin.y + depth - center[1] - radius,
            top - shoulder_z, shoulder_z - tip_z, tip_z - origin.z, radius];
        if !lengths.into_iter().all(|length| length.is_finite() && length > tolerance) { return None; }
        let down = Frame3 { origin: Pnt3::new(center[0], center[1], top), x: Vec3::X, y: -Vec3::Y, z: -Vec3::Z };
        let shaft = SolidPrimitive::Cylinder { frame: down, radius, height: top - shoulder_z };
        let frame = Frame3 { origin: Pnt3::new(center[0], center[1], shoulder_z), ..down };
        let point = SolidPrimitive::Cone { frame, radius, height: shoulder_z - tip_z };
        shaft.validate().ok()?;
        point.validate().ok()?;
        let volume = stock.volume() - shaft.volume() - point.volume();
        (volume.is_finite() && volume > 0.0).then_some(Self { stock, shaft, point, volume })
    }

    pub fn vertex(self, index: usize) -> Pnt3 {
        match index {
            0..=7 => self.stock.vertex(index),
            8..=9 => self.shaft.vertex(index - 8),
            _ => self.point.vertex(0),
        }
    }

    pub fn edge(self, index: usize) -> PrimitiveEdge {
        if index < 12 { return self.stock.edge(index); }
        if index < 15 {
            let mut edge = self.shaft.edge(index - 12);
            edge.vertices = edge.vertices.map(|i| i + 8);
            return edge;
        }
        let mut edge = self.point.edge(1);
        edge.vertices = edge.vertices.map(|i| 10 - i);
        edge
    }

    pub fn surface(self, face: usize) -> Surface {
        match face {
            0..=5 => self.stock.surface(face),
            6 => self.shaft.surface(0),
            _ => self.point.surface(0),
        }
    }

    pub fn trim(self, ring: usize, member: usize) -> PrimitiveTrim {
        if ring < 6 { return self.stock.trim(ring, member); }
        if ring == 6 {
            let mut trim = self.shaft.trim(0, member);
            trim.edge += 12;
            return trim;
        }
        if ring == 7 {
            let mut trim = self.point.trim(0, member);
            trim.edge = if trim.edge == 0 { 13 } else { 15 };
            return trim;
        }
        let edge = 12;
        let spec = self.edge(edge);
        let Surface::Plane { frame } = self.stock.surface(1) else { unreachable!("box top is planar") };
        PrimitiveTrim { edge, forward: true, curve: planar_pcurve(&spec.curve, frame), range: spec.range }
    }
}
