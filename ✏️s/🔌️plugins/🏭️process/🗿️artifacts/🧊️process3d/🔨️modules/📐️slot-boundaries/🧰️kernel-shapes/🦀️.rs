//! 🧰️ Process3D-owned kernel shapes composed on the public Brep surface.
#[path = "🪓️lumps/🦀️.rs"]
pub mod lumps;
#[path = "🕳️countersunk-bore/🦀️.rs"]
pub mod countersunk_bore;
#[path = "🕳️pointed-bore/🦀️.rs"]
pub mod pointed_bore;
#[path = "🔩️fasteners/🦀️.rs"]
pub mod fasteners;
#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;

use lumps::split_into_lumps;
use countersunk_bore::CountersunkBore;
use pointed_bore::PointedBore;
use semio_framework_3d_brep_construction::{primitives::make_cylinder,transform::transform_solid_in_place};
use semio_framework_3d_brep_vector::matrix::Affine3;
use semio_framework_3d_brep_solid_boundaries::conical_frustum::ConicalFrustum;
use semio_framework_3d_brep_boolean_certified::BoreBoundary;
use semio_framework_3d_brep_solid_topology::certify_bore_stock;
use semio_framework_3d_brep_construction::{euler::{add_face,add_shell,add_solid,make_edge,make_vertex},primitives::make_planar_face_from_wire};
use semio_framework_3d_brep_curve::Curve3;
use semio_framework_3d_brep_engine::{Brep,BrepError,GeometryHandle,SolidPrimitive};
use semio_framework_3d_brep_queries::mass_properties::solid_volume;
use semio_framework_3d_brep_representation::{arena::{ArenaId,FaceId},topology::{history::OpRecorder,make_loop,Body,EntityRef,Wire}};
use semio_framework_3d_brep_surface::Surface;
use semio_framework_3d_brep_sweep::extrude_face;
use semio_framework_3d_brep_tolerance::Tol;
use semio_framework_3d_brep_validation::validate_body;
use semio_framework_3d_brep_vector::{matrix::Frame3,Pnt3,Vec3};

/// 🎚️ Linear resolution shared by process admission and exact kernel publication.
pub fn annular_drill_tolerance()->f64{Tol::DEFAULT.value()}

fn exact_box(brep:&Brep,input:&GeometryHandle)->Option<SolidPrimitive>{
 let stock@SolidPrimitive::Box{..}=brep.live_solid_primitive(input.as_str())?else{return None};
 let body=brep.representation();
 let solid=body.solids.get(brep.geometry_solid(input).ok()?)?;
 let shell=body.shells.get(solid.outer)?;
 shell.faces.iter().all(|face|body.faces.get(*face).and_then(|face|body.surfaces.get(face.surface)).is_some_and(|surface|matches!(surface,Surface::Plane{..}))).then_some(stock)
}

/// 🎟️ Admits the bounded convex profile used by both preview and exact prism construction.
pub fn convex_prism_outline_admitted(outline:&[[f64;2]],levels:[f64;2])->bool{
 let tolerance=Tol::DEFAULT.value();
 let height=levels[1]-levels[0];
 if !(3..=64).contains(&outline.len())||!outline.iter().flatten().chain(levels.iter()).all(|v|v.is_finite())||!height.is_finite()||height<=tolerance{return false}
 let mut normal_z=0.0;
 for i in 0..outline.len(){
  let a=outline[i];
  let b=outline[(i+1)%outline.len()];
  normal_z+=(a[0]-b[0])*(a[1]+b[1]);
  let dx=b[0]-a[0];
  let dy=b[1]-a[1];
  let length=dx.hypot(dy);
  if !length.is_finite()||length<=tolerance{return false}
  for (j,point) in outline.iter().enumerate(){
   if j==i||j==(i+1)%outline.len(){continue}
   let cross=dx*(point[1]-a[1])-dy*(point[0]-a[0]);
   if !cross.is_finite()||cross<=tolerance*length{return false}
  }
 }
 let normal=Vec3::new(0.0,0.0,normal_z);
 normal_z.is_finite()&&normal_z>0.0&&normal.norm().is_finite()&&normal.normalized().is_some()
}

