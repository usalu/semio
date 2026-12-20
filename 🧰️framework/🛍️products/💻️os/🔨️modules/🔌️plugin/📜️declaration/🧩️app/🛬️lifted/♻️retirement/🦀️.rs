//! ♻️ Completion cells and the typed retirement of tool completions (lifted from the WP1 completion tree; WP2 wires it into decl-app).
use crate::ArtifactApp;
use crate::tool_contract::ArtifactToolCompletion;
use crate::tool_contract::ArtifactToolCompletionValue;
use semio_framework_value::{ValueError,ErasedSnapshotRetirement,retirement::{RetireOwned,RetirementCursor,RetirementStep},retained_clone::RetainedCloneProgress};
use std::{mem::ManuallyDrop,sync::{Arc,LockResult,TryLockResult}};
use semio_framework_value::{Slot,SlotGuard};
static CLAIMED_CELL_GATE:std::sync::Mutex<()>=std::sync::Mutex::new(());
pub(crate) fn claimed_cell_gate()->Option<std::sync::MutexGuard<'static,()>>{CLAIMED_CELL_GATE.try_lock().ok()}
struct Cell<A:ArtifactApp>{genesis_sealed:std::sync::atomic::AtomicBool,claimed_sealed:std::sync::atomic::AtomicBool,genesis_source:Option<(semio_framework_job::OperationId,semio_framework_job::Generation)>,original_source:Option<semio_framework_job::OriginalSourceBinding>,value:Slot<Option<ArtifactToolCompletionValue<A>>>,authoring:Slot<Option<crate::tool_contract::OriginalAuthoringEffect>>,claimed:Slot<Option<semio_plugin_decl_media::OriginalDownloadCustody>>}
#[path="🌱️birth/🦀️.rs"]
mod birth;
pub use birth::OriginalCompletionBirth;
pub struct CompletionCell<A:ArtifactApp>{inner:ManuallyDrop<Arc<Cell<A>>>,returned:bool}
impl<A:ArtifactApp> CompletionCell<A>{
    pub fn new()->Self{Self{inner:ManuallyDrop::new(Arc::new(Cell{genesis_sealed:false.into(),claimed_sealed:false.into(),genesis_source:None,original_source:None,value:Slot::new(None),authoring:Slot::new(None),claimed:Slot::new(None)})),returned:false}}
    pub fn try_lock(&self)->TryLockResult<SlotGuard<'_,Option<ArtifactToolCompletionValue<A>>>>{self.inner.value.try_lock()}
    pub fn lock(&self)->LockResult<SlotGuard<'_,Option<ArtifactToolCompletionValue<A>>>>{self.inner.value.lock()}
    pub fn try_lock_authoring(&self)->TryLockResult<SlotGuard<'_,Option<crate::tool_contract::OriginalAuthoringEffect>>>{self.inner.authoring.try_lock()}
    pub(crate) fn genesis_source(&self)->Option<(semio_framework_job::OperationId,semio_framework_job::Generation)>{self.inner.genesis_source}
    pub(crate) fn original_source_matches(&self,cx:&semio_framework_job::StepContext<'_>)->bool{self.inner.original_source.is_some_and(|source|source.matches(cx))}
    pub(crate) fn genesis_sealed(&self)->bool{self.inner.genesis_sealed.load(std::sync::atomic::Ordering::Relaxed)}
    pub(crate) fn seal_genesis(&self){self.inner.genesis_sealed.store(true,std::sync::atomic::Ordering::Relaxed);}
    pub(crate) fn publication_sealed(&self)->bool{self.genesis_sealed()||self.claimed_sealed()}
    pub(crate) fn claimed_sealed(&self)->bool{self.inner.claimed_sealed.load(std::sync::atomic::Ordering::Acquire)}
    pub(crate) fn seal_claimed(&self){self.inner.claimed_sealed.store(true,std::sync::atomic::Ordering::Release)}
    pub(crate) fn try_lock_claimed(&self)->TryLockResult<SlotGuard<'_,Option<semio_plugin_decl_media::OriginalDownloadCustody>>>{self.inner.claimed.try_lock()}
    fn claimed_empty(&self)->bool{matches!(self.inner.claimed.try_lock().as_deref(),Ok(None))}
    pub fn strong_count(&self)->usize{Arc::strong_count(&self.inner)}
    pub fn same_cell(&self,other:&Self)->bool{Arc::ptr_eq(&self.inner,&other.inner)}
    fn return_alias(mut self)->Option<Cell<A>>{let inner=unsafe{ManuallyDrop::take(&mut self.inner)};self.returned=true;Arc::into_inner(inner)}
    /// ❄️ Quotes the heap a unique, settled cell releases when it is dropped at once: its shared frame plus the cold completion value it still holds; a shared, weakly aliased or authoring cell has no cold quote.
    fn cold_bytes(&self)->Option<usize>{
        if self.returned||Arc::strong_count(&self.inner)!=1||Arc::weak_count(&self.inner)!=0{return None}
        let held=match self.inner.value.try_lock(){Ok(guard)=>match &*guard{None=>0,Some(value)=>value.retirement_cold_bytes()?},Err(_)=>return None};
        if !matches!(self.inner.authoring.try_lock().as_deref(),Ok(None))||!self.claimed_empty(){return None}
        semio_framework_value::retirement::arc_custody::shared_retirement_allocation_bytes::<Cell<A>>().checked_add(held)
    }
}
impl<A:ArtifactApp> Clone for CompletionCell<A>{fn clone(&self)->Self{Self{inner:ManuallyDrop::new(Arc::clone(&self.inner)),returned:false}}}
impl<A:ArtifactApp> CompletionCell<A>{
    /// 🫙️ Whether dropping this alias would destroy a payload: only the LAST alias of a cell that still holds a completion value or an authoring effect does; every other alias is a count decrement and a vacant last cell holds nothing to lose.
    fn drop_would_destroy_payload(&self)->bool{
        if self.returned||Arc::strong_count(&self.inner)!=1{return false;}
        let value_held=!matches!(self.inner.value.try_lock().as_deref(),Ok(None));
        let authoring_held=!matches!(self.inner.authoring.try_lock().as_deref(),Ok(None));
        value_held||authoring_held||!self.claimed_empty()
    }
}
impl<A:ArtifactApp> Drop for CompletionCell<A>{fn drop(&mut self){assert!(std::thread::panicking()||!self.drop_would_destroy_payload(),"original completion alias reached Drop without its explicit retirement return");if !self.returned{unsafe{ManuallyDrop::drop(&mut self.inner);}}}}
pub struct CompletionRetirement<A:ArtifactApp>{source:ManuallyDrop<Option<CompletionCell<A>>>,original:ManuallyDrop<Option<ArtifactToolCompletionValue<A>>>,child:ManuallyDrop<Option<Box<dyn ErasedSnapshotRetirement>>>}
impl<A:ArtifactApp> CompletionRetirement<A>{
    pub fn new(source:CompletionCell<A>)->Self{Self{source:ManuallyDrop::new(Some(source)),original:ManuallyDrop::new(None),child:ManuallyDrop::new(None)}}
    fn child_step(&mut self,body:usize,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->RetirementStep{let grant=effect.grant();let Some(child)=self.child.as_mut()else{return RetirementStep::Complete(0)};if child.terminal_is_empty(){let bytes=size_of_val(&**child);if grant.maximum_release_bytes<bytes{return RetirementStep::BudgetExhausted;}let work=match semio_framework_value::retirement::record_retirement_work(effect,1){Ok(work)=>work,Err((error,work))=>return RetirementStep::Failure(error.into(),work)};drop(self.child.take());return RetirementStep::Progress(RetainedCloneProgress{copied_items:1,released_bytes:bytes,..Default::default()},work);}semio_framework_value::retirement::erased_cursor_turn(semio_framework_value::close_owner(child.as_mut(),body,effect))}
}
impl<A:ArtifactApp> CompletionRetirement<A>{
    fn close_step(&mut self,body:usize,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->RetirementStep{let grant=effect.grant();
        if self.terminal_is_empty(){return RetirementStep::Complete(0);}if grant.maximum_items==0{return RetirementStep::BudgetExhausted;}
        if self.source.is_some(){let Some(_gate)=claimed_cell_gate()else{return RetirementStep::BudgetExhausted};if !self.source.as_ref().is_some_and(CompletionCell::claimed_empty){return RetirementStep::BudgetExhausted}let bytes=semio_framework_value::retirement::arc_custody::shared_retirement_allocation_bytes::<Cell<A>>();if grant.maximum_release_bytes<bytes||grant.maximum_depth==0{return RetirementStep::BudgetExhausted;}
            let work=match semio_framework_value::retirement::record_retirement_work(effect,1){Ok(work)=>work,Err((error,work))=>return RetirementStep::Failure(error.into(),work)};let original=self.source.take().and_then(|cell|cell.return_alias());let released=if let Some(original)=original{*self.original=original.value.into_inner();drop(original.authoring.into_inner());bytes}else{0};return RetirementStep::Progress(RetainedCloneProgress{copied_items:1,released_bytes:released,..Default::default()},work);
        }
        if self.child.is_some(){return self.child_step(body,effect);}
        if let Some(held)=self.original.as_ref(){
            let quote=match A::completion_retirement_demand(held){Ok(quote)=>quote,Err(error)=>return RetirementStep::Failure(error.into(),0)};
            if effect.maximum_work_units()==0||!semio_framework_value::retained_clone::retained_clone_grant_admits(grant,quote){return RetirementStep::BudgetExhausted;}
            let turn=A::admit_completion_retirement(&mut self.original,effect);
            return match turn.result{Ok(Some((child,progress)))=>{*self.child=Some(child);RetirementStep::Progress(progress,turn.work)},Ok(None)=>RetirementStep::Failure(ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"a funded completion retirement quote was refused its own admission").into(),turn.work),Err(error)=>RetirementStep::Failure(error.into(),turn.work)};
        }
        RetirementStep::Complete(0)
    }
}
impl<A:ArtifactApp> RetirementCursor for CompletionRetirement<A>{
 fn next_demand(&self,maximum_body_bytes:usize)->Result<semio_framework_value::RetirementDemand,semio_framework_value::ValueError>{if self.source.is_some(){return Ok(semio_framework_value::RetirementDemand{release_bytes:semio_framework_value::shared_retirement_allocation_bytes::<Cell<A>>(),depth:1,..Default::default()})}if let Some(child)=self.child.as_ref(){return if child.terminal_is_empty(){Ok(semio_framework_value::RetirementDemand{release_bytes:size_of_val(&**child),depth:1,..Default::default()})}else{child.next_demand(maximum_body_bytes)}}if let Some(original)=self.original.as_ref(){return A::completion_retirement_demand(original)}Ok(Default::default())}

