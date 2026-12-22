extern crate self as semio_framework_3d_brep_curve;
extern crate self as semio_framework_3d_brep_engine;
extern crate self as semio_framework_3d_brep_engine_session_cursors;
extern crate self as semio_framework_3d_brep_representation;
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneProgress,RetirementDemand,ValueError};
use semio_framework_value::retirement::RetireOwned;
#[derive(Clone,Copy)] pub struct Point {pub x:f64,pub y:f64,pub z:f64}
impl std::ops::Mul<f64> for Point {type Output=Point;fn mul(self,v:f64)->Point {Point{x:self.x*v,y:self.y*v,z:self.z*v}}}
pub struct Frame {pub origin:Point,pub x:Point,pub y:Point}
pub struct Knots {pub degree:usize,pub knots:Vec<f64>}
pub enum Curve3 {Line{origin:Point,dir:Point},Circle{frame:Frame,radius:f64},Ellipse{frame:Frame,major_radius:f64,minor_radius:f64},Nurbs{knots:Knots,controls:Vec<Point>,weights:Vec<f64>}}
pub mod arena {pub trait ArenaId {fn raw_index(self)->u32;}}
#[derive(Clone,Copy)] pub struct Id; impl arena::ArenaId for Id {fn raw_index(self)->u32{0}}
pub struct Label(pub u64);pub struct Edge {pub curve:Id,pub range:(f64,f64),pub label:Label}
static EDGE:Edge=Edge{curve:Id,range:(0.0,1.0),label:Label(7)};
static CURVE:Curve3=Curve3::Line{origin:Point{x:0.0,y:0.0,z:0.0},dir:Point{x:1.0,y:0.0,z:0.0}};
pub struct EdgeStore;impl EdgeStore {pub fn get(&self,_:Id)->Option<&Edge>{Some(&EDGE)} pub fn next_slot_depth_demand(&self,_:usize)->Result<usize,ValueError>{Ok(1)}}
pub struct CurveStore;impl CurveStore {pub fn get(&self,_:Id)->Option<&Curve3>{Some(&CURVE)} pub fn next_slot_depth_demand(&self,_:usize)->Result<usize,ValueError>{Ok(1)}}
pub struct Body {pub edges:EdgeStore,pub curves3:CurveStore}
pub struct Brep {pub body:Body}
impl Brep {pub fn original_validation_is_certified(&self,_:&str)->Result<bool,ValueError>{Ok(true)} pub fn preview_validation_revision(&self)->u64{1} pub fn certified_solid_depth(&self,_:&str)->Result<usize,ValueError>{Ok(1)} pub fn tessellation_body(&self)->&Body{&self.body}}
pub struct Set;impl Set {pub fn len(&self)->usize{1} pub fn ranked(&self,index:usize)->Option<(&Id,())>{static ID:Id=Id; (index==0).then_some((&ID,()))} pub fn next_rank_depth_demand(&self,_:usize)->Result<usize,ValueError>{Ok(1)}}
pub struct Edges(pub Set);pub struct Scope {pub edges:Edges} static SCOPE: Scope=Scope{edges:Edges(Set)};
pub struct PreviewReach;impl PreviewReach {pub fn new(_:u64)->Self{Self} pub fn done(&self)->bool{true} pub fn scope(&self)->&Scope{&SCOPE} pub fn demand(&self,_:&Brep,_:&str,_:usize)->Result<RetirementDemand,ValueError>{Ok(Default::default())} pub fn step(&mut self,_:&Brep,_:&str,_:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneProgress,ValueError>{Ok(Default::default())}}
impl RetireOwned for PreviewReach {type RetirementCursor=<usize as RetireOwned>::RetirementCursor; fn retirement_seed(self)->Self::RetirementCursor {0usize.retirement_seed()} fn controlled_retirement_supported()->bool {true}}
#[path = "/Users/ueli/Documents/semio/✏️s/🔨️modules/🌐️spatial-kernel/⚙️engine/🧠️semio/🌊️session/📤️mesh-export/🧊️certified-payload/🦀️.rs"] mod producer;

extern crate self as semio_framework_mesh_engine;
pub struct MeshData {pub positions:Vec<f32>,pub normals:Vec<f32>,pub uvs:Vec<f32>,pub indices:Vec<u32>}
pub mod io { pub mod binary { pub const EMPTY_SCENE_JSON:&[u8]=br#"{\"asset\":{\"version\":\"2.0\"}}"#; #[path = "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏗️mesh-engine/🚪️io/💾️binary/🧊️stream/🦀️.rs"] pub mod stream; }}
pub enum MeshTextFormat {Obj}
pub use producer::CertifiedBrepPayload;
pub struct NativeMeshExport {pub mesh:Option<MeshData>}
impl NativeMeshExport {pub fn plan(_:&Brep,_:&str,_:f64,_:MeshTextFormat)->Result<Self,ValueError>{Ok(Self{mesh:Some(MeshData{positions:vec![0.0,0.0,0.0,1.0,0.0,0.0,0.0,1.0,0.0],normals:vec![0.0,0.0,1.0,0.0,0.0,1.0,0.0,0.0,1.0],uvs:vec![],indices:vec![0,1,2]})})} fn check(&self,_:&Brep,_:&str)->Result<(),ValueError>{Ok(())} pub fn demand(&self,_:&Brep,_:&str)->Result<RetirementDemand,ValueError>{Ok(Default::default())} pub fn step(&mut self,_:&Brep,_:&str,_:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneProgress,ValueError>{Ok(Default::default())}}
impl RetireOwned for NativeMeshExport {type RetirementCursor=<usize as RetireOwned>::RetirementCursor; fn retirement_seed(self)->Self::RetirementCursor {0usize.retirement_seed()} fn controlled_retirement_supported()->bool{true}}
#[path = "/Users/ueli/Documents/semio/✏️s/🔨️modules/🌐️spatial-kernel/⚙️engine/🧠️semio/🌊️session/📤️mesh-export/🧊️glb-export/🦀️.rs"] mod glb_export;

fn main(){
 use semio_framework_job::OriginalRetirementPump;use semio_framework_value::RetainedCloneGrant;
 let kernel=Brep{body:Body{edges:EdgeStore,curves3:CurveStore}};let handle="a".repeat(64);let mut job=glb_export::NativeGlbExport::plan(&kernel,&handle,0.1).unwrap();
 let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:1<<16,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:256};let mut bytes=Vec::new();
 for _ in 0..100_000 {let mut byte=[0];let (result,_)=OriginalRetirementPump::new().turn(1<<16,1<<20,||Some(1),grant).unwrap().with_effect(|effect|job.step(&kernel,&handle,&mut byte,effect)).unwrap().unwrap();let (written,progress)=result.unwrap();assert!(progress.fits(grant));if written {bytes.push(byte[0]);}if job.ready(){break;}}
 assert!(job.ready());std::fs::write(std::env::args().nth(1).unwrap(),bytes).unwrap();
}