fn profile_prism(points:&[Pnt3],edge:impl Fn(usize,usize)->(Curve3,(f64,f64),bool),normal:Vec3,distance:f64)->Result<Body,BrepError>{
 let (mut body,mut rec)=(Body::new(),OpRecorder::new());
 let vertices:Vec<_>=points.iter().map(|point|make_vertex(&mut body,*point,Tol::DEFAULT,&mut rec)).collect();
 let mut members=Vec::with_capacity(points.len());
 for index in 0..points.len(){
  let next=(index+1)%points.len();
  let (curve,range,forward)=edge(index,next);
  let (from,to)=if forward{(vertices[index],vertices[next])}else{(vertices[next],vertices[index])};
  let curve=body.curves3.insert(curve);
  members.push((make_edge(&mut body,curve,range,from,to,Tol::DEFAULT,&mut rec),forward));
 }
 let wire=Wire{members,vertices,closed:true};
 let face=make_planar_face_from_wire(&mut body,&wire,points[0],normal,&mut rec).map_err(failed)?;
 extrude_face(&mut body,face,normal,distance,&mut rec).map_err(failed)?;
 Ok(body)
}

fn failed(error:impl std::fmt::Debug)->BrepError{BrepError::Operation(format!("{error:?}"))}

fn certified(brep:&mut Brep,body:Body,what:&str)->Result<GeometryHandle,BrepError>{
 let issues:Vec<_>=validate_body(&body).into_iter().filter(|issue|!issue.code.starts_with("warning-")).collect();
 if !issues.is_empty(){return Err(BrepError::Operation(format!("{what} boundary failed validation: {issues:?}")))}
 brep.merge_representation(body).into_iter().next().ok_or_else(||BrepError::Operation(format!("{what} publication has no solid")))
}

/// 🕳️ Geometry established by a complete topological proof of a rectangular-stock through-bore.
#[derive(Clone,Copy,Debug)]
pub struct OpenBoreCertificate{pub origin:[f64;3],pub dimensions:[f64;3],pub center:[f64;2],pub radius:f64}

/// 📐️ Matches a previously certified through-bore to a countersink.
pub fn matches_open_bore(bore:&OpenBoreCertificate,entry:[f64;3],axis:[f64;3],radius:f64,top_radius:f64,depth:f64)->bool{
 if !entry.into_iter().chain(axis).chain([radius,top_radius,depth]).all(f64::is_finite)||radius<=0.0||top_radius<=radius||depth<=0.0{return false}
 let tolerance=Tol::DEFAULT.value();
 if radius<=tolerance||top_radius-radius<=tolerance||depth<=tolerance{return false}
 (axis[0].abs()<=tolerance&&axis[1].abs()<=tolerance&&(axis[2]-1.0).abs()<=tolerance)
  &&(entry[0]-bore.center[0]).abs()<=tolerance&&(entry[1]-bore.center[1]).abs()<=tolerance
  &&(entry[2]-(bore.origin[2]+bore.dimensions[2])).abs()<=tolerance&&(radius-bore.radius).abs()<=tolerance
  &&bore.center[0]-top_radius>bore.origin[0]+tolerance&&bore.center[0]+top_radius<bore.origin[0]+bore.dimensions[0]-tolerance
  &&bore.center[1]-top_radius>bore.origin[1]+tolerance&&bore.center[1]+top_radius<bore.origin[1]+bore.dimensions[1]-tolerance
  &&depth<bore.dimensions[2]-tolerance
}

