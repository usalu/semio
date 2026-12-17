//! 🏗️ Drives one mounted Canvas scene from its retained slot to the private frame output.
use super::{CanvasMountedHandoff,CanvasMountedHandoffTarget,CanvasMountedInstallStep,CanvasMountedPainterPrepare,CanvasMountedPainterSettings,CanvasMountedPainterStep};
use super::handoff::{original,scene_prepare::{CanvasMountedScenePrepare,CanvasMountedScenePrepareStep}};
use crate::canvas_mounted_source_acquire::{CanvasMountedSourceClaim,CanvasSourceAcquireStep};
use crate::canvas_mounted_source_acquire::custody::CanvasMountedSourceCustody;
use crate::canvas_mounted_source_acquire::pointer::camera::CanvasMountedCameraSource;
use crate::canvas_source_sequence_bridge::{CanvasDecodedSource,CanvasSourceBridgeClose,CanvasSourceNativeRefusals,CanvasSourceNativeStep,CanvasSourceSequenceBridge,begin_bridge_on_step,birth_bridge_on_step};
use crate::retained_document_consumer::{UiDocumentProducerRetirement,UiDocumentProducerScope,UiDocumentProducerStep};
use semio_framework_job::{InteractiveJobCloseStep,OriginalTurnFailure,RetainedCloneProgress,StepContext,receive_original_retained_work};
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneStep,RetainedWorkOutcome,RetainedWorkPoll,RetirementDemand,ValueError};
use semio_renderer_wgpu_scene_canvas2d::{CanvasGroupPainter,CanvasPainterClose,CanvasPainterCloseStep};
use semio_renderer_wgpu_scene_state::CanvasSceneUpdate;
use semio_ui_declaration::ui::SurfaceKind;
use semio_ui_wgpu_hosting::scene_slots::{SceneFrameOutput,SceneSlot,SlotContent};
use semio_framework_job::{OriginalTurnPrimary,RetainedCloneGrant};
use semio_framework_value::{OriginalRetirementFailure,retirement::{RetireOwned,controlled::ControlledRetirement}};
use semio_framework_value_native_owned::native_decoding::NativeReceivingEffectFailure;
use std::mem::size_of;

type ActionRefusal=NativeReceivingEffectFailure<OriginalRetirementFailure>;

/// 📏 Uses the original frame's admitted source, native decode and painter limits.
pub struct CanvasMountedProducerLimits {
    pub source_bytes:usize,
    pub layers:usize,
    pub rasters:usize,
    pub parse_depth:u8,
    pub native_demand:RetirementDemand,
    pub native_work:u64,
    pub layer_batch:usize,
    pub painter:CanvasMountedPainterSettings,
}

#[derive(Clone,Copy,PartialEq,Eq)]
enum Phase {Source,Bridge,Decode,Transfer,RetireBridge,Camera,Painter,Install}

pub struct CanvasMountedProducer {
    limits:CanvasMountedProducerLimits,
    overlay_route:Option<bool>,
    phase:Phase,
    witness:u64,
    epoch:u64,
    claim:Option<CanvasMountedSourceClaim>,
    source:CanvasMountedSourceCustody,
    bridge:Option<CanvasSourceSequenceBridge>,
    bridge_closing:bool,
    refusals:CanvasSourceNativeRefusals,
    scope_refusal_close:Option<ControlledRetirement<OriginalTurnFailure>>,
    action_refusal_close:Option<ControlledRetirement<ActionRefusal>>,
    decoded:CanvasDecodedSource,
    camera:CanvasMountedScenePrepare,
    update:Option<CanvasSceneUpdate>,
    hit:Option<String>,
    scope:CanvasMountedPainterPrepare,
    painter:Option<CanvasGroupPainter>,
    painter_close:Option<CanvasPainterClose>,
    handoff:CanvasMountedHandoff,
}

