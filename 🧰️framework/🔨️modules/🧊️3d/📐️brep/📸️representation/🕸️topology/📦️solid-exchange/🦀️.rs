//! 📦️ Indexed exchange topology materialization. The resulting body is not geometrically certified.
use super::*;
pub use super::{Body,Vertex,MergeMap,history::PersistentLabel};
pub use semio_framework_3d_brep_curve::{Curve2,Curve3};
pub use semio_framework_3d_brep_surface::Surface;
pub use semio_framework_3d_brep_tolerance::Tol;
pub use semio_framework_3d_brep_vector::{Pnt2,Pnt3,Vec2,Vec3,matrix::Frame3};
use std::collections::{HashSet, VecDeque};
#[path="glb.rs"]
mod glb;
pub use glb::{exact_box_glb_payload, unaccompanied_exact_glb_payload};
#[path="sphere.rs"]
mod sphere_recognition;
#[path="cylinder.rs"]
mod cylinder_recognition;
#[path="box.rs"]
mod box_recognition;
#[path="decode.rs"]
mod decode;
pub use decode::{decode_json,decode_json_observing,DecodeError};

/// 📦️ Edge geometry and endpoints use zero-based exchange pool indices.
#[derive(Clone, Debug)]
pub struct ExchangeEdge { pub collapsed:bool, pub curve:usize, pub range:(f64,f64), pub start:usize, pub end:usize, pub tol:Tol, pub label:PersistentLabel }
/// 📦️ An oriented edge use, including its exact parameter-space curve.
#[derive(Clone, Debug)]
pub struct ExchangeCoedge { pub edge:usize, pub forward:bool, pub pcurve:usize, pub range:(f64,f64) }
/// 📦️ A surface bounded by one outer and zero or more inner loops.
#[derive(Clone, Debug)]
pub struct ExchangeFace { pub surface:usize, pub outer:usize, pub inners:Vec<usize>, pub flipped:bool, pub tol:Tol, pub label:PersistentLabel }
/// 📦️ A shell references its member face indices.
#[derive(Clone, Debug)]
pub struct ExchangeShell { pub faces:Vec<usize>, pub label:PersistentLabel }
/// 📦️ A solid references one outer and zero or more inner shells.
#[derive(Clone, Debug)]
pub struct ExchangeSolid { pub outer:usize, pub inners:Vec<usize>, pub label:PersistentLabel }
/// 📦️ Version 2 exchange records after decoding, before geometric certification.
#[derive(Clone, Debug)]
pub struct ExchangeTopology {
    pub vertices:Vec<Vertex>, pub curves3:Vec<Curve3>, pub curves2:Vec<Curve2>, pub surfaces:Vec<Surface>,
    pub edges:Vec<ExchangeEdge>, pub loops:Vec<Vec<ExchangeCoedge>>, pub faces:Vec<ExchangeFace>, pub shells:Vec<ExchangeShell>, pub solids:Vec<ExchangeSolid>,
}
/// 🧱️ A materialized body that still requires full geometric certification.
#[derive(Debug)]
pub struct UncertifiedExchangeBody { body:Body }
/// 🚫️ Refusal to materialize malformed, oversized or unsupported exchange records.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExchangeError { Size, Unsupported, Number, Reference, Label, Loop, Ownership, Manifold, Disconnected, Unreachable }

/// 🧮️ Checked label relocation for a future body merge.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct LabelShiftPlan { pub offset:u64, pub next:u64 }
/// 🚫️ Refusal to shift labels outside their source high-water mark or the u64 domain.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum LabelShiftError { Overflow, InvalidLabel }
/// 🧮️ Plans a label shift without mutating either body.
pub fn checked_label_shift(target_next:u64,source_next:u64,labels:impl IntoIterator<Item=u64>)->Result<LabelShiftPlan,LabelShiftError> {
    let next=target_next.checked_add(source_next).ok_or(LabelShiftError::Overflow)?;
    for label in labels {if label>=source_next || target_next.checked_add(label).is_none() {return Err(LabelShiftError::InvalidLabel)}}
    Ok(LabelShiftPlan{offset:target_next,next})
}
impl UncertifiedExchangeBody {
    /// 👁️ Borrows the untrusted body without permitting topology mutation.
    pub fn body(&self)->&Body { &self.body }
    /// 📥️ Merges the untrusted topology only after checking every label shift under the target borrow. The result remains uncertified.
    pub fn merge_into(&self,target:&mut Body)->Result<MergeMap,LabelShiftError> { self.label_shift_plan(target)?; Ok(target.merge(&self.body)) }
    /// 🧮️ Checks imported labels against the current target without merging; recompute after either body changes.
    pub fn label_shift_plan(&self,target:&Body)->Result<LabelShiftPlan,LabelShiftError> {
        let source=&self.body;
        let labels=source.vertices.iter().map(|(_,x)|x.label.0).chain(source.edges.iter().map(|(_,x)|x.label.0)).chain(source.faces.iter().map(|(_,x)|x.label.0)).chain(source.shells.iter().map(|(_,x)|x.label.0)).chain(source.solids.iter().map(|(_,x)|x.label.0));
        checked_label_shift(target.labels.next(),source.labels.next(),labels)
    }
}