/// 🧰️ Process-specific constructions and measures that the neutral Brep engine does not own.
pub trait ProcessKernel{
 /// 🔬️ Measures a solid or compound with the fixed finer 1e-8 sampling profile.
 fn precise_volume_sync(&mut self,shape:&GeometryHandle)->Result<f64,BrepError>;
 /// 🕳️ Proves one through-open cylindrical bore in rectangular stock from its full topology.
 fn topological_open_bore(&self,handle:&str)->Option<OpenBoreCertificate>;
 /// 🛤️ Extrudes one exact capsule profile along positive Z.
 fn capsule_prism_sync(&mut self,length:f64,radius:f64,height:f64)->Result<GeometryHandle,BrepError>;
 /// 📐️ Builds a centered exact frustum between coaxial circular end faces.
 fn frustum_prim_sync(&mut self,bottom_radius:f64,top_radius:f64,height:f64)->Result<GeometryHandle,BrepError>;
 /// 🪓️ Splits a solid into one new solid per edge-connected lump, ordered by centre of mass then volume.
 fn lumps_sync(&mut self,shape:&GeometryHandle)->Result<Vec<GeometryHandle>,BrepError>;
 /// 🔨️ Publishes a closed conical-point nail with an annular flat-head shoulder.
 fn nail_outer_sync(&mut self,radius:f64,tip:f64,shaft:f64,head_radius:f64,head:f64)->Result<GeometryHandle,BrepError>;
 /// 🔩️ Publishes a closed analytic cone, shaft and tapered screw head.
 fn screw_outer_sync(&mut self,radius:f64,tip:f64,shaft:f64,head_radius:f64,head:f64)->Result<GeometryHandle,BrepError>;
 /// 🕳️ Cuts a top-entry cylindrical bore with conical floor, or a through bore, from certified box stock.
 fn top_entry_bore_sync(&mut self,input:&GeometryHandle,entry:[f64;3],radius:f64,shoulder_z:f64,tip_z:f64)->Result<GeometryHandle,BrepError>;
 /// 🔻 Publishes one bounded countersink in a matching certified through-bore.
 fn countersunk_bore_sync(&mut self,input:&GeometryHandle,entry:[f64;3],radius:f64,top_radius:f64,depth:f64)->Result<GeometryHandle,BrepError>;
 /// 🕳️ Cuts a through annulus from certified rectangular stock and retains its separate core.
 fn annular_drill_sync(&mut self,input:&GeometryHandle,entry:[f64;3],outer_radius:f64,inner_radius:f64,stroke_depth:f64)->Result<[GeometryHandle;2],BrepError>;
 /// 📐️ Extrudes a bent sheet section with two concentric circular arcs and tangent flanges.
 fn bent_sheet_prism_sync(&mut self,span:[f64;2],outline:[[f64;2];8],arc_center:[f64;2],inside_radius:f64,thickness:f64,angle:f64)->Result<GeometryHandle,BrepError>;
 /// 🔺️ Extrudes a strictly convex counterclockwise polygon after bounded geometric admission.
 fn convex_polygon_prism_sync(&mut self,outline:&[[f64;2]],levels:[f64;2])->Result<GeometryHandle,BrepError>;
 /// 🪚️ Extrudes a caller-verified simple counterclockwise outline with one exact circular side.
 fn band_saw_piece_prism_sync(&mut self,outline:&[[f64;2]],edge_index:usize,center:[f64;2],radius:f64,sweep_angle:f64,levels:[f64;2])->Result<GeometryHandle,BrepError>;
}

impl ProcessKernel for Brep{
 fn precise_volume_sync(&mut self,shape:&GeometryHandle)->Result<f64,BrepError>{
  let volume=|brep:&Brep,handle:&GeometryHandle|->Result<f64,BrepError>{solid_volume(brep.representation(),brep.geometry_solid(handle)?,1e-8).map_err(failed)};
  if self.geometry_solid(shape).is_ok(){return volume(self,shape)}
  let members=self.explode_sync(shape).map_err(|_|BrepError::InvalidInput("volume requires a solid or compound".into()))?;
  let mut solids:Vec<_>=members.iter().filter_map(|member|self.geometry_solid(member).ok().map(|id|(id.raw_index(),member.clone()))).collect();
  solids.sort_unstable_by_key(|(index,_)|*index);
  let total=solids.iter().try_fold(0.0,|total,(_,member)|volume(self,member).map(|value|total+value));
  for member in &members{self.dispose_sync(member);}
  total
 }

 fn topological_open_bore(&self,handle:&str)->Option<OpenBoreCertificate>{
  let body=self.representation();
  let solid=body.solids.get(self.geometry_solid(&GeometryHandle(handle.to_string())).ok()?).filter(|solid|solid.inners.is_empty())?;
  let shell=body.shells.get(solid.outer)?;
  if shell.faces.len()!=7{return None}
  let mut walls=shell.faces.iter().filter_map(|id|{
   let face=body.faces.get(*id)?;
   match body.surfaces.get(face.surface)?{Surface::Cylinder{frame,radius}=>Some((*id,*frame,*radius)),_=>None}
  });
  let (wall,frame,radius)=walls.next()?;
  if walls.next().is_some(){return None}
  let SolidPrimitive::Box{origin,width,depth,height}=certify_bore_stock(body,shell,&[wall])?else{return None};
  Some(OpenBoreCertificate{origin:[origin.x,origin.y,origin.z],dimensions:[width,depth,height],center:[frame.origin.x,frame.origin.y],radius})
 }