impl CanvasMountedProducer {
    /// 🎫 Constructs the empty producer before the enclosing document cursor takes custody.
    pub fn new(limits:CanvasMountedProducerLimits)->Self {
        Self {
            limits,overlay_route:None,phase:Phase::Source,witness:0,epoch:1,claim:None,source:Default::default(),bridge:None,
            bridge_closing:false,refusals:Default::default(),scope_refusal_close:None,action_refusal_close:None,decoded:Default::default(),camera:Default::default(),
            update:None,hit:None,scope:Default::default(),painter:None,painter_close:None,handoff:Default::default(),
        }
    }

    fn note(&mut self,advanced:bool)->Result<(),OriginalTurnFailure>{
        if advanced {
            self.witness=self.witness.checked_add(1).ok_or_else(||ValueError::invariant("mounted Canvas progress exhausted"))?;
        }
        Ok(())
    }

    fn advance(
        &mut self,
        slot:&SceneSlot<'_>,
        output:&mut SceneFrameOutput,
        window_id:&str,
        window_generation:u64,
        document_generation:u64,
        cx:&mut StepContext<'_>,
    )->Result<(UiDocumentProducerStep,bool),OriginalTurnFailure>{
        use UiDocumentProducerStep::{Installed,Pending,Stale};
        match self.phase {
            Phase::Source=>{
                let (state,advanced)=self.source.advance_original_step(slot,window_generation,document_generation,self.limits.source_bytes,cx)?;
                match state{
                    CanvasSourceAcquireStep::Ready=>{self.claim=self.source.ready_claim();self.phase=Phase::Bridge;Ok((Pending,true))}
                    CanvasSourceAcquireStep::Stale|CanvasSourceAcquireStep::Invalid|CanvasSourceAcquireStep::Closed=>Ok((Stale,false)),
                    CanvasSourceAcquireStep::Pending=>Ok((Pending,advanced)),
                }
            }
            Phase::Bridge=>{
                if let Some(bridge)=self.bridge.as_mut(){
                    let advanced=birth_bridge_on_step(cx,bridge)?;
                    if bridge.layers_mut().is_some(){self.phase=Phase::Decode;}
                    return Ok((Pending,advanced));
                }
                let bundle=self.source.ready_bundle_mut().ok_or_else(||ValueError::invariant("mounted Canvas source bundle absent"))?;
                let next=self.epoch.checked_add(3).ok_or_else(||ValueError::invariant("mounted Canvas sequence identities exhausted"))?;
                let epochs=[self.epoch,self.epoch+1,self.epoch+2];
                let advanced=begin_bridge_on_step(cx,bundle,&mut self.bridge,epochs,self.limits.parse_depth,self.limits.layers,self.limits.rasters)?;
                if advanced{self.epoch=next;}
                Ok((Pending,advanced))
            }
            Phase::Decode=>{
                let bridge=self.bridge.as_mut().ok_or_else(||ValueError::invariant("mounted Canvas source bridge absent"))?;
                let (state,advanced)=bridge.drive_original_step(&mut self.refusals,self.limits.native_demand,self.limits.native_work,self.limits.layer_batch,cx)?;
                match state{
                    CanvasSourceNativeStep::Pending=>Ok((Pending,advanced)),
                    CanvasSourceNativeStep::Ready=>{self.phase=Phase::Transfer;Ok((Pending,true))}
                    CanvasSourceNativeStep::Refused=>Err(ValueError::invariant("mounted Canvas native source refused").into()),
                }
            }
            Phase::Transfer=>{
                let bridge=self.bridge.as_mut().ok_or_else(||ValueError::invariant("mounted Canvas source bridge absent"))?;
                let (ready,advanced)=bridge.take_decoded_original_step(&mut self.decoded,cx)?;
                if ready{self.phase=Phase::RetireBridge;}
                Ok((Pending,advanced))
            }
            Phase::RetireBridge=>{
                let (done,advanced)=self.close_bridge(cx)?;
                if done{self.phase=Phase::Camera;}
                Ok((Pending,done||advanced))
            }

            Phase::Camera=>{
                let claim=self.claim.ok_or_else(||ValueError::invariant("mounted Canvas camera claim absent"))?;
                let camera=CanvasMountedCameraSource{claim,slot,window_id,window_generation,document_generation};
                let (state,advanced)=self.camera.advance_original_step(camera,slot.rect,&mut self.update,&mut self.hit,cx)?;
                match state{
                    CanvasMountedScenePrepareStep::Ready=>{self.phase=Phase::Painter;Ok((Pending,true))}
                    CanvasMountedScenePrepareStep::Pending=>Ok((Pending,advanced)),
                    CanvasMountedScenePrepareStep::Stale=>Ok((Stale,false)),
                    CanvasMountedScenePrepareStep::Refused=>Err(ValueError::invariant("mounted Canvas camera refused").into()),
                }
            }
            Phase::Painter=>{
                let update=self.update.as_ref().ok_or_else(||ValueError::invariant("mounted Canvas camera update absent"))?;
                self.limits.painter.bounds=slot.rect;
                let (state,advanced)=self.scope.advance_original_step(
                    &mut self.decoded.layers,&mut self.decoded.rasters,&mut self.painter,update,&self.limits.painter,cx,
                )?;
                match state{
                    CanvasMountedPainterStep::Ready=>{self.phase=Phase::Install;Ok((Pending,true))}
                    CanvasMountedPainterStep::Pending=>Ok((Pending,advanced)),
                    CanvasMountedPainterStep::Refused=>Err(ValueError::invariant("mounted Canvas painter refused").into()),
                }
            }
            Phase::Install=>{
                let target=CanvasMountedHandoffTarget{slot,window_id,window_generation,document_generation,bounds:slot.rect};
                let (state,advanced)=self.handoff.advance_original_step(
                    target,output,&mut self.painter,&mut self.update,&mut self.hit,&mut self.claim,cx,
                )?;
                match state{
                    CanvasMountedInstallStep::Installed=>{
                        self.decoded=CanvasDecodedSource::default();
                        self.phase=Phase::Source;
                        Ok((Installed,advanced))
                    }
                    CanvasMountedInstallStep::Pending=>Ok((Pending,advanced)),
                    CanvasMountedInstallStep::Stale=>Ok((Stale,false)),
                    CanvasMountedInstallStep::Refused=>Err(ValueError::invariant("mounted Canvas output refused").into()),
                }
            }
        }
    }

