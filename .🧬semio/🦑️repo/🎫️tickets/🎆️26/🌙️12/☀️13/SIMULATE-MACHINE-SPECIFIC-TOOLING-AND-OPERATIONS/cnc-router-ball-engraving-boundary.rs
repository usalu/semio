//! 🌗️ Exact spherical dimple in a certified axis-aligned rectangular stock.
use semio_framework_3d_brep_construction::primitives::{planar_pcurve,PrimitiveEdge,PrimitiveTrim,SolidPrimitive};
use semio_framework_3d_brep_curve::Curve2;
use semio_framework_3d_brep_representation::contract::SphericalCaps;
use semio_framework_3d_brep_surface::Surface;
use semio_framework_3d_brep_tolerance::Tol;
use semio_framework_3d_brep_vector::{Pnt2,Pnt3,Vec2,Vec3,matrix::Frame3};
/// 🪵️ One rectangular solid with a single spherical-cap cavity and intact lower web.
#[derive(Clone,Copy)]
pub struct SphericalDimple {stock:SolidPrimitive,cap:SphericalCaps,pub removed:f64,pub volume:f64}
impl SphericalDimple {
 /// 🎯️ Requires a supported interior mouth, top entry and a genuine blind spherical cap.
 pub fn new(stock:SolidPrimitive,entry:[f64;3],radius:f64,depth:f64)->Option<Self>{
  let SolidPrimitive::Box{origin,width,depth:stock_depth,height}=stock else{return None};stock.validate().ok()?;let tol=Tol::DEFAULT.value();let top=origin.z+height;
  if !entry.into_iter().chain([radius,depth]).all(f64::is_finite)||radius<=tol||depth<=tol||depth>radius||(entry[2]-top).abs()>tol||top-depth-origin.z<=tol{return None}
  let mouth=(depth*(2.0*radius-depth)).sqrt();if !mouth.is_finite()||[entry[0]-mouth-origin.x,origin.x+width-entry[0]-mouth,entry[1]-mouth-origin.y,origin.y+stock_depth-entry[1]-mouth].into_iter().any(|d|!d.is_finite()||d<=tol){return None}
  let frame=Frame3{origin:Pnt3::new(entry[0],entry[1],top-depth+radius),x:Vec3::X,y:-Vec3::Y,z:-Vec3::Z};let cap=SphericalCaps::from_plane(frame,radius,radius-depth,tol)?;
  let removed=std::f64::consts::PI*depth*depth*(radius-depth/3.0);let volume=stock.volume()-removed;
  if !(removed.is_finite()&&volume.is_finite()&&removed>0.0&&volume>0.0&&(cap.volume()-removed).abs()<=1e-12_f64.max(removed*1e-10)){return None}Some(Self{stock,cap,removed,volume})
 }
 pub fn vertex(self,i:usize)->Pnt3{if i<8{self.stock.vertex(i)}else{self.cap.vertex(i-8)}}
 pub fn edge(self,i:usize)->PrimitiveEdge{if i<12{return self.stock.edge(i)}let(curve,range,vertices)=self.cap.edge(i-12);PrimitiveEdge{curve,range,vertices:vertices.map(|v|v+8)}}
 pub fn surface(self,i:usize)->Surface{if i<6{self.stock.surface(i)}else{Surface::Sphere{frame:self.cap.frame(0),radius:self.cap.radius(0)}}}
 pub fn trim(self,ring:usize,member:usize)->PrimitiveTrim{
  if ring<6{return self.stock.trim(ring,member)}
  if ring==7{let spec=self.edge(12);let Surface::Plane{frame}=self.stock.surface(1)else{unreachable!()};return PrimitiveTrim{edge:12,forward:true,curve:planar_pcurve(&spec.curve,frame),range:spec.range}}
  let (a,b,low_pole,_)=self.cap.band(0);let [lower,upper]=if low_pole{[2,0]}else{[0,2]};let turn=std::f64::consts::TAU;let(edge,forward,u,v,du,dv,range)=[(lower,true,0.0,a,1.0,0.0,(0.0,turn)),(1,true,turn,0.0,0.0,1.0,(a,b)),(upper,false,0.0,b,1.0,0.0,(0.0,turn)),(1,false,0.0,0.0,0.0,1.0,(a,b))][member];PrimitiveTrim{edge:edge+12,forward,curve:Curve2::Line{origin:Pnt2::new(u,v),dir:Vec2::new(du,dv)},range}
 }
}