 fn capsule_prism_sync(&mut self,length:f64,radius:f64,height:f64)->Result<GeometryHandle,BrepError>{
  if !length.is_finite()||length<=0.0||!radius.is_finite()||radius<=0.0||!height.is_finite()||height<=0.0{return Err(BrepError::InvalidInput("capsule dimensions must be finite and positive".into()))}
  let points=[Pnt3::new(0.0,-radius,0.0),Pnt3::new(length,-radius,0.0),Pnt3::new(length,radius,0.0),Pnt3::new(0.0,radius,0.0)];
  let (mut body,mut rec)=(Body::new(),OpRecorder::new());
  let vertices:Vec<_>=points.iter().map(|point|make_vertex(&mut body,*point,Tol::DEFAULT,&mut rec)).collect();
  let half=std::f64::consts::FRAC_PI_2;
  let definitions=[
   (Curve3::Line{origin:points[0],dir:points[1]-points[0]},(0.0,1.0)),
   (Curve3::Circle{frame:Frame3{origin:Pnt3::new(length,0.0,0.0),..Frame3::WORLD},radius},(-half,half)),
   (Curve3::Line{origin:points[2],dir:points[3]-points[2]},(0.0,1.0)),
   (Curve3::Circle{frame:Frame3::WORLD,radius},(half,3.0*half)),
  ];
  let members:Vec<_>=definitions.into_iter().enumerate().map(|(index,(curve,range))|{
   let curve=body.curves3.insert(curve);
   (make_edge(&mut body,curve,range,vertices[index],vertices[(index+1)%4],Tol::DEFAULT,&mut rec),true)
  }).collect();
  let wire=Wire{members,vertices,closed:true};
  let face=make_planar_face_from_wire(&mut body,&wire,points[0],Vec3::Z,&mut rec).map_err(failed)?;
  extrude_face(&mut body,face,Vec3::Z,height,&mut rec).map_err(failed)?;
  certified(self,body,"capsule")
 }

 fn frustum_prim_sync(&mut self,bottom_radius:f64,top_radius:f64,height:f64)->Result<GeometryHandle,BrepError>{
  if ![bottom_radius,top_radius,height].into_iter().all(f64::is_finite)||bottom_radius<=0.0||top_radius<=0.0||height<=0.0{return Err(BrepError::InvalidInput("frustum dimensions must be finite and positive".into()))}
  if bottom_radius==top_radius{
   let cylinder=self.cylinder_prim_sync(bottom_radius,height)?;
   let centered=self.translate_sync(&cylinder,[0.0,0.0,-0.5*height]);
   self.dispose_sync(&cylinder);
   return centered;
  }
  let frame=if bottom_radius<top_radius{Frame3{origin:Pnt3::new(0.0,0.0,-0.5*height),..Frame3::WORLD}}else{Frame3{origin:Pnt3::new(0.0,0.0,0.5*height),x:Vec3::X,y:-Vec3::Y,z:-Vec3::Z}};
  let radii=[bottom_radius.min(top_radius),bottom_radius.max(top_radius)];
  let boundary=ConicalFrustum::new(frame,radii,height).ok_or_else(||BrepError::InvalidInput("frustum is not a certified conical truncation".into()))?;
  certified(self,frustum_body(boundary),"frustum")
 }

 fn lumps_sync(&mut self,shape:&GeometryHandle)->Result<Vec<GeometryHandle>,BrepError>{
  let solid=self.geometry_solid(shape)?;
  let (mut scratch,_)=self.representation().extract(&[EntityRef::Solid(solid)]);
  let source=scratch.solids.ids().next().ok_or_else(||BrepError::InvalidInput("lumps require a solid".into()))?;
  let lumps=split_into_lumps(&mut scratch,source,&mut OpRecorder::new()).map_err(failed)?;
  let mut handles=Vec::with_capacity(lumps.len());
  for lump in lumps{
   let (body,_)=scratch.extract(&[EntityRef::Solid(lump)]);
   handles.extend(self.merge_representation(body).into_iter().take(1));
  }
  Ok(handles)
 }

 fn nail_outer_sync(&mut self,radius:f64,tip:f64,shaft:f64,head_radius:f64,head:f64)->Result<GeometryHandle,BrepError>{
  let body=fasteners::build_nail_outer(radius,tip,shaft,head_radius,head).ok_or_else(||BrepError::InvalidInput("invalid nail exterior".into()))?;
  certified(self,body,"nail")
 }

 fn screw_outer_sync(&mut self,radius:f64,tip:f64,shaft:f64,head_radius:f64,head:f64)->Result<GeometryHandle,BrepError>{
  let body=fasteners::build_screw_outer(radius,tip,shaft,head_radius,head).ok_or_else(||BrepError::InvalidInput("invalid screw exterior".into()))?;
  certified(self,body,"screw")
 }