    semio_framework_value::native_retirement_reply!();
    fn next_computational_work(&self, body: usize) -> Result<u64, ValueError> {
        if let Some(child) = self.child.as_ref().filter(|child| !child.terminal_is_empty()) {
            return child.next_computational_work(body);
        }
        Ok(u64::from(!self.terminal_is_empty()))
    }
    fn terminal_is_empty(&self)->bool{self.source.is_none()&&self.original.is_none()&&self.child.is_none()}
    fn next_work_byte_demand(&self)->Result<usize,ValueError>{if let Some(child)=self.child.as_ref(){return child.next_copy_byte_demand()}Ok(self.next_demand(0)?.copy_bytes)}
    fn next_selected_work_byte_demand(&self,body:usize)->Result<usize,ValueError>{Ok(self.next_demand(body)?.copy_bytes)}
    fn next_birth_bytes(&self,copy:usize)->Option<usize>{self.next_demand(copy).ok().map(|demand|demand.capacity_bytes)}
    fn next_close_byte_demand(&self)->Option<usize>{if self.source.is_some(){return Some(semio_framework_value::retirement::arc_custody::shared_retirement_allocation_bytes::<Cell<A>>());}self.child.as_ref().map_or(Some(0),|child|if child.terminal_is_empty(){Some(size_of_val(&**child))}else{child.next_release_byte_demand().ok()})}
    fn next_depth_demand(&self)->Result<usize,ValueError>{Ok(self.next_demand(0)?.depth)}
    fn allows_admitted_narrow_work(&self)->bool{true}
    fn terminal_release_bytes(&self)->Option<usize>{self.terminal_is_empty().then_some(size_of::<Self>())}
}
impl<A:ArtifactApp> Drop for CompletionRetirement<A>{fn drop(&mut self){assert!(std::thread::panicking()||self.terminal_is_empty(),"original completion reached Drop before its exact cell and payload returned");if self.terminal_is_empty(){unsafe{ManuallyDrop::drop(&mut self.source);ManuallyDrop::drop(&mut self.original);ManuallyDrop::drop(&mut self.child);}}}}
impl<A:ArtifactApp> RetireOwned for ArtifactToolCompletion<A>{
    type RetirementCursor=CompletionRetirement<A>;
    fn retirement_ready(&self)->bool{self.inner.claimed_empty()}
    fn retirement_seed(self)->Self::RetirementCursor{self.retirement_cursor()}
    fn retirement_birth_bytes(&self)->Option<usize>{Some(size_of::<CompletionRetirement<A>>())}
    fn retirement_cold_bytes(&self)->Option<usize>{self.inner.cold_bytes()}
    fn retirement_cold_release(self)->Result<usize,Self>{
        if self.inner.cold_bytes().is_none(){return Err(self)}
        let frame=semio_framework_value::retirement::arc_custody::shared_retirement_allocation_bytes::<Cell<A>>();
        let Some(original)=self.inner.return_alias()else{return Ok(0)};
        let held=original.value.into_inner();drop(original.authoring.into_inner());
        Ok(match held{Some(value)=>frame.saturating_add(match value.retirement_cold_release(){Ok(bytes)=>bytes,Err(_)=>unreachable!("a cold quote covers the completion value")}),None=>frame})
    }
    fn controlled_retirement_supported()->bool{true}
}

/// 🔀️ Settles one effect-shaped cursor ladder into the typed cursor frontier: Pending stays pending, a failure keeps the effect's work and an unprogressed turn waits for a wider grant.
pub(crate) fn cursor_turn(effect:&mut semio_framework_value::RetainedAllocationEffect<'_>,result:Result<semio_framework_value::RetainedCloneStep,semio_framework_value::RetirementPollExit>)->RetirementStep{
    use semio_framework_value::{RetainedCloneStep,RetirementPollExit};
    let work=effect.performed_work();
    match result{Err(RetirementPollExit::Pending(work))=>RetirementStep::Pending(work),Err(RetirementPollExit::Failed(failure))=>RetirementStep::Failure(failure,work),Ok(RetainedCloneStep::Progress(progress)|RetainedCloneStep::Complete(progress))if progress!=RetainedCloneProgress::default()||work!=0=>RetirementStep::Progress(progress,work),Ok(RetainedCloneStep::Complete(_))=>RetirementStep::Complete(work),Ok(_)=>RetirementStep::BudgetExhausted}
}
/// 📬️ Exact frame of the derived completion cleanup constructor.
pub fn derived_completion_retirement_demand<A:ArtifactApp>(value:&ArtifactToolCompletionValue<A>)->Result<semio_framework_value::RetirementDemand,ValueError>{semio_framework_value::retirement::controlled::controlled_retirement_birth_demand(value)}
/// 🎟️ Admits the original completion payload through its derived typed retirement, retaining it on every unfunded route.
pub fn derived_admit_completion_retirement<A:ArtifactApp>(value:&mut Option<ArtifactToolCompletionValue<A>>,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->semio_framework_value::RetainedWorkOutcome<Option<(Box<dyn ErasedSnapshotRetirement>,RetainedCloneProgress)>>{
 let turn=semio_framework_value::retirement::controlled::admit_typed_controlled_retirement(value,effect);
 semio_framework_value::RetainedWorkOutcome{work:turn.work,result:turn.result.map(|owner|owner.map(|(owner,progress)|(owner as Box<dyn ErasedSnapshotRetirement>,progress)))}
}

#[cfg(test)]
#[path="🧪️tests/claimed-gate.rs"]
mod claimed_gate_tests;