const MAX_ITEMS:usize=4096;
fn finite(values:&[f64])->bool { values.iter().all(|x|x.is_finite()) }
fn valid_range(v:(f64,f64))->bool { finite(&[v.0,v.1]) && v.0!=v.1 }
fn valid_tol(v:Tol)->bool { v.0.is_finite() && v.0>=0.0 }
fn valid_frame(f:&Frame3)->bool {
    let (x,y,z)=(f.x,f.y,f.z);
    let dot=|a:Vec3,b:Vec3| a.x*b.x+a.y*b.y+a.z*b.z;
    let normal=Vec3::new(x.y*y.z-x.z*y.y,x.z*y.x-x.x*y.z,x.x*y.y-x.y*y.x);
    finite(&[f.origin.x,f.origin.y,f.origin.z,x.x,x.y,x.z,y.x,y.y,y.z,z.x,z.y,z.z]) &&
        [dot(x,x)-1.0,dot(y,y)-1.0,dot(z,z)-1.0,dot(x,y),dot(x,z),dot(y,z),dot(normal,z)-1.0].iter().all(|e|e.abs()<=1e-10)
}
fn valid_radius(r:f64)->bool { r.is_finite() && r>0.0 }
fn bind(map:&mut [Option<usize>],id:usize,shell:usize)->Result<(),ExchangeError> { if map[id].is_some_and(|s|s!=shell) {return Err(ExchangeError::Ownership)} map[id]=Some(shell); Ok(()) }
fn mark(seen:&mut [bool], i:usize)->Result<(),ExchangeError> { let slot=seen.get_mut(i).ok_or(ExchangeError::Reference)?; if *slot {return Err(ExchangeError::Ownership)} *slot=true; Ok(()) }