 fn top_entry_bore_sync(&mut self,input:&GeometryHandle,entry:[f64;3],radius:f64,shoulder_z:f64,tip_z:f64)->Result<GeometryHandle,BrepError>{
  let invalid=||BrepError::InvalidInput("twist bore requires certified aligned stock and an intact blind web or a complete breakthrough".into());
  let Some(stock@SolidPrimitive::Box{origin,height,..})=exact_box(self,input)else{return Err(invalid())};

  let tolerance=Tol::DEFAULT.value();
  let top=origin.z+height;
  if !entry.into_iter().chain([radius,shoulder_z,tip_z]).all(f64::is_finite)||radius<=tolerance||(entry[2]-top).abs()>tolerance||top-shoulder_z<=tolerance||shoulder_z-tip_z<=tolerance{return Err(invalid())}
  if origin.z-shoulder_z>tolerance{
   let boundary=BoreBoundary::from_profile(stock,[entry[0],entry[1]],radius).map_err(failed)?;
   return certified(self,through_bore_body(&boundary),"twist bore");
  }
  let boundary=PointedBore::new(stock,[entry[0],entry[1]],radius,shoulder_z,tip_z).ok_or_else(invalid)?;
  certified(self,pointed_bore_body(boundary),"twist bore")
 }

 fn countersunk_bore_sync(&mut self,input:&GeometryHandle,entry:[f64;3],radius:f64,top_radius:f64,depth:f64)->Result<GeometryHandle,BrepError>{
  let invalid=||BrepError::Operation("countersink requires a matching certified through-bore".into());
  let bore=self.topological_open_bore(input.as_str()).ok_or_else(invalid)?;
  let tolerance=Tol::DEFAULT.value();
  if !entry.into_iter().chain([radius,top_radius,depth]).all(f64::is_finite)
   ||(entry[0]-bore.center[0]).abs()>tolerance||(entry[1]-bore.center[1]).abs()>tolerance
   ||(entry[2]-bore.origin[2]-bore.dimensions[2]).abs()>tolerance||(radius-bore.radius).abs()>tolerance{return Err(invalid())}
  let stock=SolidPrimitive::Box{origin:Pnt3::new(bore.origin[0],bore.origin[1],bore.origin[2]),width:bore.dimensions[0],depth:bore.dimensions[1],height:bore.dimensions[2]};
  let shape=CountersunkBore::new(stock,bore.center,bore.radius,top_radius,depth).ok_or_else(invalid)?;
  certified(self,countersunk_bore_body(shape),"countersink")
 }

 fn annular_drill_sync(&mut self,input:&GeometryHandle,entry:[f64;3],outer_radius:f64,inner_radius:f64,stroke_depth:f64)->Result<[GeometryHandle;2],BrepError>{
  let invalid=||BrepError::InvalidInput("annular drill requires aligned certified box stock and a complete interior through-cut".into());
  let Some(stock@SolidPrimitive::Box{origin,width,depth,height})=exact_box(self,input)else{return Err(invalid())};
  let tolerance=annular_drill_tolerance();
  if !entry.into_iter().chain([outer_radius,inner_radius,stroke_depth]).all(f64::is_finite)
   ||inner_radius<=tolerance||outer_radius-inner_radius<=tolerance||stroke_depth<height
   ||(entry[2]-(origin.z+height)).abs()>tolerance
   ||entry[0]-outer_radius<=origin.x+tolerance||entry[0]+outer_radius>=origin.x+width-tolerance
   ||entry[1]-outer_radius<=origin.y+tolerance||entry[1]+outer_radius>=origin.y+depth-tolerance{return Err(invalid())}
  let boundary=BoreBoundary::from_profile(stock,[entry[0],entry[1]],outer_radius).map_err(failed)?;
  let outer=through_bore_body(&boundary);
  let (mut core,mut rec)=(Body::new(),OpRecorder::new());
  let solid=make_cylinder(&mut core,inner_radius,height,&mut rec).map_err(failed)?;
  transform_solid_in_place(&mut core,solid,&Affine3::translation(Vec3::new(entry[0],entry[1],origin.z)),&mut rec).map_err(failed)?;
  for body in [&outer,&core]{
   let issues:Vec<_>=validate_body(body).into_iter().filter(|issue|!issue.code.starts_with("warning-")).collect();
   if !issues.is_empty(){return Err(BrepError::Operation(format!("annular boundary failed validation: {issues:?}")))}
  }
  let outside=self.merge_representation(outer).into_iter().next().ok_or_else(||BrepError::Operation("annular workpiece publication failed".into()))?;
  let core=self.merge_representation(core).into_iter().next().ok_or_else(||BrepError::Operation("annular core publication failed".into()))?;
  Ok([outside,core])
 }