    fn claim_matches(&self,slot:&SceneSlot<'_>,window_generation:u64,document_generation:u64)->bool {
        self.claim.is_none_or(|claim|claim.node==slot.node && Some(claim.document)==slot.document_id
            && claim.component_generation==slot.component_generation && claim.content_revision==slot.content_revision && claim.source_stamp==slot.source_stamp && claim.tree_incarnation==slot.tree_incarnation && claim.layout_epoch==slot.layout_epoch
            && claim.window_generation==window_generation && claim.document_generation==document_generation)
    }

    fn close_bridge(&mut self,cx:&mut StepContext<'_>)->Result<(bool,bool),OriginalTurnFailure>{
        let Some(bridge)=self.bridge.as_mut() else { return Ok((true,false)); };
        if bridge.pending_layers_mut().is_some() || bridge.pending_rasters_mut().is_some(){
            let before=cx.retained_progress();
            cx.with_original_retirement(|cx|bridge.recover_original_step(&mut self.refusals,self.limits.native_demand,cx))?;
            return Ok((false,cx.retained_progress()!=before));
        }
        let grant=cx.retained_grant();
        let Some((result,work))=cx.with_original_source_effect(grant,|_,effect|{
            let bridge=self.bridge.as_mut().expect("checked mounted Canvas bridge");
            if !self.bridge_closing {
                let progress=bridge.begin_close_original(effect)?;
                if progress.is_some(){self.bridge_closing=true;}
                return Ok((CanvasSourceBridgeClose::Pending(progress.unwrap_or_default()),false));
            }
            let step=bridge.close_step_original(effect)?;
            if matches!(step,CanvasSourceBridgeClose::Closed) {
                let bytes=size_of::<Option<CanvasSourceSequenceBridge>>();
                if grant.maximum_items==0 || grant.maximum_depth==0 || grant.maximum_copy_bytes<bytes || !effect.performed(1)?{
                    return Ok((CanvasSourceBridgeClose::Pending(Default::default()),false));
                }
                self.bridge=None;
                self.bridge_closing=false;
                return Ok((CanvasSourceBridgeClose::Pending(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()}),true));
            }
            Ok::<_,ValueError>((step,false))
        })? else { return Ok((false,false)); };
        let (step,done)=match result{
            Ok(result)=>result,
            Err(error)=>{
                receive_original_retained_work(cx,RetainedWorkOutcome{result:Err(error),work})?;
                return Ok((false,false));
            }
        };
        let before=cx.retained_progress();
        match step {
            CanvasSourceBridgeClose::Pending(progress)=>{
                if work!=0 || progress!=RetainedCloneProgress::default() {
                    receive_original_retained_work::<ValueError>(cx,RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(progress)),work})?;
                }
            }
            CanvasSourceBridgeClose::Retire(RetainedWorkPoll::Pending{work:recorded})=>{
                if work!=recorded{return Err(ValueError::invariant("mounted Canvas bridge work receipt changed").into());}
                receive_original_retained_work::<ValueError>(cx,RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(Default::default())),work})?;
            }
            CanvasSourceBridgeClose::Retire(RetainedWorkPoll::Complete(turn))=>{receive_original_retained_work(cx,turn)?;}
            CanvasSourceBridgeClose::Closed=>unreachable!("terminal Canvas bridge is transferred under the effect"),
        }
        Ok((done,work!=0||cx.retained_progress()!=before))
    }

    fn close_painter(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        original(cx,false,|effect|{
            let grant=effect.grant();
            if let Some(close)=self.painter_close.as_mut() {
                let (state,progress)=close.close_batch(effect,16).map_err(|failure|failure.into_value_error())?;
                if matches!(state,CanvasPainterCloseStep::Complete){self.painter_close=None;}
                return Ok((false,progress));
            }
            if self.painter.is_none(){return Ok((true,Default::default()));}
            let demand=CanvasGroupPainter::close_begin_demand();
            if !covers(grant,demand)||!effect.performed(1)? {return Ok((false,Default::default()));}
            match self.painter.take().expect("checked mounted Canvas painter").begin_close(demand) {
                Ok((close,progress))=>{self.painter_close=Some(close);Ok((false,progress))}
                Err(painter)=>{
                    self.painter=Some(painter);
                    Err(ValueError::invariant("mounted Canvas painter close refused its quote"))
                }
            }
        }).map(|(done,_)|done)
    }

    fn close_update(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        original(cx,false,|effect|{
            let Some(update)=self.update.as_mut() else {return Ok((true,Default::default()));};
            let grant=effect.grant();
            if let Some(need)=update.next_close_demand() {
                if !covers(grant,need)||!effect.performed(1)? {return Ok((false,Default::default()));}
                let progress=update.close_step(need).ok_or_else(||ValueError::invariant("mounted Canvas update retirement changed"))?;
                return Ok((false,progress));
            }
            let copy=size_of::<Option<CanvasSceneUpdate>>();
            if grant.maximum_items==0||grant.maximum_depth==0||grant.maximum_copy_bytes<copy||!effect.performed(1)? {
                return Ok((false,Default::default()));
            }
            self.update=None;
            Ok((true,RetainedCloneProgress{copied_items:1,copied_bytes:copy,..Default::default()}))
        }).map(|(done,_)|done)
    }

    fn close_refusals(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        if self.scope_refusal_close.is_some() {
            return retire_error(cx,&mut self.scope_refusal_close);
        }
        if self.action_refusal_close.is_some() {
            return retire_error(cx,&mut self.action_refusal_close);
        }
        original(cx,false,|effect|{
            if self.refusals.scope.is_some(){
                let bytes=size_of::<Option<OriginalTurnFailure>>()+size_of::<ControlledRetirement<OriginalTurnFailure>>();
                if !paid_copy(effect,bytes)? { return Ok((false,Default::default())); }
                let scope=self.refusals.scope.take().expect("checked native Canvas scope refusal");
                let failure=OriginalTurnFailure{effects:Default::default(),primary:OriginalTurnPrimary::NativeSource(scope),
                    receipt_refusal:None,context_refusal:None,work_refusal:None};
                self.scope_refusal_close=Some(ControlledRetirement::retain(failure));
                return Ok((false,RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()}));
            }
            if self.refusals.action.is_some()||self.refusals.recovery.is_some(){
                let bytes=size_of::<ActionRefusal>()+size_of::<ControlledRetirement<ActionRefusal>>();
                if !paid_copy(effect,bytes)? { return Ok((false,Default::default())); }
                let outcome=self.refusals.action.take().or_else(||self.refusals.recovery.take()).expect("checked native Canvas action refusal");
                let failure=outcome.result.err().ok_or_else(||ValueError::invariant("mounted Canvas failure contained success"))?;
                self.action_refusal_close=Some(ControlledRetirement::retain(failure));
                return Ok((false,RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()}));
            }
            Ok((true,Default::default()))
        }).map(|(done,_)|done)
    }
}

