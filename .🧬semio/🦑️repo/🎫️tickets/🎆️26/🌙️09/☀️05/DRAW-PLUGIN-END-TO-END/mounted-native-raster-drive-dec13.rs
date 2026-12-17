//! 🪢 Persistent native drive for one mounted Canvas lease and its private frame input.
use semio_framework_async::WorkerPool;
use semio_framework_job::{OriginalTurnFailure,RetainedCloneProgress,RetainedCloneStep,StepContext,receive_original_retained_work};
use semio_framework_job_park::{OriginalOwnedCallerOutcome,OriginalOwnedCallerReturn,OriginalOwnedCallerTurn};
use semio_framework_value::{RetainedWorkOutcome,ValueError};
use semio_framework_value::retirement::arc_custody::original::{SharedOriginal,SharedOriginalStorage};
use semio_renderer_wgpu_scene_canvas2d::native_raster::{CanvasActionShared,CanvasActionStep,CanvasMaintenanceOwner,CanvasMaintenanceStep,CanvasSourceWorker,CanvasSourceWorkerStep};

type WorkerOutput=(CanvasSourceWorker,Result<(),OriginalTurnFailure>);
/// 🚦 Splits paid caller turns from operations that must run after the source borrow ends.
pub enum MountedNativeDriveStep { Pending, NeedsUnborrowed, Ready }
#[derive(Clone,Copy,PartialEq,Eq)]
enum Phase { Seed, Seat, Owner, Install, Reserve, Dispatch, Poll, Receive, Output, Fence, Elect, Release, Loan, Done }
/// 🧺 Retains the exact lease, parked turn and complete worker result until explicit paid transfer.
pub struct MountedNativeRasterDrive<L> {
    lease:Option<L>, turn:Option<OriginalOwnedCallerTurn>, frame:Option<CanvasSourceWorker>, seed:Option<CanvasActionShared>, seat:Option<SharedOriginalStorage<CanvasActionShared>>, service:Option<CanvasMaintenanceOwner>, reply:Option<OriginalOwnedCallerReturn<WorkerOutput>>, worker_step:Option<CanvasSourceWorkerStep>, outcome:Option<OriginalOwnedCallerOutcome<WorkerOutput>>, elected:Option<SharedOriginal<CanvasActionShared>>, emptied:Option<CanvasActionShared>, phase:Phase,
}
fn failure(message:&'static str)->OriginalTurnFailure{ValueError::invariant(message).into()}
fn record<T>(cx:&mut StepContext<'_>,turn:RetainedWorkOutcome<(T,RetainedCloneProgress)>)->Result<T,OriginalTurnFailure>{let mut step=None;let result=match turn.result{Ok((value,progress))=>{step=Some(value);Ok(RetainedCloneStep::Progress(progress))},Err(error)=>Err(error)};receive_original_retained_work(cx,RetainedWorkOutcome{result,work:turn.work})?;step.ok_or_else(||failure("native Canvas effect lost its step"))}
impl<L> MountedNativeRasterDrive<L> {
    /// 📏 Quotes the lease and both original owners before constructing the drive.
    pub fn admission_copy_bytes()->Option<usize>{std::mem::size_of::<Option<L>>().checked_add(std::mem::size_of::<Option<OriginalOwnedCallerTurn>>())?.checked_add(std::mem::size_of::<Option<CanvasSourceWorker>>())?.checked_add(std::mem::size_of::<Self>())?.checked_add(std::mem::size_of::<Option<Self>>())}
    /// 🎫 Preserves all originals when the caller's admission grant is short.
    pub fn try_new(lease:&mut Option<L>,turn:&mut Option<OriginalOwnedCallerTurn>,frame:&mut Option<CanvasSourceWorker>,out:&mut Option<Self>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{if out.is_some()||lease.is_none()||frame.is_none()||turn.as_ref().is_none_or(|turn|!turn.admission_is_ready()){return Ok(false)}let bytes=Self::admission_copy_bytes().ok_or_else(||failure("native Canvas drive layout overflow"))?;let grant=cx.retained_grant();if cx.should_yield()||cx.fuel_remaining()==0||grant.maximum_items==0||grant.maximum_depth==0||grant.maximum_copy_bytes<bytes{return Ok(false)}cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})?;cx.consume_fuel(1);*out=Some(Self{lease:lease.take(),turn:turn.take(),frame:frame.take(),seed:None,seat:None,service:None,reply:None,worker_step:None,outcome:None,elected:None,emptied:None,phase:Phase::Seed});Ok(true)}
    /// 🔎 Reports whether a fresh original source borrow can be opened safely.
    pub fn caller_may_borrow(&self)->bool{matches!(self.phase,Phase::Release|Phase::Loan|Phase::Done)||self.service.as_ref().is_none_or(CanvasMaintenanceOwner::is_quiescent)}
    /// 🧭 Advances one paid state transition under the exact original caller.
    pub fn step(&mut self,pool:&WorkerPool,cx:&mut StepContext<'_>)->Result<MountedNativeDriveStep,OriginalTurnFailure>{
        use MountedNativeDriveStep::*;
        if !self.caller_may_borrow(){return Ok(NeedsUnborrowed)}
        match self.phase {
            Phase::Seed=>{if CanvasActionShared::try_seed(&mut self.turn,&mut self.frame,&mut self.seed,cx)?{self.phase=Phase::Seat}Ok(Pending)}
            Phase::Seat=>{let grant=cx.retained_grant();let Some((turn,_))=cx.with_original_source_effect(grant,|_,e|SharedOriginalStorage::admit_from(&mut self.seed,&mut self.seat,e))? else{return Ok(Pending)};let done=matches!(receive_original_retained_work(cx,turn)?,RetainedCloneStep::Complete(_));if done{self.phase=Phase::Owner}Ok(Pending)}
            Phase::Owner=>{if CanvasMaintenanceOwner::try_new(&mut self.seat,&mut self.service,cx)?{self.phase=Phase::Install}Ok(Pending)}
            Phase::Install=>{let owner=self.service.as_mut().ok_or_else(||failure("native Canvas service missing"))?;let grant=cx.retained_grant();let Some((turn,_))=cx.with_original_source_effect(grant,|_,e|owner.try_install(pool,e))? else{return Ok(Pending)};if matches!(record(cx,turn)?,CanvasMaintenanceStep::Installed){self.phase=Phase::Reserve}Ok(Pending)}
            Phase::Reserve=>{let owner=self.service.as_mut().ok_or_else(||failure("native Canvas service missing"))?;if owner.reserve_request(cx)?{self.phase=Phase::Dispatch;return Ok(NeedsUnborrowed)}Ok(Pending)}
            Phase::Dispatch|Phase::Poll=>Ok(NeedsUnborrowed),
            Phase::Receive=>{let owner=self.service.as_ref().ok_or_else(||failure("native Canvas service missing"))?;if matches!(owner.take_result(&mut self.reply,&mut self.worker_step,cx)?,CanvasActionStep::Returned){self.phase=Phase::Output}Ok(Pending)}
            Phase::Output=>{let reply=self.reply.as_mut().ok_or_else(||failure("native Canvas return missing"))?;if let Some(value)=reply.take_original_funded_on_caller(cx)?{self.outcome=Some(value);self.phase=Phase::Fence}Ok(Pending)}
            Phase::Fence=>{let owner=self.service.as_mut().ok_or_else(||failure("native Canvas service missing"))?;let grant=cx.retained_grant();let Some((turn,_))=cx.with_original_source_effect(grant,|_,e|owner.try_remove(pool,e))? else{return Ok(Pending)};if matches!(record(cx,turn)?,CanvasMaintenanceStep::Removed){self.phase=Phase::Elect}Ok(Pending)}
            Phase::Elect=>{let owner=self.service.as_mut().ok_or_else(||failure("native Canvas service missing"))?;let grant=cx.retained_grant();let Some((turn,_))=cx.with_original_source_effect(grant,|_,e|owner.elect_seat(&mut self.elected,e))? else{return Ok(Pending)};receive_original_retained_work(cx,turn)?;if self.elected.is_some(){self.phase=Phase::Release}Ok(Pending)}
            Phase::Release=>{let elected=self.elected.as_mut().ok_or_else(||failure("native Canvas seat election missing"))?;let grant=cx.retained_grant();let Some((turn,_))=cx.with_original_source_effect(grant,|_,e|elected.take_value_step(&mut self.emptied,e))? else{return Ok(Pending)};let result=match turn.result{Ok(Some(progress))=>Ok(RetainedCloneStep::Complete(progress)),Ok(None)=>Ok(RetainedCloneStep::Progress(Default::default())),Err(error)=>Err(error)};receive_original_retained_work(cx,RetainedWorkOutcome{result,work:turn.work})?;if elected.terminal_is_empty(){self.emptied.take();self.elected.take();self.service.take();self.phase=Phase::Loan}Ok(Pending)}
            Phase::Loan=>{let reply=self.reply.as_mut().ok_or_else(||failure("native Canvas return missing"))?;if !reply.terminal_is_empty(){let parent=cx.original_source_parent()?;let _=reply.close_source(parent,cx)?;return Ok(Pending)}self.reply.take();self.phase=Phase::Done;Ok(Ready)}
            Phase::Done=>Ok(Ready),
        }
    }
    /// 📨 Attempts dispatch or polls the fixed hook only when no source context is borrowed.
    pub fn unborrowed(&mut self,pool:&WorkerPool)->Result<MountedNativeDriveStep,OriginalTurnFailure>{use MountedNativeDriveStep::*;let owner=self.service.as_mut().ok_or_else(||failure("native Canvas service missing"))?;match self.phase {Phase::Dispatch=>match owner.try_request(pool){Ok(CanvasMaintenanceStep::Requested(_))=>{self.phase=Phase::Poll;Ok(NeedsUnborrowed)},Ok(CanvasMaintenanceStep::Busy)=>Ok(NeedsUnborrowed),_=>Err(failure("native Canvas hook request refused"))},Phase::Poll=>{if !owner.is_quiescent(){return Ok(NeedsUnborrowed)}match owner.inspect(){CanvasActionStep::Returned=>{self.phase=Phase::Receive;Ok(Pending)},CanvasActionStep::Ready=>{self.phase=Phase::Reserve;Ok(Pending)},CanvasActionStep::Busy=>Ok(NeedsUnborrowed),_=>Err(failure("native Canvas action was already taken"))}},Phase::Done=>Ok(Ready),_=>Ok(Pending)}}
    /// 📤 Transfers the exact lease, whole result and worker outcome after all internal owners close.
    pub fn take_result(&mut self,lease:&mut Option<L>,out:&mut Option<OriginalOwnedCallerOutcome<WorkerOutput>>,step:&mut Option<CanvasSourceWorkerStep>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{if self.phase!=Phase::Done||lease.is_some()||out.is_some()||step.is_some(){return Ok(false)}let bytes=std::mem::size_of::<Option<L>>().checked_mul(2).and_then(|n|n.checked_add(2*std::mem::size_of::<Option<OriginalOwnedCallerOutcome<WorkerOutput>>>())).and_then(|n|n.checked_add(2*std::mem::size_of::<Option<CanvasSourceWorkerStep>>())).ok_or_else(||failure("native Canvas final handoff layout overflow"))?;let grant=cx.retained_grant();if cx.retirement_should_yield()||cx.fuel_remaining()==0||grant.maximum_items==0||grant.maximum_depth==0||grant.maximum_copy_bytes<bytes{return Ok(false)}cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})?;cx.consume_fuel(1);*lease=self.lease.take();*out=self.outcome.take();*step=self.worker_step.take();Ok(true)}
}
