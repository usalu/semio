//! 🔩️ Process3D screw and nail exterior boundaries built on framework topology primitives.
use semio_framework_3d_brep_construction::{euler::{add_face,add_shell,add_solid,make_edge,make_vertex},primitives::{PrimitiveEdge,PrimitiveTrim,SolidPrimitive}};
use semio_framework_3d_brep_curve::Curve2;
use semio_framework_3d_brep_representation::{arena::{ArenaId,FaceId},topology::{Body,history::OpRecorder,make_loop}};
use semio_framework_3d_brep_solid_boundaries::conical_frustum::ConicalFrustum;
use semio_framework_3d_brep_tolerance::Tol;
use semio_framework_3d_brep_vector::{Pnt2,Pnt3,Vec2,Vec3,matrix::Frame3};

/// 🧱️ Builds a private closed screw exterior without coincident-surface Boolean fusion.
pub fn build_screw_outer(radius:f64,tip:f64,shaft:f64,head_radius:f64,head:f64)->Option<Body>{
 let tolerance=Tol::DEFAULT.value();
 if ![radius,tip,shaft,head_radius,head].into_iter().all(f64::is_finite)||radius<=tolerance||tip<=tolerance||shaft<=tolerance||head<=tolerance||head_radius-radius<=tolerance{return None}
 let up=Frame3::WORLD;
 let down=Frame3{origin:Pnt3::new(0.0,0.0,tip),x:Vec3::X,y:-Vec3::Y,z:-Vec3::Z};
 let cone=SolidPrimitive::Cone{frame:down,radius,height:tip};
 let cylinder=SolidPrimitive::Cylinder{frame:Frame3{origin:Pnt3::new(0.0,0.0,tip),..up},radius,height:shaft};
 let frustum=ConicalFrustum::new(Frame3{origin:Pnt3::new(0.0,0.0,tip+shaft),..up},[radius,head_radius],head)?;
 cone.validate().ok()?;cylinder.validate().ok()?;
 let points=[cone.vertex(0),cylinder.vertex(0),cylinder.vertex(1),frustum.vertex(1)];
 let remap=|mut edge:PrimitiveEdge,vertices:[usize;2]|{edge.vertices=vertices;edge};
 let specs=[remap(cylinder.edge(0),[1,1]),remap(cylinder.edge(1),[2,2]),remap(frustum.edge(1),[3,3]),remap(cone.edge(1),[1,0]),remap(cylinder.edge(2),[1,2]),remap(frustum.edge(2),[2,3])];
 let trim=|face:usize,member:usize|->PrimitiveTrim{
  if face==0{
   let mut t=cone.trim(0,member);
   if t.edge==0 {t.edge=0;t.forward=!t.forward;t.curve=Curve2::Line{origin:Pnt2::new(0.0,tip),dir:Vec2::new(1.0,0.0)};}
   else {t.edge=3;}return t;
  }
  if face==1{let mut t=cylinder.trim(0,member);t.edge=[0,1,4][t.edge];return t}
  let mut t=frustum.trim(if face==2{0}else{2},member);
  t.edge=[1,2,5][t.edge];t
 };
 let mut body=Body::new();let mut rec=OpRecorder::new();
 let vertices:Vec<_>=points.into_iter().map(|p|make_vertex(&mut body,p,Tol::DEFAULT,&mut rec)).collect();
 let edges:Vec<_>=specs.into_iter().map(|e|{let curve=body.curves3.insert(e.curve);make_edge(&mut body,curve,e.range,vertices[e.vertices[0]],vertices[e.vertices[1]],Tol::DEFAULT,&mut rec)}).collect();
 let surfaces=[cone.surface(0),cylinder.surface(0),frustum.surface(0),frustum.surface(2)];
 let mut faces=Vec::new();
 for (face,size) in [3usize,4,4,1].into_iter().enumerate(){
  let trims:Vec<_>=(0..size).map(|m|trim(face,m)).collect();
  let members:Vec<_>=trims.iter().map(|t|(edges[t.edge],t.forward)).collect();
  let ring=make_loop(&mut body,FaceId::from_raw(0,0),&members);
  for (coedge,t) in body.loop_coedges(ring).into_iter().zip(trims){let curve=body.curves2.insert(t.curve);let c=body.coedges.get_mut(coedge)?;c.pcurve=Some(curve);c.prange=t.range;}
  let surface=body.surfaces.insert(surfaces[face].clone());
  let id=add_face(&mut body,surface,Some(ring),vec![],false,Tol::DEFAULT,&mut rec);body.loops.get_mut(ring)?.face=id;faces.push(id);
 }
 let shell=add_shell(&mut body,faces,&mut rec);add_solid(&mut body,shell,vec![],&mut rec);Some(body)
}