fn near(a:f64,b:f64)->bool {(a-b).abs()<=1e-10}
fn near3(a:[f64;3],b:[f64;3])->bool {a.iter().zip(b).all(|(x,y)|near(*x,y))}
fn point(p:Pnt3)->[f64;3] {[p.x,p.y,p.z]}
fn vector(v:Vec3)->[f64;3] {[v.x,v.y,v.z]}
fn pair(a:(f64,f64),b:(f64,f64))->bool {near(a.0,b.0)&&near(a.1,b.1)}
fn trim(c:&ExchangeCoedge, curves:&[Curve2], origin:(f64,f64),dir:(f64,f64),range:(f64,f64))->bool {
    matches!(&curves[c.pcurve],Curve2::Line{origin:o,dir:d} if pair((o.x,o.y),origin)&&pair((d.x,d.y),dir)&&pair(c.range,range))
}
fn sphere_pole(t:&ExchangeTopology,edge_id:usize,face_id:usize)->bool {
    let face=&t.faces[face_id];
    let Surface::Sphere{frame,radius}=&t.surfaces[face.surface] else {return false};
    if !face.inners.is_empty() {return false}
    let ring=&t.loops[face.outer];
    if ring.len()!=4 {return false}
    let Some(at)=ring.iter().position(|c|c.edge==edge_id) else {return false};
    let start=if ring[at].forward {at} else {(at+2)%4};
    let c:Vec<_>=(0..4).map(|i|&ring[(start+i)%4]).collect();
    let (south,seam,north)=(&t.edges[c[0].edge],&t.edges[c[1].edge],&t.edges[c[2].edge]);
    if !south.collapsed || !north.collapsed || seam.collapsed || c[1].edge!=c[3].edge || !c[0].forward || !c[1].forward || c[2].forward || c[3].forward || seam.start!=south.start || seam.end!=north.start || south.start==north.start {return false}
    let pole=|sign:f64| [frame.origin.x+sign*radius*frame.z.x,frame.origin.y+sign*radius*frame.z.y,frame.origin.z+sign*radius*frame.z.z];
    let origin=|e:&ExchangeEdge| match &t.curves3[e.curve] {Curve3::Line{origin,..}=>Some(point(*origin)),_=>None};
    if !near3(point(t.vertices[south.start].position),pole(-1.0)) || !near3(point(t.vertices[north.start].position),pole(1.0)) || !origin(south).is_some_and(|p|near3(p,pole(-1.0))) || !origin(north).is_some_and(|p|near3(p,pole(1.0))) {return false}
    let h=std::f64::consts::FRAC_PI_2; let turn=std::f64::consts::TAU;
    if !pair(south.range,(0.0,turn)) || !pair(north.range,(0.0,turn)) || !pair(seam.range,(-h,h)) {return false}
    let Curve3::Circle{frame:f,radius:r}=&t.curves3[seam.curve] else {return false};
    if !near(*r,*radius) || !near3(point(f.origin),point(frame.origin)) || !near3(vector(f.x),vector(frame.x)) || !near3(vector(f.y),vector(frame.z)) || !near3(vector(f.z),vector(-frame.y)) {return false}
    if !trim(c[0],&t.curves2,(0.0,-h),(1.0,0.0),(0.0,turn)) || !trim(c[1],&t.curves2,(turn,0.0),(0.0,1.0),(-h,h)) || !trim(c[2],&t.curves2,(0.0,h),(1.0,0.0),(0.0,turn)) || !trim(c[3],&t.curves2,(0.0,0.0),(0.0,1.0),(-h,h)) {return false}
    t.edges.iter().enumerate().all(|(i,e)| ![south.start,north.start].iter().any(|v|e.start==*v || e.end==*v) || [c[0].edge,c[1].edge,c[2].edge].contains(&i))
}