 fn bent_sheet_prism_sync(&mut self,span:[f64;2],outline:[[f64;2];8],arc_center:[f64;2],inside_radius:f64,thickness:f64,angle:f64)->Result<GeometryHandle,BrepError>{
  let height=span[1]-span[0];
  let outside_radius=inside_radius+thickness;
  if !span.iter().chain(arc_center.iter()).chain(outline.iter().flatten()).all(|value|value.is_finite())
   ||![height,inside_radius,thickness,outside_radius].into_iter().all(|value|value.is_finite()&&value>0.0)
   ||!angle.is_finite()||!(0.0<angle&&angle<std::f64::consts::PI){return Err(BrepError::InvalidInput("invalid bent-sheet profile".into()))}
  let points=outline.map(|[y,z]|Pnt3::new(span[0],y,z));
  let frame=Frame3{origin:Pnt3::new(span[0],arc_center[0],arc_center[1]),x:Vec3::Y,y:Vec3::Z,z:Vec3::X};
  let start=-std::f64::consts::FRAC_PI_2;
  let arc=(start,start+angle);
  let body=profile_prism(&points,|index,next|match index{
   1=>(Curve3::Circle{frame,radius:outside_radius},arc,true),
   5=>(Curve3::Circle{frame,radius:inside_radius},arc,false),
   _=>(Curve3::Line{origin:points[index],dir:points[next]-points[index]},(0.0,1.0),true),
  },Vec3::X,height)?;
  certified(self,body,"bent sheet")
 }

 fn convex_polygon_prism_sync(&mut self,outline:&[[f64;2]],levels:[f64;2])->Result<GeometryHandle,BrepError>{
  if !convex_prism_outline_admitted(outline,levels){return Err(BrepError::InvalidInput("convex prism requires a finite, nondegenerate counterclockwise convex profile".into()))}
  let height=levels[1]-levels[0];
  let points:Vec<_>=outline.iter().map(|point|[point[0],point[1],levels[0]]).collect();
  let mut private=Brep::new();
  let face=private.planar_face_from_points_sync(&points)?;
  let result=private.extrude_sync(&face,[0.0,0.0,1.0],height);
  private.dispose_sync(&face);
  let solid=result?;
  if let Err(issues)=private.validate_gate_sync(&solid){return Err(BrepError::Operation(format!("convex prism boundary failed validation: {issues:?}")))}
  self.merge_representation(private.representation().clone()).into_iter().next().ok_or_else(||BrepError::Operation("convex prism publication has no solid".into()))
 }

 fn band_saw_piece_prism_sync(&mut self,outline:&[[f64;2]],edge_index:usize,center:[f64;2],radius:f64,sweep_angle:f64,levels:[f64;2])->Result<GeometryHandle,BrepError>{
  let invalid=||BrepError::InvalidInput("invalid band-saw piece profile".into());
  if !(3..=64).contains(&outline.len())||edge_index>=outline.len()
   ||!outline.iter().flatten().chain(center.iter()).chain(levels.iter()).all(|v|v.is_finite())
   ||!radius.is_finite()||radius<=0.0||!sweep_angle.is_finite()
   ||sweep_angle==0.0||sweep_angle.abs()>=std::f64::consts::FRAC_PI_2
   ||levels[1]<=levels[0]||!(levels[1]-levels[0]).is_finite(){return Err(invalid())}
  let start=outline[edge_index];
  let end=outline[(edge_index+1)%outline.len()];
  let angle=(start[1]-center[1]).atan2(start[0]-center[0]);
  let tolerance=1e-9*radius.max(1.0);
  let expected=[center[0]+radius*(angle+sweep_angle).cos(),center[1]+radius*(angle+sweep_angle).sin()];
  if ((start[0]-center[0]).hypot(start[1]-center[1])-radius).abs()>tolerance||(end[0]-expected[0]).hypot(end[1]-expected[1])>tolerance{return Err(invalid())}
  let mut area_twice=radius*radius*(sweep_angle-sweep_angle.sin());
  for i in 0..outline.len(){
   let a=outline[i];let b=outline[(i+1)%outline.len()];
   if (b[0]-a[0]).hypot(b[1]-a[1])<=tolerance{return Err(invalid())}
   area_twice+=a[0]*b[1]-b[0]*a[1];
  }
  if !area_twice.is_finite()||area_twice<=0.0{return Err(invalid())}
  let points:Vec<_>=outline.iter().map(|[x,y]|Pnt3::new(*x,*y,levels[0])).collect();
  let body=profile_prism(&points,|index,next|if index==edge_index{
   let other=angle+sweep_angle;
   (Curve3::Circle{frame:Frame3{origin:Pnt3::new(center[0],center[1],levels[0]),..Frame3::WORLD},radius},(angle.min(other),angle.max(other)),sweep_angle>0.0)
  }else{(Curve3::Line{origin:points[index],dir:points[next]-points[index]},(0.0,1.0),true)},Vec3::Z,levels[1]-levels[0])?;
  certified(self,body,"band-saw piece")
 }
}