/// 🔨️ Builds an ideal nail with a conical point and an exact flat-headed annular shoulder.
pub fn build_nail_outer(radius:f64,tip:f64,shaft:f64,head_radius:f64,head:f64)->Option<Body>{
 use semio_framework_3d_brep_construction::primitives::planar_pcurve;
 use semio_framework_3d_brep_surface::Surface;
 let tolerance=Tol::DEFAULT.value();
 if ![radius,tip,shaft,head_radius,head].into_iter().all(f64::is_finite)||radius<=tolerance||tip<=tolerance||shaft<=tolerance||head<=tolerance||head_radius-radius<=tolerance{return None}
 let up=Frame3::WORLD;let down=Frame3{origin:Pnt3::new(0.0,0.0,tip),x:Vec3::X,y:-Vec3::Y,z:-Vec3::Z};
 let cone=SolidPrimitive::Cone{frame:down,radius,height:tip};
 let cylinder=SolidPrimitive::Cylinder{frame:Frame3{origin:Pnt3::new(0.0,0.0,tip),..up},radius,height:shaft};
 let cap=SolidPrimitive::Cylinder{frame:Frame3{origin:Pnt3::new(0.0,0.0,tip+shaft),..up},radius:head_radius,height:head};
 cone.validate().ok()?;cylinder.validate().ok()?;cap.validate().ok()?;
 let points=[cone.vertex(0),cylinder.vertex(0),cylinder.vertex(1),cap.vertex(0),cap.vertex(1)];
 let remap=|mut edge:PrimitiveEdge,vertices:[usize;2]|{edge.vertices=vertices;edge};
 let specs=[remap(cylinder.edge(0),[1,1]),remap(cylinder.edge(1),[2,2]),remap(cap.edge(0),[3,3]),remap(cap.edge(1),[4,4]),remap(cone.edge(1),[1,0]),remap(cylinder.edge(2),[1,2]),remap(cap.edge(2),[3,4])];
 let trim=|ring:usize,member:usize|->PrimitiveTrim{
  if ring==0 {let mut t=cone.trim(0,member);if t.edge==0{t.edge=0;t.forward=!t.forward;t.curve=Curve2::Line{origin:Pnt2::new(0.0,tip),dir:Vec2::new(1.0,0.0)};}else{t.edge=4;}return t}
  if ring==1{let mut t=cylinder.trim(0,member);t.edge=[0,1,5][t.edge];return t}
  if ring==2{let mut t=cap.trim(0,member);t.edge=[2,3,6][t.edge];return t}
  if ring==3{let mut t=cap.trim(1,member);t.edge=2;return t}
  if ring==4{let mut t=cap.trim(2,member);t.edge=3;return t}
  let Surface::Plane{frame}=cap.surface(1) else{unreachable!()};
  let edge=1;let spec=cylinder.edge(1);PrimitiveTrim{edge,forward:true,curve:planar_pcurve(&spec.curve,frame),range:spec.range}
 };
 let mut body=Body::new();let mut rec=OpRecorder::new();
 let vertices:Vec<_>=points.into_iter().map(|p|make_vertex(&mut body,p,Tol::DEFAULT,&mut rec)).collect();
 let edges:Vec<_>=specs.into_iter().map(|e|{let curve=body.curves3.insert(e.curve);make_edge(&mut body,curve,e.range,vertices[e.vertices[0]],vertices[e.vertices[1]],Tol::DEFAULT,&mut rec)}).collect();
 let mut rings=Vec::new();
 for (ring,size) in [3usize,4,4,1,1,1].into_iter().enumerate(){
  let trims:Vec<_>=(0..size).map(|m|trim(ring,m)).collect();
  let members:Vec<_>=trims.iter().map(|t|(edges[t.edge],t.forward)).collect();
  let id=make_loop(&mut body,FaceId::from_raw(0,0),&members);
  for (coedge,t) in body.loop_coedges(id).into_iter().zip(trims){let curve=body.curves2.insert(t.curve);let c=body.coedges.get_mut(coedge)?;c.pcurve=Some(curve);c.prange=t.range;}
  rings.push(id);
 }
 let surfaces=[cone.surface(0),cylinder.surface(0),cap.surface(0),cap.surface(1),cap.surface(2)];
 let mut faces=Vec::new();
 for face in 0..5{let surface=body.surfaces.insert(surfaces[face].clone());let inner=if face==3{vec![rings[5]]}else{vec![]};let id=add_face(&mut body,surface,Some(rings[face]),inner,false,Tol::DEFAULT,&mut rec);body.loops.get_mut(rings[face])?.face=id;if face==3{body.loops.get_mut(rings[5])?.face=id}faces.push(id);}
 let shell=add_shell(&mut body,faces,&mut rec);add_solid(&mut body,shell,vec![],&mut rec);Some(body)
}