fn covers(grant:RetainedCloneGrant,demand:RetainedCloneGrant)->bool {
    grant.maximum_items>=demand.maximum_items && grant.maximum_copy_bytes>=demand.maximum_copy_bytes
        && grant.maximum_capacity_bytes>=demand.maximum_capacity_bytes && grant.maximum_release_bytes>=demand.maximum_release_bytes
        && grant.maximum_depth>=demand.maximum_depth
}

fn paid_copy(effect:&mut RetainedAllocationEffect<'_>,bytes:usize)->Result<bool,ValueError>{
    let grant=effect.grant();
    if grant.maximum_items==0||grant.maximum_depth==0||grant.maximum_copy_bytes<bytes {return Ok(false);}
    effect.performed(1)
}

fn retire_error<T:RetireOwned>(
    cx:&mut StepContext<'_>,
    slot:&mut Option<ControlledRetirement<T>>,
)->Result<bool,OriginalTurnFailure>{
    let Some(owner)=slot.as_mut() else {return Ok(true);};
    if owner.terminal_is_empty(){
        return original(cx,false,|effect|{
            let bytes=size_of::<Option<ControlledRetirement<T>>>();
            if !paid_copy(effect,bytes)? {return Ok((false,Default::default()));}
            *slot=None;
            Ok((true,RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()}))
        }).map(|(done,_)|done)
    }
    let grant=cx.retained_grant();
    let Some((poll,work))=cx.with_original_source_effect(grant,|_,effect|owner.step(grant.maximum_copy_bytes.min(1024),effect))? else {
        return Ok(false);
    };
    match poll{
        RetainedWorkPoll::Pending{work:recorded}=>{
            if recorded!=work{return Err(ValueError::invariant("mounted Canvas failure retirement work changed").into());}
            receive_original_retained_work::<ValueError>(cx,RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(Default::default())),work})?;
        }
        RetainedWorkPoll::Complete(turn)=>{receive_original_retained_work(cx,turn)?;}
    }
    Ok(false)
}