fn pointed_bore_body(boundary:PointedBore)->Body{
 let (mut body,mut rec)=(Body::new(),OpRecorder::new());
 let vertices:Vec<_>=(0..11).map(|index|make_vertex(&mut body,boundary.vertex(index),Tol::DEFAULT,&mut rec)).collect();
 let edges:Vec<_>=(0..16).map(|index|{
  let edge=boundary.edge(index);
  let curve=body.curves3.insert(edge.curve);
  make_edge(&mut body,curve,edge.range,vertices[edge.vertices[0]],vertices[edge.vertices[1]],Tol::DEFAULT,&mut rec)
 }).collect();
 let rings:Vec<_>=[4usize,4,4,4,4,4,4,3,1].into_iter().enumerate().map(|(ring,size)|{
  let trims:Vec<_>=(0..size).map(|member|boundary.trim(ring,member)).collect();
  let members:Vec<_>=trims.iter().map(|trim|(edges[trim.edge],trim.forward)).collect();
  let id=make_loop(&mut body,FaceId::from_raw(0,0),&members);
  for (coedge,trim) in body.loop_coedges(id).into_iter().zip(trims){
   let curve=body.curves2.insert(trim.curve);
   let item=body.coedges.get_mut(coedge).expect("new loop coedge");
   item.pcurve=Some(curve);
   item.prange=trim.range;
  }
  id
 }).collect();
 let faces:Vec<_>=(0..8).map(|face|{
  let surface:Surface=boundary.surface(face);
  let surface=body.surfaces.insert(surface);
  let inner=(face==1).then_some(rings[8]);
  let id=add_face(&mut body,surface,Some(rings[face]),inner.into_iter().collect(),face>=6,Tol::DEFAULT,&mut rec);
  body.loops.get_mut(rings[face]).expect("new outer loop").face=id;
  if let Some(inner)=inner{body.loops.get_mut(inner).expect("new inner loop").face=id}
  id
 }).collect();
 let shell=add_shell(&mut body,faces,&mut rec);
 add_solid(&mut body,shell,vec![],&mut rec);
 body
}

fn through_bore_body(boundary:&BoreBoundary)->Body{
 let (mut body,mut rec)=(Body::new(),OpRecorder::new());
 let source=boundary.preview_source(0);
 let vertices:Vec<_>=(0..10).map(|index|make_vertex(&mut body,boundary.vertex(index),Tol::DEFAULT,&mut rec)).collect();
 let edges:Vec<_>=(0..15).map(|index|{
  let edge=boundary.edge(index);
  let curve=body.curves3.insert(edge.curve);
  make_edge(&mut body,curve,edge.range,vertices[edge.vertices[0]],vertices[edge.vertices[1]],Tol::DEFAULT,&mut rec)
 }).collect();
 let rings:Vec<_>=[4usize,4,4,4,4,4,4,1,1].into_iter().enumerate().map(|(ring,size)|{
  let trims:Vec<_>=(0..size).map(|member|boundary.trim(ring,member)).collect();
  let members:Vec<_>=trims.iter().map(|trim|(edges[trim.edge],trim.forward)).collect();
  let id=make_loop(&mut body,FaceId::from_raw(0,0),&members);
  for (coedge,trim) in body.loop_coedges(id).into_iter().zip(trims){
   let curve=body.curves2.insert(trim.curve);
   let item=body.coedges.get_mut(coedge).expect("new loop coedge");
   item.pcurve=Some(curve);
   item.prange=trim.range;
  }
  id
 }).collect();
 let faces:Vec<_>=(0..source.face_count()).map(|face|{
  let surface=body.surfaces.insert(boundary.surface(face));
  let inner=(face<2&&source.is_open(face==1)).then(||rings[7+face]);
  let id=add_face(&mut body,surface,Some(rings[face]),inner.into_iter().collect(),face>=6,Tol::DEFAULT,&mut rec);
  body.loops.get_mut(rings[face]).expect("new outer loop").face=id;
  if let Some(inner)=inner{body.loops.get_mut(inner).expect("new inner loop").face=id}
  id
 }).collect();
 let shell=add_shell(&mut body,faces,&mut rec);
 add_solid(&mut body,shell,vec![],&mut rec);
 body
}

