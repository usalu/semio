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
extern crate self as semio_plugin;
extern crate self as semio_s_spatial_kernel_semio_session;
pub use glb_export::NativeGlbExport;
#[derive(Debug)] pub struct Fault;
impl From<&str> for Fault { fn from(_: &str) -> Self { Self } }
impl From<Fault> for semio_framework_job::OriginalTurnFailure { fn from(_: Fault) -> Self { ValueError::invariant("mock fault").into() } }
fn module_value_fault(_: ValueError) -> Fault { Fault }
const ACTION_EXPORT_PREVIEW_GLB: &str = "exportPreviewGlb";
const SOLID_EXPORT_DEFLECTION: f64 = 0.1;
pub struct PreviewCache { pub key: String, pub handles: Vec<(String,String)> }
pub struct Session;
impl Session {
 pub fn certified_solid_depth(&self,_:&str)->Result<usize,ValueError>{Ok(1)}
 pub fn plan_glb_export(&self,_:&str,_:f64)->Result<NativeGlbExport,ValueError>{unimplemented!()}
 pub fn glb_export_demand(&self,_:&str,_:&NativeGlbExport,_:usize)->Result<RetirementDemand,ValueError>{unimplemented!()}
 pub fn step_glb_export(&self,_:&str,_:&mut NativeGlbExport,_:&mut [u8],_:&mut RetainedAllocationEffect<'_>)->Result<(bool,RetainedCloneProgress),ValueError>{unimplemented!()}
}
pub struct ModuleGeometryOwner {pub preview:Option<PreviewCache>,pub preview_phase:u8,pub active_preview_key:String,pub session:Session}
pub struct ArtifactInstanceOperationOwnerHandle;
impl ArtifactInstanceOperationOwnerHandle {pub fn with_mut<T:'static,R>(&self,_:impl FnOnce(&mut T)->Result<R,Fault>)->Result<R,Fault>{unimplemented!()}}
pub struct ModuleApp; pub struct ModuleRenderPayload; pub struct Command; pub struct InteractionState; pub struct ArtifactOwnedToolJobContext<T>(std::marker::PhantomData<T>);
pub struct ArtifactCommandInputs<'a,T>(std::marker::PhantomData<(&'a (),T)>);
#[derive(Default)] pub struct Ephemeral;
pub enum ArtifactCommandWorkStep<T> { Pending{stage:&'static str,preview:&'static [u8]}, Progress{stage:&'static str,preview:&'static [u8]}, CompleteDownload{download:app::ArtifactDownloadOutput,ephemeral:Ephemeral}, Phantom(std::marker::PhantomData<T>) }
pub trait ArtifactCommandWork<T> {
 fn tool_id(&self)->&'static str;
 fn extent(&self,c:&Command,s:&ModuleRenderPayload,i:&InteractionState,x:Option<&ArtifactOwnedToolJobContext<T>>)->Option<usize>;
 fn terminal_frame_release_bytes(&self)->Option<usize>;
 fn receive_original_output_chunks(&mut self,c:&mut Option<app::ArtifactOutputChunks>,x:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>;
 fn work_demands(&self,i:&ArtifactCommandInputs<'_,T>,c:usize)->Result<RetirementDemand,ValueError>;
 fn step(&mut self,i:&ArtifactCommandInputs<'_,T>,x:&mut semio_framework_job::StepContext<'_>)->Result<ArtifactCommandWorkStep<T>,semio_framework_job::OriginalTurnFailure>;
 fn begin_close(&mut self);
 fn next_close_copy_byte_demand(&self)->Result<usize,ValueError>;
 fn next_close_capacity_byte_demand(&self,c:usize)->Result<usize,ValueError>;
 fn next_close_release_byte_demand(&self)->Result<usize,ValueError>;
 fn next_close_depth_demand(&self)->Result<usize,ValueError>;
 fn close_step(&mut self,x:&mut semio_framework_job::StepContext<'_>)->Result<semio_framework_job::InteractiveJobCloseStep,semio_framework_job::OriginalTurnFailure>;
 fn terminal_is_empty(&self)->bool;
}
pub mod app {
 use super::*;
 pub struct ArtifactOutputChunks; semio_framework_value::artifact_retire_leaf!(ArtifactOutputChunks);
 impl ArtifactOutputChunks {
  pub const CHUNK_BYTES:usize=4096;
  pub fn original_push_demands()->RetirementDemand{Default::default()}
  pub fn next_original_push_demands(&self)->Option<RetirementDemand>{Some(Default::default())}
  pub fn original_seal_demands()->RetirementDemand{Default::default()}
  pub fn push_original(&self,_:&mut Option<Vec<u8>>,_:Option<&()>,_:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{Ok(true)}
  pub fn seal_original(&self,_:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{Ok(true)}
 }
 pub struct ArtifactDownloadOutput;
 impl ArtifactDownloadOutput {pub fn new(_:impl Into<String>,_:impl Into<String>,_:Option<String>,_:ArtifactOutputChunks)->Result<Self,Fault>{Ok(Self)}}
}
#[path = "/Users/ueli/Documents/semio/✏️s/🔌️plugins/📖️playbook/🧩️extensions/🌀️procedural/📤️glb-preview/🦀️.rs"] mod glb_preview;