impl UiDocumentProducerRetirement for CanvasMountedProducer {
    fn scope(&self,slot:&SceneSlot<'_>,_:&str,window_generation:u64)->UiDocumentProducerScope{
        if !matches!(&slot.content,SlotContent::Scene(scene) if scene.component_kind==SurfaceKind::Canvas2d && scene.canvas_2d.is_some())
            || slot.document_id.is_none()
        {return UiDocumentProducerScope::Unmanaged;}
        if self.claim.is_some_and(|claim|claim.node!=slot.node||claim.window_generation!=window_generation) {
            return UiDocumentProducerScope::Stale;
        }
        UiDocumentProducerScope::Managed
    }

    fn progress_witness(&self)->u64{self.witness}

    fn prepare_original_step(&mut self,slot:&SceneSlot<'_>,output:&mut SceneFrameOutput,window_id:&str,
        window_generation:u64,candidate_document_generation:u64,overlay_routed:bool,cx:&mut StepContext<'_>
    )->Result<UiDocumentProducerStep,OriginalTurnFailure>{
        if !self.claim_matches(slot,window_generation,candidate_document_generation) {return Ok(UiDocumentProducerStep::Stale);}
        if let Some(route)=self.overlay_route {
            if route!=overlay_routed{return Ok(UiDocumentProducerStep::Stale)}
        }else{
            let bytes=size_of::<Option<bool>>()+size_of::<bool>();
            if !cx.charge_retained_item(bytes,0,0)?{return Ok(UiDocumentProducerStep::Pending)}
            self.overlay_route=Some(overlay_routed);
            self.limits.painter.overlay=overlay_routed;
            self.note(true)?;
            return Ok(UiDocumentProducerStep::Pending)
        }
        let (step,advanced)=self.advance(slot,output,window_id,window_generation,candidate_document_generation,cx)?;
        self.note(advanced)?;
        Ok(step)
    }

