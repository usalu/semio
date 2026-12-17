//! 🪚️ Exact single-body box boundary with a flat bore and narrower conical spur.

use semio_framework_3d_brep_construction::primitives::{planar_pcurve, PrimitiveEdge, PrimitiveTrim, SolidPrimitive};
use semio_framework_3d_brep_surface::Surface;
use semio_framework_3d_brep_tolerance::Tol;
use semio_framework_3d_brep_vector::{Pnt3, Vec3, matrix::Frame3};

/// 🪚️ A certified blind bore with an annular floor and coaxial point.
#[derive(Clone, Copy)]
pub struct ForstnerBoundary {
    stock: SolidPrimitive,
    shaft: SolidPrimitive,
    point: SolidPrimitive,
    floor: f64,
    pub volume: f64,
}

impl ForstnerBoundary {
    /// 🎟️ Requires a finite, strictly interior bore and positive remaining web.
    pub fn new(stock: SolidPrimitive, center: [f64;2], radius: f64, spur_radius: f64, floor: f64, tip: f64) -> Option<Self> {
        let SolidPrimitive::Box { origin, width, depth, height }=stock else{return None};stock.validate().ok()?;
        let top=origin.z+height;let tol=Tol::DEFAULT.value();
        let lengths=[center[0]-radius-origin.x,origin.x+width-center[0]-radius,center[1]-radius-origin.y,origin.y+depth-center[1]-radius,top-floor,floor-tip,tip-origin.z,spur_radius,radius-spur_radius];
        if !lengths.into_iter().all(|v|v.is_finite()&&v>tol){return None;}
        let down=Frame3 {origin:Pnt3::new(center[0],center[1],top),x:Vec3::X,y:-Vec3::Y,z:-Vec3::Z};
        let shaft=SolidPrimitive::Cylinder{frame:down,radius,height:top-floor};
        let point=SolidPrimitive::Cone{frame:Frame3{origin:Pnt3::new(center[0],center[1],floor),..down},radius:spur_radius,height:floor-tip};
        shaft.validate().ok()?;point.validate().ok()?;let volume=stock.volume()-shaft.volume()-point.volume();
        (volume.is_finite()&&volume>0.0).then_some(Self{stock,shaft,point,floor,volume})
    }

    /// 📍️ Returns the indexed boundary vertex.
    pub fn vertex(self,index:usize)->Pnt3 {match index{0..=7=>self.stock.vertex(index),8..=9=>self.shaft.vertex(index-8),10..=11=>self.point.vertex(index-10),_=>unreachable!()}}
    /// ➰️ Returns the indexed shared edge.
    pub fn edge(self,index:usize)->PrimitiveEdge {if index<12{return self.stock.edge(index)}if index<15{let mut edge=self.shaft.edge(index-12);edge.vertices=edge.vertices.map(|i|i+8);return edge;}let mut edge=self.point.edge(index-15);edge.vertices=edge.vertices.map(|i|i+10);edge}
    /// 🧱️ Returns the supporting analytic face surface.
    pub fn surface(self,face:usize)->Surface {match face{0..=5=>self.stock.surface(face),6=>self.shaft.surface(0),7=>self.point.surface(0),8=>Surface::Plane{frame:Frame3{origin:Pnt3::new(0.0,0.0,self.floor),..Frame3::WORLD}},_=>unreachable!()}}
    /// 📐️ Returns an oriented trim for a face or inner loop.
    pub fn trim(self,ring:usize,member:usize)->PrimitiveTrim {
        if ring<6{return self.stock.trim(ring,member)}
        if ring==6{let mut t=self.shaft.trim(0,member);t.edge+=12;return t;}
        if ring==7{let mut t=self.point.trim(0,member);t.edge+=15;return t;}
        let (edge,forward,face)=match ring{8=>(13,false,8),9=>(12,true,1),10=>(15,true,8),_=>unreachable!()};let spec=self.edge(edge);let Surface::Plane{frame}=self.surface(face)else{unreachable!()};PrimitiveTrim{edge,forward,curve:planar_pcurve(&spec.curve,frame),range:spec.range}
    }
}