impl ExchangeTopology {
    /// 📦️ Builds a fresh, untrusted body with shared geometry and pcurves intact. This is not a solid certificate; validate geometry before publishing or importing it.
    pub fn materialize(&self)->Result<UncertifiedExchangeBody,ExchangeError> {
        let sizes=[self.vertices.len(),self.curves3.len(),self.curves2.len(),self.surfaces.len(),self.edges.len(),self.loops.len(),self.faces.len(),self.shells.len(),self.solids.len()];
        if sizes.iter().any(|&n|n==0 || n>MAX_ITEMS) || self.loops.iter().try_fold(0usize,|n,l| n.checked_add(l.len())).filter(|&n|n<=MAX_ITEMS).is_none() || self.faces.iter().try_fold(0usize,|n,f|n.checked_add(f.inners.len())).filter(|&n|n<=MAX_ITEMS).is_none() || self.shells.iter().try_fold(0usize,|n,s|n.checked_add(s.faces.len())).filter(|&n|n<=MAX_ITEMS).is_none() || self.solids.iter().try_fold(0usize,|n,s|n.checked_add(s.inners.len())).filter(|&n|n<=MAX_ITEMS).is_none() {return Err(ExchangeError::Size)}
        let mut labels=HashSet::new(); let mut max_label=0u64;
        let mut record_label=|l:PersistentLabel| -> Result<(),ExchangeError> { if !labels.insert(l.0) {return Err(ExchangeError::Label)} max_label=max_label.max(l.0); Ok(()) };
        for v in &self.vertices { if !finite(&[v.position.x,v.position.y,v.position.z]) || !valid_tol(v.tol) {return Err(ExchangeError::Number)} record_label(v.label)?; }
        for c in &self.curves3 { match c { Curve3::Line{origin,dir} if finite(&[origin.x,origin.y,origin.z,dir.x,dir.y,dir.z]) => (), Curve3::Circle{frame,radius} if valid_frame(frame) && valid_radius(*radius) => (), Curve3::Line{..}|Curve3::Circle{..}=>return Err(ExchangeError::Number), _=>return Err(ExchangeError::Unsupported) } }
        for c in &self.curves2 { match c { Curve2::Line{origin,dir} if finite(&[origin.x,origin.y,dir.x,dir.y]) => (), Curve2::Circle{center,radius} if finite(&[center.x,center.y]) && valid_radius(*radius) => (), Curve2::Line{..}|Curve2::Circle{..}=>return Err(ExchangeError::Number), _=>return Err(ExchangeError::Unsupported) } }
        for s in &self.surfaces { match s { Surface::Plane{frame} if valid_frame(frame) => (), Surface::Cylinder{frame,radius}|Surface::Sphere{frame,radius} if valid_frame(frame) && valid_radius(*radius) => (), Surface::Cone{frame,half_angle} if valid_frame(frame) && valid_radius(*half_angle) && *half_angle<std::f64::consts::FRAC_PI_2 => (), Surface::Torus{frame,major_radius,minor_radius} if valid_frame(frame) && valid_radius(*minor_radius) && valid_radius(*major_radius) && major_radius>minor_radius => (), Surface::Plane{..}|Surface::Cylinder{..}|Surface::Sphere{..}|Surface::Cone{..}|Surface::Torus{..}=>return Err(ExchangeError::Number), _=>return Err(ExchangeError::Unsupported) } }
        for e in &self.edges { if e.curve>=self.curves3.len() || e.start>=self.vertices.len() || e.end>=self.vertices.len() {return Err(ExchangeError::Reference)} if !valid_range(e.range) || !valid_tol(e.tol) {return Err(ExchangeError::Number)} match &self.curves3[e.curve] { Curve3::Line{dir,..} if e.collapsed == (dir.x==0.0 && dir.y==0.0 && dir.z==0.0) => (), Curve3::Line{..} => return Err(ExchangeError::Unsupported), _ if e.collapsed => return Err(ExchangeError::Unsupported), _ => () }; if e.collapsed && e.start!=e.end {return Err(ExchangeError::Manifold)} record_label(e.label)?; }
        for ring in &self.loops {
            if ring.is_empty() || ring.len()>MAX_ITEMS {return Err(ExchangeError::Size)}
            for c in ring { if c.edge>=self.edges.len() || c.pcurve>=self.curves2.len() {return Err(ExchangeError::Reference)} if !valid_range(c.range) {return Err(ExchangeError::Number)} }
            for i in 0..ring.len() { let a=&ring[i]; let b=&ring[(i+1)%ring.len()]; let ea=&self.edges[a.edge]; let eb=&self.edges[b.edge]; if (if a.forward {ea.end} else {ea.start}) != (if b.forward {eb.start} else {eb.end}) {return Err(ExchangeError::Loop)} }
        }
        for f in &self.faces { if f.surface>=self.surfaces.len() || f.outer>=self.loops.len() || f.inners.len()>MAX_ITEMS || f.inners.iter().any(|&i|i>=self.loops.len()) {return Err(ExchangeError::Reference)} if !valid_tol(f.tol) {return Err(ExchangeError::Number)} record_label(f.label)?; }
        for s in &self.shells { if s.faces.is_empty() || s.faces.len()>MAX_ITEMS || s.faces.iter().any(|&i|i>=self.faces.len()) {return Err(ExchangeError::Reference)} record_label(s.label)?; }
        for s in &self.solids { if s.outer>=self.shells.len() || s.inners.len()>MAX_ITEMS || s.inners.iter().any(|&i|i>=self.shells.len()) {return Err(ExchangeError::Reference)} record_label(s.label)?; }
        let next_label=max_label.checked_add(1).ok_or(ExchangeError::Label)?;
        checked_label_shift(0,next_label,labels.iter().copied()).map_err(|_|ExchangeError::Label)?;
        let (mut shell_seen,mut face_seen,mut loop_seen)=(vec![false;self.shells.len()],vec![false;self.faces.len()],vec![false;self.loops.len()]);
        let (mut edge_seen,mut vertex_seen,mut c3_seen,mut c2_seen,mut surface_seen)=(vec![false;self.edges.len()],vec![false;self.vertices.len()],vec![false;self.curves3.len()],vec![false;self.curves2.len()],vec![false;self.surfaces.len()]);
        let (mut edge_shell,mut vertex_shell)=(vec![None;self.edges.len()],vec![None;self.vertices.len()]);
        for solid in &self.solids { for &si in std::iter::once(&solid.outer).chain(&solid.inners) {
            mark(&mut shell_seen,si)?; let shell=&self.shells[si]; let mut uses:HashMap<usize,Vec<(usize,bool)>>=HashMap::new();
            for &fi in &shell.faces { mark(&mut face_seen,fi)?; let face=&self.faces[fi]; surface_seen[face.surface]=true;
                for &li in std::iter::once(&face.outer).chain(&face.inners) { mark(&mut loop_seen,li)?;
                    for c in &self.loops[li] { let e=&self.edges[c.edge];
                        bind(&mut edge_shell,c.edge,si)?; bind(&mut vertex_shell,e.start,si)?; bind(&mut vertex_shell,e.end,si)?;
                        edge_seen[c.edge]=true; vertex_seen[e.start]=true; vertex_seen[e.end]=true; c3_seen[e.curve]=true; c2_seen[c.pcurve]=true;
                        uses.entry(c.edge).or_default().push((fi,c.forward));
                    }
                }
            }
            let mut adjacency:HashMap<usize,Vec<usize>>=HashMap::new();
            for (&edge_id,pair) in &uses { if self.edges[edge_id].collapsed {if pair.len()!=1 || !sphere_pole(self,edge_id,pair[0].0) {return Err(ExchangeError::Manifold)} continue} if pair.len()!=2 || pair[0].1==pair[1].1 {return Err(ExchangeError::Manifold)} adjacency.entry(pair[0].0).or_default().push(pair[1].0); adjacency.entry(pair[1].0).or_default().push(pair[0].0); }
            let mut visited=HashSet::new(); let mut queue=VecDeque::from([shell.faces[0]]);
            while let Some(fi)=queue.pop_front() { if visited.insert(fi) { if let Some(neighbors)=adjacency.get(&fi) {queue.extend(neighbors.iter().copied())} } }
            if visited.len()!=shell.faces.len() {return Err(ExchangeError::Disconnected)}
        }}
        if [&shell_seen,&face_seen,&loop_seen,&edge_seen,&vertex_seen,&c3_seen,&c2_seen,&surface_seen].iter().any(|v|v.iter().any(|x|!*x)) {return Err(ExchangeError::Unreachable)}
        let mut body=Body::new(); body.labels=LabelSource::from_next(next_label);
        let vertices:Vec<_>=self.vertices.iter().cloned().map(|v|body.vertices.insert(v)).collect();
        let curves3:Vec<_>=self.curves3.iter().cloned().map(|v|body.curves3.insert(v)).collect();
        let curves2:Vec<_>=self.curves2.iter().cloned().map(|v|body.curves2.insert(v)).collect();
        let surfaces:Vec<_>=self.surfaces.iter().cloned().map(|v|body.surfaces.insert(v)).collect();
        let edges:Vec<_>=self.edges.iter().map(|e|body.edges.insert(Edge{curve:curves3[e.curve],range:e.range,v0:vertices[e.start],v1:vertices[e.end],tol:e.tol,label:e.label})).collect();
        let loops:Vec<_>=self.loops.iter().map(|ring| {
            let members:Vec<_>=ring.iter().map(|c|(edges[c.edge],c.forward)).collect();
            let id=make_loop(&mut body,ArenaId::from_raw(0,0),&members);
            for (coedge,c) in body.loop_coedges(id).into_iter().zip(ring) { let target=body.coedges.get_mut(coedge).expect("new coedge"); target.pcurve=Some(curves2[c.pcurve]); target.prange=c.range; }
            id
        }).collect();
        let faces:Vec<_>=self.faces.iter().map(|f| {
            let outer=loops[f.outer]; let inners:Vec<_>=f.inners.iter().map(|&i|loops[i]).collect();
            let id=body.faces.insert(Face{surface:surfaces[f.surface],outer:Some(outer),inners:inners.clone(),flipped:f.flipped,tol:f.tol,label:f.label});
            for l in std::iter::once(&outer).chain(&inners) {body.loops.get_mut(*l).expect("new loop").face=id;} id
        }).collect();
        let shells:Vec<_>=self.shells.iter().map(|s|body.shells.insert(Shell{faces:s.faces.iter().map(|&i|faces[i]).collect(),label:s.label})).collect();
        for s in &self.solids {body.solids.insert(Solid{outer:shells[s.outer],inners:s.inners.iter().map(|&i|shells[i]).collect(),label:s.label});}
        Ok(UncertifiedExchangeBody { body })
    }
}

#[cfg(test)]
#[path="tests.rs"]
mod tests;