    fn terminal_is_empty(&self)->bool {
        self.source.terminal_is_empty()&&self.bridge.is_none()&&self.decoded.terminal_is_empty()
            &&self.camera.terminal_is_empty()&&self.update.is_none()&&self.hit.is_none()
            &&self.scope.terminal_is_empty()&&self.painter.is_none()&&self.painter_close.is_none()
            &&self.handoff.terminal_is_empty()&&self.refusals.scope.is_none()&&self.refusals.action.is_none()
            &&self.refusals.recovery.is_none()&&self.scope_refusal_close.is_none()&&self.action_refusal_close.is_none()
    }

    fn close_original_step(&mut self,cx:&mut StepContext<'_>)->Result<InteractiveJobCloseStep,OriginalTurnFailure>{
        if self.terminal_is_empty(){return Ok(InteractiveJobCloseStep::Complete{progress:Default::default()});}
        if self.bridge.is_some(){self.close_bridge(cx)?;}
        else if !self.source.terminal_is_empty(){self.source.close_original_step(cx)?;}
        else if !self.handoff.terminal_is_empty(){self.handoff.close_original_step(cx)?;}
        else if self.painter.is_some()||self.painter_close.is_some(){self.close_painter(cx)?;}
        else if !self.scope.terminal_is_empty(){self.scope.close_original_step(&mut self.decoded.layers,cx)?;}
        else if !self.decoded.terminal_is_empty(){self.decoded.close_original_step(cx)?;}
        else if self.update.is_some(){self.close_update(cx)?;}
        else if !self.camera.terminal_is_empty()||self.hit.is_some(){self.camera.close_original_step(&mut self.hit,cx)?;}
        else{self.close_refusals(cx)?;}
        Ok(InteractiveJobCloseStep::Pending{progress:Default::default()})
    }
}

impl CanvasMountedProducer {
    /// 📦 Allocates a producer under the frame's original effect before its cursor can adopt it.
    pub fn reserve_original_step(
        limits:&mut Option<CanvasMountedProducerLimits>,
        pending:&mut Option<Box<dyn UiDocumentProducerRetirement>>,
        cx:&mut StepContext<'_>,
    )->Result<(bool,bool),OriginalTurnFailure>{
        use std::alloc::{Layout,alloc};
        original(cx,false,|effect|{
            if pending.is_some(){return Ok((true,Default::default()));}
            if limits.is_none(){return Err(ValueError::invariant("mounted Canvas producer limits absent"));}
            let layout=Layout::new::<Self>();
            let bytes=layout.size()+size_of::<Option<Box<dyn UiDocumentProducerRetirement>>>();
            if effect.grant().maximum_capacity_bytes<layout.size()||effect.actual().is_some()||!paid_copy(effect,bytes)? {
                return Ok((false,Default::default()));
            }
            let pointer=unsafe{alloc(layout)}.cast::<Self>();
            *effect.actual()=Some(if pointer.is_null(){0}else{layout.size()});
            if pointer.is_null(){
                return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::AllocationFailed,"mounted Canvas producer allocation refused")
                    .with_retained_progress(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()}));
            }
            unsafe{pointer.write(Self::new(limits.take().expect("paid mounted Canvas producer limits")));}
            *pending=Some(unsafe{Box::from_raw(pointer)});
            Ok((true,RetainedCloneProgress{copied_items:1,copied_bytes:bytes,retained_capacity_bytes:layout.size(),..Default::default()}))
        })
    }
}
