extern crate self as semio_renderer_wgpu_scene_canvas2d;
extern crate self as semio_renderer_wgpu_scene_state;
extern crate self as semio_ui_theme;
extern crate self as semio_ui_wgpu_hosting;

use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller, RetainedCloneGrant, RetainedCloneProgress};
use semio_framework_value::{RetainedAllocationEffect, ValueError};
use scene_slots::{SceneFrameOutput,SceneSlot};
use geometry::Rect;
use canvas_mounted_source_acquire::CanvasMountedSourceClaim;
use std::mem::size_of;

pub mod geometry { #[derive(Clone,Copy)] pub struct Rect(pub f32); }
pub mod canvas_mounted_source_acquire {
    #[derive(Clone,Copy,Debug,PartialEq,Eq)]
    pub struct CanvasMountedSourceClaim {pub node:u64,pub document:u64,pub window_generation:u64,pub document_generation:u64,pub component_generation:u64,pub content_revision:u64}
}
pub mod scene_slots {
    use super::*;
    pub struct SceneSlot<'a>{pub node:u64,pub document_id:Option<u64>,pub component_generation:u64,pub content_revision:u64,pub marker:&'a ()}
    #[derive(Default)] pub struct SceneFrameOutput(pub Option<Box<CanvasMountedFrameEffects>>);
    impl SceneFrameOutput {pub fn can_install(&self)->bool{self.0.is_none()}}
}

