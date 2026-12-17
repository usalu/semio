//! 🕳️ An aligned box with an interior tapered through opening.
use super::conical_frustum::ConicalFrustum;
use semio_framework_3d_brep_construction::primitives::{planar_pcurve,PrimitiveEdge,PrimitiveTrim,SolidPrimitive};
use semio_framework_3d_brep_surface::Surface;
use semio_framework_3d_brep_tolerance::Tol;
use semio_framework_3d_brep_vector::{Pnt3,matrix::Frame3};

/// 🕳️ A certified conical wall spanning both box faces.
#[derive(Clone,Copy)]
pub struct TaperedThroughBore { stock:SolidPrimitive, cone:ConicalFrustum, pub volume:f64 }
impl TaperedThroughBore {
    /// 🎟️ Requires positive unequal radii, full depth and strict interior clearance.
    pub fn new(stock:SolidPrimitive,center:[f64;2],bottom:f64,top:f64)->Option<Self>{
        let SolidPrimitive::Box{origin,width,depth,height}=stock else{return None};
        stock.validate().ok()?;let tol=Tol::DEFAULT.value();
        if !center.into_iter().chain([bottom,top]).all(f64::is_finite)||center[0]-top<=origin.x+tol||center[0]+top>=origin.x+width-tol||center[1]-top<=origin.y+tol||center[1]+top>=origin.y+depth-tol{return None}
        let cone=ConicalFrustum::new(Frame3{origin:Pnt3::new(center[0],center[1],origin.z),..Frame3::WORLD},[bottom,top],height)?;
        let volume=stock.volume()-cone.volume;(volume.is_finite()&&volume>0.0).then_some(Self{stock,cone,volume})
    }
    pub fn vertex(self,i:usize)->Pnt3{if i<8{self.stock.vertex(i)}else{self.cone.vertex(i-8)}}
    pub fn edge(self,i:usize)->PrimitiveEdge{if i<12{return self.stock.edge(i)}let mut e=self.cone.edge(i-12);e.vertices=e.vertices.map(|v|v+8);e}
    pub fn surface(self,i:usize)->Surface{if i<6{self.stock.surface(i)}else{self.cone.surface(0)}}
    pub fn trim(self,ring:usize,member:usize)->PrimitiveTrim{
        if ring<6{return self.stock.trim(ring,member)}
        if ring==6{let mut t=self.cone.trim(0,member);t.edge+=12;return t}
        let top=ring==8;let edge=12+usize::from(top);let spec=self.edge(edge);
        let Surface::Plane{frame}=self.stock.surface(usize::from(top)) else{unreachable!()};
        PrimitiveTrim{edge,forward:!top,curve:planar_pcurve(&spec.curve,frame),range:spec.range}
    }
}
