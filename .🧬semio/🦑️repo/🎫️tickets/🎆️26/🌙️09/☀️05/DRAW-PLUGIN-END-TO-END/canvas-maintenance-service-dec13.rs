use semio_framework_async::{Lane,WorkerPool,WorkerMaintenanceError,WorkerMaintenanceRequest,WorkerMaintenanceStep,WorkerMaintenanceTicket};
use semio_framework_job::{OriginalTurnFailure,RetainedCloneProgress,StepContext};
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneStep,RetainedWorkOutcome,RetirementDemand,ValueError,ValueRefusalKind};
use semio_framework_value::retirement::arc_custody::original::{SharedOriginalStorage,SharedOriginal};
use std::mem::ManuallyDrop;

/// 🧺 Keeps the exact original seat live until its fixed hook is fenced and removed.
pub struct CanvasMaintenanceOwner { seat: ManuallyDrop<Option<SharedOriginalStorage<CanvasActionShared>>>, ticket: Option<WorkerMaintenanceTicket>, request_paid: bool, cancelled: bool, recovery_paid: bool }
/// 🚦 Reports one nonblocking hook transition.
pub enum CanvasMaintenanceStep { Busy, Installed, Requested(WorkerMaintenanceRequest), Closing, Removed }
/// 🪢 The context is issued only from the retained seat and the hook is removed before seat retirement.
fn canvas_maintenance(context:[u64;2])->WorkerMaintenanceStep {
    let pointer=context[0] as usize as *const CanvasActionShared;
    if pointer.is_null(){return WorkerMaintenanceStep::Fault}
    let owner=unsafe{&*pointer};
    let _=owner.execute_seed();WorkerMaintenanceStep::Idle
}
impl CanvasMaintenanceOwner {
    /// 🌱 Takes a previously paid exact shared original into hook custody.
    pub fn new(seat:SharedOriginalStorage<CanvasActionShared>)->Self{Self{seat:ManuallyDrop::new(Some(seat)),ticket:None,request_paid:false,cancelled:false,recovery_paid:false}}
    /// 📏 Quotes the original shared seat and resident service representations.
    pub fn owner_copy_bytes()->Option<usize>{std::mem::size_of::<Option<SharedOriginalStorage<CanvasActionShared>>>().checked_add(std::mem::size_of::<Self>())?.checked_add(std::mem::size_of::<Option<Self>>())}
    /// 🎫 Transfers the exact paid seat only after its resident owner is funded.
    pub fn try_new(seat:&mut Option<SharedOriginalStorage<CanvasActionShared>>,out:&mut Option<Self>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{if out.is_some(){return Err(ValueError::invariant("canvas service output occupied").into())}if seat.is_none(){return Err(ValueError::invariant("canvas service seat absent").into())}let bytes=Self::owner_copy_bytes().ok_or_else(||ValueError::invariant("canvas service owner layout overflow"))?;let grant=cx.retained_grant();if cx.should_yield()||cx.fuel_remaining()==0||grant.maximum_items==0||grant.maximum_depth==0||grant.maximum_copy_bytes<bytes{return Ok(false)}cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})?;cx.consume_fuel(1);*out=Some(Self::new(seat.take().expect("funded original seat")));Ok(true)}
    /// 📏 Quotes fixed-table admission metadata and its bounded slot search.
    pub fn install_demand()->RetirementDemand{RetirementDemand{copy_bytes:WorkerPool::try_maintenance_install_copy_bytes(),depth:1,..Default::default()}}
    pub const fn install_work()->u64{65}
    /// 🎫 Attempts one already-backed hook admission and preserves the seat on refusal.
    pub fn try_install(&mut self,pool:&WorkerPool,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<(CanvasMaintenanceStep,RetainedCloneProgress)>{
        let before=effect.performed_boundary();let result=(||{if self.ticket.is_some(){return Err(ValueError::invariant("canvas hook already installed"))}let seat=self.seat.as_ref().ok_or_else(||ValueError::invariant("canvas hook seat absent"))?;let demand=Self::install_demand();if effect.grant().maximum_items==0||!semio_framework_value::retained_clone::retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<Self::install_work(){return Ok((CanvasMaintenanceStep::Busy,Default::default()))}if !effect.performed(Self::install_work())?{return Err(ValueError::literal(ValueRefusalKind::WorkLimit,"hook admission work refused"))}let address=u64::try_from(seat.as_ptr() as usize).map_err(|_|ValueError::invariant("hook seat address exceeds context"))?;match pool.try_install_maintenance_hook(Lane::Interactive,canvas_maintenance,[address,0]){Ok(Some(ticket))=>{self.ticket=Some(ticket);Ok((CanvasMaintenanceStep::Installed,RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))},Ok(None)=>Ok((CanvasMaintenanceStep::Busy,Default::default())),Err(_)=>Err(ValueError::invariant("canvas hook admission refused"))}})();RetainedWorkOutcome{result,work:effect.performed_since(before).expect("same hook admission effect")}
    }
    /// 📏 Quotes one fixed coalescing request and wake-reservation attempt.
    pub fn request_demand()->RetirementDemand{RetirementDemand{copy_bytes:WorkerPool::try_maintenance_change_copy_bytes(),depth:1,..Default::default()}}
    pub const fn request_work()->u64{66}
    /// 🎟️ Reserves request work before the caller releases its original source borrow.
    pub fn reserve_request(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{if self.ticket.is_none(){return Err(ValueError::invariant("canvas hook absent").into())}if self.request_paid{return Ok(true)}let demand=Self::request_demand();let grant=cx.retained_grant();if cx.should_yield()||cx.fuel_remaining()<Self::request_work()||grant.maximum_items==0||!semio_framework_value::retained_clone::retained_clone_grant_admits(grant,demand){return Ok(false)}cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()})?;cx.consume_fuel(Self::request_work());self.request_paid=true;Ok(true)}
    /// 📣 Attempts the prepaid request after the parent releases its source borrow.
    pub fn try_request(&mut self,pool:&WorkerPool)->Result<CanvasMaintenanceStep,WorkerMaintenanceError>{if !self.request_paid{return Ok(CanvasMaintenanceStep::Busy)}let Some(ticket)=self.ticket else{return Err(WorkerMaintenanceError::Stale)};let Some(seat)=self.seat.as_ref()else{return Err(WorkerMaintenanceError::Stale)};if !seat.mark_scheduled(){return Ok(CanvasMaintenanceStep::Busy)}match pool.try_request_maintenance(ticket){Ok(Some(request))=>{self.request_paid=false;Ok(CanvasMaintenanceStep::Requested(request))},Ok(None)=>{seat.clear_scheduled();Ok(CanvasMaintenanceStep::Busy)},Err(error)=>{seat.clear_scheduled();Err(error)}}}
    /// 🛑 Requests cancellation while retaining the exact seat and hook.
    pub fn cancel(&mut self){self.cancelled=true;if let Some(seat)=self.seat.as_ref(){seat.cancel_seed()}}
    /// 🔎 Observes readiness before borrowing the original source to receive the return.
    pub fn inspect(&self)->CanvasActionStep{self.seat.as_ref().map_or(CanvasActionStep::Taken,|seat|if seat.is_scheduled(){CanvasActionStep::Busy}else{seat.inspect_seed()})}
    /// 🔎 Reports whether a worker can still enter the original source.
    pub fn is_quiescent(&self)->bool{self.seat.as_ref().is_none_or(|seat|!seat.is_scheduled())}
    #[cfg(test)] pub fn test_seat_ptr(&self)->*const CanvasActionShared{self.seat.as_ref().unwrap().as_ptr()}
    /// 📤 Transfers the complete worker return under its original caller's paid grant.
    pub fn take_result(&self,out:&mut Option<semio_framework_job_park::OriginalOwnedCallerReturn<(CanvasSourceWorker,Result<(),OriginalTurnFailure>)>>,step:&mut Option<CanvasSourceWorkerStep>,cx:&mut StepContext<'_>)->Result<CanvasActionStep,OriginalTurnFailure>{self.seat.as_ref().ok_or_else(||ValueError::invariant("canvas hook seat absent"))?.take_seed(out,step,cx)}
    /// ➖ Attempts a paid fence; the exact ticket remains until no callback is running.
    pub fn try_remove(&mut self,pool:&WorkerPool,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<(CanvasMaintenanceStep,RetainedCloneProgress)>{let before=effect.performed_boundary();let result=(||{let Some(ticket)=self.ticket else{return Ok((CanvasMaintenanceStep::Removed,Default::default()))};let demand=Self::request_demand();if effect.grant().maximum_items==0||!semio_framework_value::retained_clone::retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<Self::request_work(){return Ok((CanvasMaintenanceStep::Busy,Default::default()))}if !effect.performed(Self::request_work())?{return Err(ValueError::literal(ValueRefusalKind::WorkLimit,"hook removal work refused"))}match pool.try_remove_maintenance_hook(ticket){Ok(Some(true))=>{self.ticket=None;if let Some(seat)=self.seat.as_ref(){seat.clear_scheduled()}Ok((CanvasMaintenanceStep::Removed,RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))},Ok(Some(false))=>Ok((CanvasMaintenanceStep::Closing,RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()})),Ok(None)=>Ok((CanvasMaintenanceStep::Busy,Default::default())),Err(_)=>Err(ValueError::invariant("canvas hook removal refused"))}})();RetainedWorkOutcome{result,work:effect.performed_since(before).expect("same hook removal effect")}}
    /// 🎟️ Prepays cancellation recovery after the hook is fully fenced.
    pub fn reserve_recovery(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{if !self.cancelled||self.ticket.is_some(){return Ok(false)}if self.recovery_paid{return Ok(true)}let bytes=std::mem::size_of::<CanvasActionShared>().checked_mul(2).and_then(|n|n.checked_add(std::mem::size_of::<CanvasSourceWorker>())).ok_or_else(||ValueError::invariant("canvas hook recovery layout overflow"))?;let grant=cx.retained_grant();if cx.retirement_should_yield()||cx.fuel_remaining()==0||grant.maximum_items==0||grant.maximum_depth==0||grant.maximum_copy_bytes<bytes{return Ok(false)}cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})?;cx.consume_fuel(1);self.recovery_paid=true;Ok(true)}
    /// ♻️ Returns a cancelled frame only after the parent releases its original source borrow.
    pub fn try_recover(&mut self)->CanvasActionStep{if !self.recovery_paid||!self.cancelled||self.ticket.is_some(){return CanvasActionStep::Busy}let Some(seat)=self.seat.as_ref()else{return CanvasActionStep::Taken};if !seat.execute_seed(){return CanvasActionStep::Busy}let step=seat.inspect_seed();if matches!(step,CanvasActionStep::Returned){self.recovery_paid=false}step}
    /// 🗳️ Elects the exact original seat only after its hook has been removed.
    pub fn elect_seat(&mut self,out:&mut Option<SharedOriginal<CanvasActionShared>>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome{if self.ticket.is_some(){return RetainedWorkOutcome{result:Err(ValueError::invariant("canvas hook remains installed")),work:0}}if self.seat.as_ref().is_some_and(|seat|!matches!(seat.inspect_seed(),CanvasActionStep::Taken)){return RetainedWorkOutcome{result:Err(ValueError::invariant("canvas hook original return remains owned")),work:0}}match self.seat.as_mut(){Some(seat)=>seat.elect_native_into(out,effect),None=>RetainedWorkOutcome{result:Ok(RetainedCloneStep::Complete(Default::default())),work:0}}}
}
impl Drop for CanvasMaintenanceOwner {fn drop(&mut self){let empty=self.ticket.is_none()&&self.seat.as_ref().is_none_or(SharedOriginalStorage::terminal_is_empty);assert!(std::thread::panicking()||empty,"canvas maintenance owner requires exact hook and seat retirement");if empty{unsafe{ManuallyDrop::drop(&mut self.seat)}}}}
