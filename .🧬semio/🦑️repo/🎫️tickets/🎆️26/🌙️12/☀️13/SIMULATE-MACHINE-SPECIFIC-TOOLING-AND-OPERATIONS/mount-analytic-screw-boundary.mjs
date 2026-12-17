import assert from "node:assert/strict";import {readFile,writeFile,mkdir} from "node:fs/promises";import {dirname} from "node:path";
const base="🧰️framework/🔨️modules/🧊️3d/📐️brep/⚙️engine/",registry=base+"🧠️native-registry/",source=registry+"🔩️screw/🦀️.rs",root=registry+"🦀️.rs",engine=base+"📮️native-publication/🦀️.rs",cut="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🛠️machine-planning/🪚️cut-shapes/🦀️.rs";
const body=`//! 🔩️ Analytic coaxial cone, shaft and tapered head boundary.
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
`;
const [r,e,c]=await Promise.all([readFile(root,"utf8"),readFile(engine,"utf8"),readFile(cut,"utf8")]);
const once=(s,a,b)=>{assert.equal(s.split(a).length,2,a);return s.replace(a,b)};
const r2=r+'\n#[path = "🔩️screw/🦀️.rs"]\nmod screw;\npub use screw::build_screw_outer;\n';
const marker='    pub fn top_entry_bore_sync(';
const method=`
    /// 🔩️ Publishes a closed analytic cone, shaft and tapered screw head.
    pub fn screw_outer_sync(&mut self,radius:f64,tip:f64,shaft:f64,head_radius:f64,head:f64)->Result<GeometryHandle,BrepError>{
        let body=semio_framework_3d_brep_native_registry::build_screw_outer(radius,tip,shaft,head_radius,head)
            .ok_or_else(||BrepError::InvalidInput("invalid screw exterior".into()))?;
        let issues:Vec<_>=validate_body(&body).into_iter().filter(|issue|!issue.code.starts_with("warning-")).collect();
        if !issues.is_empty(){return Err(BrepError::Operation(format!("screw boundary failed validation: {issues:?}")))}
        self.native.merge_representation(body).into_iter().next().ok_or_else(||BrepError::Operation("screw publication has no solid".into()))
    }
`;
const e2=once(e,marker,method+marker);
let start=c.indexOf("pub fn ideal_screw_solids(");assert(start>=0);let brace=c.indexOf("{",start),depth=1,i=brace+1;while(depth&&i<c.length){if(c[i]==="{")depth++;else if(c[i]==="}")depth--;i++}assert.equal(depth,0);
const fun=`pub fn ideal_screw_solids(kernel:&mut Brep,s:Screw)->Result<(GeometryHandle,GeometryHandle),BrepError>{
 let outer=kernel.screw_outer_sync(s.shaft_radius,s.tip_length,s.length-s.head_depth-s.tip_length,s.head_radius,s.head_depth)?;
 let mut temporary=Vec::new();
 let result=(||{let socket=kernel.cylinder_prim_sync(s.socket_radius,s.socket_depth+s.head_depth)?;temporary.push(socket.clone());let socket=kernel.translate_sync(&socket,[0.0,0.0,s.length-s.socket_depth])?;temporary.push(socket.clone());kernel.compound_cut_sync(&outer,&[socket])})();
 for item in temporary.into_iter().rev(){kernel.dispose_sync(&item);}match result{Ok(screw)=>Ok((outer,screw)),Err(error)=>{kernel.dispose_sync(&outer);Err(error)}}
}`;
const c2=c.slice(0,start)+fun+c.slice(i);
for(const [p,v] of [[source,body],[root,r2],[engine,e2],[cut,c2]]){const f=Bun.spawnSync(["/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt","--edition","2024","--config","skip_children=true","--emit","stdout"],{stdin:Buffer.from(v),stdout:"ignore",stderr:"pipe"});assert.equal(f.exitCode,0,p+" "+f.stderr.toString())}
assert(!await Bun.file(source).exists());if(Bun.argv.includes("--apply")){for(const [p,b] of [[root,r],[engine,e],[cut,c]])assert.equal(await readFile(p,"utf8"),b,p);await mkdir(dirname(source),{recursive:true});for(const [p,v] of [[source,body],[root,r2],[engine,e2],[cut,c2]])await writeFile(p,v);console.log("Analytic screw boundary mounted");}else console.log("Analytic screw boundary dry-ready");