fn frustum_body(boundary:ConicalFrustum)->Body{
 let (mut body,mut rec)=(Body::new(),OpRecorder::new());
 let vertices:Vec<_>=(0..2).map(|index|make_vertex(&mut body,boundary.vertex(index),Tol::DEFAULT,&mut rec)).collect();
 let edges:Vec<_>=(0..3).map(|index|{
  let edge=boundary.edge(index);
  let curve=body.curves3.insert(edge.curve);
  make_edge(&mut body,curve,edge.range,vertices[edge.vertices[0]],vertices[edge.vertices[1]],Tol::DEFAULT,&mut rec)
 }).collect();
 let faces:Vec<_>=ConicalFrustum::RINGS.iter().enumerate().map(|(face,size)|{
  let trims:Vec<_>=(0..*size).map(|member|boundary.trim(face,member)).collect();
  let members:Vec<_>=trims.iter().map(|trim|(edges[trim.edge],trim.forward)).collect();
  let ring=make_loop(&mut body,FaceId::from_raw(0,0),&members);
  for (coedge,trim) in body.loop_coedges(ring).into_iter().zip(trims){
   let curve=body.curves2.insert(trim.curve);
   let item=body.coedges.get_mut(coedge).expect("new loop coedge");
   item.pcurve=Some(curve);
   item.prange=trim.range;
  }
  let surface=body.surfaces.insert(boundary.surface(face));
  let id=add_face(&mut body,surface,Some(ring),vec![],false,Tol::DEFAULT,&mut rec);
  body.loops.get_mut(ring).expect("new outer loop").face=id;
  id
 }).collect();
 let shell=add_shell(&mut body,faces,&mut rec);
 add_solid(&mut body,shell,vec![],&mut rec);
 body
}

fn countersunk_bore_body(boundary:CountersunkBore)->Body{
 let (mut body,mut rec)=(Body::new(),OpRecorder::new());
 let vertices:Vec<_>=(0..11).map(|index|make_vertex(&mut body,boundary.vertex(index),Tol::DEFAULT,&mut rec)).collect();
 let edges:Vec<_>=(0..17).map(|index|{
  let edge=boundary.edge(index);
  let curve=body.curves3.insert(edge.curve);
  make_edge(&mut body,curve,edge.range,vertices[edge.vertices[0]],vertices[edge.vertices[1]],Tol::DEFAULT,&mut rec)
 }).collect();
 let rings:Vec<_>=[4usize,4,4,4,4,4,4,4,1,1].into_iter().enumerate().map(|(ring,size)|{
  let trims:Vec<_>=(0..size).map(|member|boundary.trim(ring,member)).collect();
  let members:Vec<_>=trims.iter().map(|trim|(edges[trim.edge],trim.forward)).collect();
  let id=make_loop(&mut body,FaceId::from_raw(0,0),&members);
  for (coedge,trim) in body.loop_coedges(id).into_iter().zip(trims){
   let curve=body.curves2.insert(trim.curve);
   let item=body.coedges.get_mut(coedge).expect("new loop coedge");
   item.pcurve=Some(curve);
   item.prange=trim.range;
  }
  id
 }).collect();
 let faces:Vec<_>=(0..8).map(|face|{
  let surface=body.surfaces.insert(boundary.surface(face));
  let inner=(face<2).then(||rings[8+face]);
  let id=add_face(&mut body,surface,Some(rings[face]),inner.into_iter().collect(),face>=6,Tol::DEFAULT,&mut rec);
  body.loops.get_mut(rings[face]).expect("new outer loop").face=id;
  if let Some(inner)=inner{body.loops.get_mut(inner).expect("new inner loop").face=id}
  id
 }).collect();
 let shell=add_shell(&mut body,faces,&mut rec);
 add_solid(&mut body,shell,vec![],&mut rec);
 body
}
