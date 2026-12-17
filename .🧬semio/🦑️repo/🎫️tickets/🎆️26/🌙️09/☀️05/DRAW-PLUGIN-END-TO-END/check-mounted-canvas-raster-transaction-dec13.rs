
extern crate self as semio_renderer_wgpu_scene_canvas2d;
extern crate self as semio_renderer_wgpu_scene_state;
extern crate self as semio_renderer_wgpu_ui_engine;

use frame::{MountedCanvasRasterStep, MountedCanvasRasters};
use semio_framework_job::{
    Generation, InteractiveJobCloseStep, OperationId, OriginalJobFixtureCaller, OriginalTurnFailure,
    RetainedCloneGrant, RetainedCloneProgress, StepContext,
};
use semio_framework_value::{RetainedAllocationEffect, RetirementDemand, ValueError};

#[derive(Debug)]
pub enum CanvasSceneAdmission { Invalid, Stale }

pub struct CanvasRasterRequests { fail: bool }
pub struct PreparedRenderInput { preview_generation: u64, admitted: usize }
#[derive(Clone, Copy)]
pub struct InputCandidate(pub u64);
pub struct FrameEffects { raster: Option<CanvasRasterRequests>, awaiting: bool, accepted: bool }

impl FrameEffects {
    fn is_empty(&self) -> bool { self.raster.is_none() && !self.awaiting && !self.accepted }
}

pub struct AppFrameAfterChrome {
    input_candidate: Option<InputCandidate>,
    resource_input: Option<PreparedRenderInput>,
    frame_effects: FrameEffects,
}

pub mod scene_interaction {
    use super::*;
    pub struct CanvasMountedRasterLease(pub u64);
    pub enum CanvasMountedRasterTake {
        Pending,
        Complete,
        Requests { owner: CanvasMountedRasterLease, collector: CanvasRasterRequests, progress: RetainedCloneProgress },
    }
    pub fn take_mounted_canvas_raster_requests(
        effects: &mut FrameEffects, witness: u64, grant: RetainedCloneGrant,
    ) -> Result<CanvasMountedRasterTake,CanvasSceneAdmission> {
        if effects.raster.is_none() { return Ok(CanvasMountedRasterTake::Complete); }
        if grant.maximum_items == 0 || grant.maximum_copy_bytes < 16 || grant.maximum_depth == 0 {
            return Ok(CanvasMountedRasterTake::Pending);
        }
        let collector=effects.raster.take().unwrap();
        effects.awaiting=true;
        Ok(CanvasMountedRasterTake::Requests {
            owner: CanvasMountedRasterLease(witness), collector, progress: RetainedCloneProgress {
                copied_items: 1, copied_bytes: 16, ..Default::default()
            },
        })
    }
    pub fn acknowledge_mounted_canvas_rasters(
        effects: &mut FrameEffects, owner: &CanvasMountedRasterLease, witness: u64, grant: RetainedCloneGrant,
    ) -> Result<Option<RetainedCloneProgress>, CanvasSceneAdmission> {
        if owner.0 != witness { return Err(CanvasSceneAdmission::Stale); }
        if !effects.awaiting { return Err(CanvasSceneAdmission::Invalid); }
        if grant.maximum_items == 0 || grant.maximum_depth == 0 { return Ok(None); }
        effects.awaiting=false;
        effects.accepted=true;
        Ok(Some(RetainedCloneProgress { copied_items: 1, ..Default::default() }))
    }
}