pub struct CanvasGroupPainter;
pub struct CanvasSceneUpdate {
    owner: Option<String>,
}
impl CanvasSceneUpdate {
    pub fn next_close_demand(&self)->Option<RetainedCloneGrant>{
        self.owner.as_ref().map(|owner|RetainedCloneGrant{maximum_items:1,maximum_release_bytes:owner.capacity(),maximum_depth:1,..Default::default()})
    }
    pub fn close_step(&mut self, grant:RetainedCloneGrant)->Option<RetainedCloneProgress>{
        let capacity=self.owner.as_ref()?.capacity();
        if grant.maximum_release_bytes<capacity {return None;}
        self.owner=None;
        Some(RetainedCloneProgress{copied_items:1,released_bytes:capacity,..Default::default()})
    }
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum CanvasMountedInstallStep{Pending,Installed,Stale,Refused}
pub trait CanvasMountedPayload:Send {
    fn source_claim(&self)->CanvasMountedSourceClaim;
    fn acceptance_update_mut(&mut self)->Option<&mut CanvasSceneUpdate>;
    fn next_close_demand(&self)->RetainedCloneGrant;
    fn close_step(&mut self, grant:RetainedCloneGrant)->(bool,RetainedCloneProgress);
}
struct Payload(CanvasMountedSourceClaim,CanvasSceneUpdate,String);
impl CanvasMountedPayload for Payload {
    fn source_claim(&self)->CanvasMountedSourceClaim{self.0}
    fn acceptance_update_mut(&mut self)->Option<&mut CanvasSceneUpdate>{Some(&mut self.1)}
    fn next_close_demand(&self)->RetainedCloneGrant{
        RetainedCloneGrant {maximum_items:1,maximum_release_bytes:self.2.capacity(),maximum_depth:1,..Default::default()}
    }
    fn close_step(&mut self, grant:RetainedCloneGrant)->(bool,RetainedCloneProgress){
        let release=self.2.capacity();
        assert!(grant.maximum_release_bytes>=release);
        drop(std::mem::take(&mut self.2));
        (true,RetainedCloneProgress{copied_items:1,released_bytes:release,..Default::default()})
    }
}
pub struct CanvasMountedFrameEffects(pub Option<Box<dyn CanvasMountedPayload>>);
pub struct CanvasMountedPainterSlot(Option<Box<Payload>>);

fn quote(effect:&mut RetainedAllocationEffect<'_>,bytes:usize)->Result<bool,ValueError>{
    if effect.grant().maximum_copy_bytes<bytes||effect.grant().maximum_items==0{return Ok(false);}
    effect.performed(1)
}
fn reserve<T>(value:T,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<(Box<T>,RetainedCloneProgress)>,ValueError>{
    let bytes=size_of::<T>();
    if effect.grant().maximum_capacity_bytes<bytes||!quote(effect,bytes)? {return Ok(None);}
    *effect.actual()=Some(bytes);
    Ok(Some((Box::new(value),RetainedCloneProgress{copied_items:1,copied_bytes:bytes,retained_capacity_bytes:bytes,..Default::default()})))
}
pub fn reserve_canvas_mounted_container(effect:&mut RetainedAllocationEffect<'_>)->Result<Option<(Box<CanvasMountedFrameEffects>,RetainedCloneProgress)>,ValueError>{
    reserve(CanvasMountedFrameEffects(None),effect)
}
pub fn install_mounted_canvas_payload(
    output:&mut SceneFrameOutput,spare:&mut Option<Box<CanvasMountedFrameEffects>>,pending:&mut Option<Box<dyn CanvasMountedPayload>>,
    _: &SceneSlot<'_>,_:&str,_:u64,effect:&mut RetainedAllocationEffect<'_>,
)->Result<(CanvasMountedInstallStep,RetainedCloneProgress),ValueError>{
    let bytes=size_of::<Option<Box<dyn CanvasMountedPayload>>>();
    if !quote(effect,bytes)?{return Ok((CanvasMountedInstallStep::Pending,Default::default()));}
    if output.0.is_none(){output.0=spare.take();}
    output.0.as_mut().unwrap().0=pending.take();
    Ok((CanvasMountedInstallStep::Installed,RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()}))
}
impl CanvasMountedPainterSlot {
    pub fn reserve_original(effect:&mut RetainedAllocationEffect<'_>)->Result<Option<(Self,RetainedCloneProgress)>,ValueError>{
        Ok(reserve(Payload(CLAIM,CanvasSceneUpdate{owner:None},String::new()),effect)?.map(|(owner,p)|(Self(Some(owner)),p)))
    }
    pub fn fill_original(
        &mut self,painter:&mut Option<CanvasGroupPainter>,update:&mut Option<CanvasSceneUpdate>,
        hit:&mut Option<String>,claim:&mut Option<CanvasMountedSourceClaim>,_:Rect,effect:&mut RetainedAllocationEffect<'_>,
    )->Result<Option<(Box<dyn CanvasMountedPayload>,RetainedCloneProgress)>,ValueError>{
        let bytes=size_of::<Payload>();
        if !quote(effect,bytes)?{return Ok(None);}
        let mut payload=self.0.take().unwrap();
        *payload=Payload(claim.take().unwrap(),update.take().unwrap(),hit.take().unwrap());
        painter.take().unwrap();
        Ok(Some((payload,RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})))
    }
    pub fn close_original(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<(bool,RetainedCloneProgress),ValueError>{
        let size=size_of::<Payload>();
        if effect.grant().maximum_release_bytes<size||!quote(effect,0)?{return Ok((false,Default::default()));}
        self.0=None;
        Ok((true,RetainedCloneProgress{copied_items:1,released_bytes:size,..Default::default()}))
    }
}
use handoff::{CanvasMountedHandoff,CanvasMountedHandoffTarget};
const STOCK:RetainedCloneGrant=RetainedCloneGrant{maximum_items:1<<20,maximum_copy_bytes:1<<24,maximum_capacity_bytes:1<<24,maximum_release_bytes:1<<24,maximum_depth:128};
const CLAIM:CanvasMountedSourceClaim=CanvasMountedSourceClaim{node:3,document:4,window_generation:5,document_generation:6,component_generation:7,content_revision:8};
fn caller()->OriginalJobFixtureCaller{OriginalJobFixtureCaller::admit(OperationId(91),Generation(9),STOCK,||Some(0),u64::MAX,1<<22)}
fn target<'a>(slot:&'a SceneSlot<'a>,generation:u64)->CanvasMountedHandoffTarget<'a>{
    CanvasMountedHandoffTarget{slot,window_id:"edit",window_generation:5,document_generation:generation,bounds:Rect(80.0)}
}
fn fixture_slot()->SceneSlot<'static>{SceneSlot{node:3,document_id:Some(4),component_generation:7,content_revision:8,marker:&()}}
#[test]
fn original_handoff_moves_only_after_current_slot_and_grants(){
    let mut job=caller();
    let mut handoff=CanvasMountedHandoff::default();
    let mut output=SceneFrameOutput::default();
    let mut painter=Some(CanvasGroupPainter);
    let mut update=Some(CanvasSceneUpdate{owner:Some("host".into())});
    let mut hit=Some("host".into());
    let mut claim=Some(CLAIM);
    let slot=fixture_slot();
    let mut step=|job:&mut OriginalJobFixtureCaller,grant,generation|{
        job.turn(grant,|cx|handoff.advance_original_step(target(&slot,generation),&mut output,&mut painter,&mut update,&mut hit,&mut claim,cx)).unwrap()
    };
    let no_capacity=RetainedCloneGrant{maximum_capacity_bytes:0,..STOCK};
    let no_copy=RetainedCloneGrant{maximum_copy_bytes:0,..STOCK};
    assert_eq!(step(&mut job,no_capacity,6),(CanvasMountedInstallStep::Pending,false));
    assert_eq!(step(&mut job,STOCK,6),(CanvasMountedInstallStep::Pending,true));
    assert_eq!(step(&mut job,no_copy,6),(CanvasMountedInstallStep::Pending,false));
    assert_eq!(step(&mut job,STOCK,6),(CanvasMountedInstallStep::Pending,true));
    assert_eq!(step(&mut job,STOCK,7),(CanvasMountedInstallStep::Stale,false));
    assert_eq!(step(&mut job,no_capacity,6),(CanvasMountedInstallStep::Pending,false));
    assert_eq!(step(&mut job,STOCK,6),(CanvasMountedInstallStep::Pending,true));
    assert_eq!(step(&mut job,no_copy,6),(CanvasMountedInstallStep::Pending,false));
    assert_eq!(step(&mut job,STOCK,6),(CanvasMountedInstallStep::Installed,true));
    assert!(painter.is_none()&&update.is_none()&&hit.is_none()&&claim.is_none());
    assert_eq!(output.0.as_ref().unwrap().0.as_ref().unwrap().source_claim(),CLAIM);
    assert!(handoff.terminal_is_empty());
    job.retire(STOCK);
}
#[test]
fn stale_private_payload_and_spare_can_retire_under_original_grant(){
    let mut job=caller();
    let mut handoff=CanvasMountedHandoff::default();
    let mut output=SceneFrameOutput::default();
    let mut painter=Some(CanvasGroupPainter);
    let mut update=Some(CanvasSceneUpdate{owner:Some("host".into())});
    let mut hit=Some("host".into());
    let mut claim=Some(CLAIM);
    let slot=fixture_slot();
    for _ in 0..3 {
        let(state,changed)=job.turn(STOCK,|cx|handoff.advance_original_step(target(&slot,6),&mut output,&mut painter,&mut update,&mut hit,&mut claim,cx)).unwrap();
        assert_eq!((state,changed),(CanvasMountedInstallStep::Pending,true));
    }
    let no_release=RetainedCloneGrant{maximum_release_bytes:0,..STOCK};
    assert_eq!(job.turn(no_release,|cx|handoff.close_original_step(cx)).unwrap(),(false,false));
    for _ in 0..5{
        if job.turn(STOCK,|cx|handoff.close_original_step(cx)).unwrap().0 {break}
    }
    assert!(handoff.terminal_is_empty()&&output.can_install());
    job.retire(STOCK);
}