pub struct FrameCanvasRasterConversion {
    generation: u64,
    collector: Option<CanvasRasterRequests>,
    admitted: bool,
    closing: bool,
}
pub enum FrameCanvasRasterStep {
    Pending(RetainedCloneProgress),
    Complete,
    Fault(&'static str,RetainedCloneProgress),
    Unreconciled(RetainedCloneProgress,u128),
}

impl FrameCanvasRasterConversion {
    pub fn new(collector: CanvasRasterRequests, generation: u64) -> Self {
        Self { generation, collector: Some(collector), admitted: false, closing: false }
    }
    pub fn terminal_is_empty(&self) -> bool { self.collector.is_none() }
    pub fn begin_close(&mut self) { self.closing=true; }
    pub fn next_demand(&mut self, _: &PreparedRenderInput, _: usize) -> Result<Option<RetirementDemand>,ValueError> {
        Ok(Some(RetirementDemand { copy_bytes: 8, depth: 1, ..Default::default() }))
    }
    pub fn next_turn_work(&mut self, _: usize) -> Result<u64,ValueError> { Ok(5) }
    pub fn next_close_demand(&mut self, _: usize) -> Result<RetirementDemand,ValueError> {
        Ok(RetirementDemand { copy_bytes: 64, depth: 1, ..Default::default() })
    }
    pub fn step(&mut self,input:&mut PreparedRenderInput,effect:&mut RetainedAllocationEffect<'_>)->FrameCanvasRasterStep {
        assert_eq!(input.preview_generation,self.generation);
        assert_eq!(effect.remaining_work_units().unwrap(),5);
        if self.admitted {
            self.collector=None;
            return FrameCanvasRasterStep::Complete;
        }
        assert!(effect.performed(1).unwrap());
        let progress=RetainedCloneProgress { copied_items: 1, copied_bytes: 8, ..Default::default() };
        if self.collector.as_ref().unwrap().fail {
            return FrameCanvasRasterStep::Fault("decoder refused fixture",progress);
        }
        input.admitted+=1;
        self.admitted=true;
        FrameCanvasRasterStep::Pending(progress)
    }
    pub fn close_step(&mut self,effect:&mut RetainedAllocationEffect<'_>)->FrameCanvasRasterStep {
        assert!(self.closing && effect.grant().maximum_copy_bytes>=64);
        assert!(effect.performed(1).unwrap());
        self.collector=None;
        FrameCanvasRasterStep::Pending(RetainedCloneProgress { copied_items:1,copied_bytes:64,..Default::default() })
    }
}

fn frame_inline_gate(grant:RetainedCloneGrant,_:usize)->Result<Option<InteractiveJobCloseStep>,ValueError> {
    Ok((grant.maximum_items==0 || grant.maximum_depth==0).then_some(InteractiveJobCloseStep::Pending { progress: Default::default() }))
}
fn frame_inline_progress(_:usize)->Result<InteractiveJobCloseStep,ValueError> {
    Ok(InteractiveJobCloseStep::Pending { progress: RetainedCloneProgress { copied_items:1,..Default::default() } })
}
fn frame_receive_close(step:Result<InteractiveJobCloseStep,ValueError>,cx:&mut StepContext<'_>)->Result<InteractiveJobCloseStep,OriginalTurnFailure> {
    let step=step?;
    cx.consume_retained(step.progress())?;
    if step.progress().copied_items!=0 { cx.consume_fuel(1); }
    Ok(step)
}

const STOCK:RetainedCloneGrant=RetainedCloneGrant {
    maximum_items:65536,maximum_copy_bytes:1<<24,maximum_capacity_bytes:1<<22,maximum_release_bytes:1<<22,maximum_depth:64,
};
const GRANT:RetainedCloneGrant=RetainedCloneGrant {
    maximum_items:1,maximum_copy_bytes:4096,maximum_capacity_bytes:4096,maximum_release_bytes:4096,maximum_depth:8,
};
const TIGHT:RetainedCloneGrant=RetainedCloneGrant { maximum_copy_bytes:0,..GRANT };
fn caller()->OriginalJobFixtureCaller {
    OriginalJobFixtureCaller::admit(OperationId(91),Generation(9),STOCK,||Some(0),u64::MAX,1<<20)
}
fn frame(fail:bool)->AppFrameAfterChrome {
    AppFrameAfterChrome {
        input_candidate:Some(InputCandidate(17)), resource_input:Some(PreparedRenderInput { preview_generation:11,admitted:0 }),
        frame_effects:FrameEffects { raster:Some(CanvasRasterRequests{fail}),awaiting:false,accepted:false },
    }
}
fn turn(caller:&mut OriginalJobFixtureCaller, owner:&mut MountedCanvasRasters, frame:&mut AppFrameAfterChrome, grant:RetainedCloneGrant)->Result<MountedCanvasRasterStep,OriginalTurnFailure>{
    caller.turn(grant,|cx|owner.step(frame,cx))
}
fn close(caller:&mut OriginalJobFixtureCaller,owner:&mut MountedCanvasRasters){
    for _ in 0..8 {
        if owner.terminal_is_empty(){break}
        caller.turn(GRANT,|cx|owner.close_step(cx)).unwrap();
    }
    assert!(owner.terminal_is_empty());
}

#[test]
fn private_conversion_and_receipts_precede_lease_acknowledgement() {
    let mut caller=caller();
    let mut frame=frame(false);
    let mut mounted=MountedCanvasRasters::default();
    assert!(matches!(turn(&mut caller,&mut mounted,&mut frame,TIGHT),Ok(MountedCanvasRasterStep::Pending)));
    assert!(frame.frame_effects.raster.is_some());
    assert!(mounted.terminal_is_empty());
    assert!(matches!(turn(&mut caller,&mut mounted,&mut frame,GRANT),Ok(MountedCanvasRasterStep::Pending)));
    assert!(frame.frame_effects.awaiting);
    assert_eq!(caller.receipt().copied_items,1);
    let underfunded = RetainedCloneGrant { maximum_copy_bytes: 7, ..GRANT };
    assert!(matches!(turn(&mut caller,&mut mounted,&mut frame,underfunded),Ok(MountedCanvasRasterStep::Pending)));
    assert_eq!(frame.resource_input.as_ref().unwrap().admitted,0);
    assert_eq!(caller.receipt().copied_bytes,0);
    caller.turn(GRANT, |cx| cx.with_original_work_loan(4, u64::MAX, |cx| {
        assert!(matches!(mounted.step(&mut frame,cx)?,MountedCanvasRasterStep::Pending));
        Ok(())
    })).unwrap();
    assert_eq!(frame.resource_input.as_ref().unwrap().admitted,0);
    assert_eq!(caller.receipt().copied_bytes,0);

    assert!(matches!(turn(&mut caller,&mut mounted,&mut frame,GRANT),Ok(MountedCanvasRasterStep::Pending)));
    assert_eq!(caller.receipt().copied_bytes,8);
    assert_eq!(frame.resource_input.as_ref().unwrap().admitted,1);
    assert!(!frame.frame_effects.accepted);
    assert!(matches!(turn(&mut caller,&mut mounted,&mut frame,GRANT),Ok(MountedCanvasRasterStep::Pending)));
    assert!(frame.frame_effects.awaiting);
    assert!(matches!(turn(&mut caller,&mut mounted,&mut frame,GRANT),Ok(MountedCanvasRasterStep::Pending)));
    assert!(frame.frame_effects.accepted);
    assert!(matches!(turn(&mut caller,&mut mounted,&mut frame,GRANT),Ok(MountedCanvasRasterStep::Ready)));
    assert!(mounted.finished() && mounted.terminal_is_empty());
    caller.retire(STOCK);
}

#[test]
fn obsolete_input_and_failed_decode_keep_the_collector_until_close() {
    let mut caller=caller();
    let mut candidate=frame(true);
    let mut mounted=MountedCanvasRasters::default();
    turn(&mut caller,&mut mounted,&mut candidate,GRANT).unwrap();
    assert!(turn(&mut caller,&mut mounted,&mut candidate,GRANT).is_err());
    assert_eq!(caller.receipt().copied_bytes,8);
    caller.turn(GRANT,|cx|mounted.close_step(cx)).unwrap();
    assert!(!mounted.terminal_is_empty());
    caller.turn(TIGHT,|cx|mounted.close_step(cx)).unwrap();
    assert!(!mounted.terminal_is_empty());
    close(&mut caller,&mut mounted);
    assert!(!candidate.frame_effects.accepted);

    let mut candidate=frame(false);
    let mut mounted=MountedCanvasRasters::default();
    for _ in 0..3 { turn(&mut caller,&mut mounted,&mut candidate,GRANT).unwrap(); }
    candidate.input_candidate=Some(InputCandidate(18));
    assert!(matches!(turn(&mut caller,&mut mounted,&mut candidate,GRANT),Ok(MountedCanvasRasterStep::Superseded)));
    assert!(!candidate.frame_effects.accepted);
    close(&mut caller,&mut mounted);
    caller.retire(STOCK);
}
