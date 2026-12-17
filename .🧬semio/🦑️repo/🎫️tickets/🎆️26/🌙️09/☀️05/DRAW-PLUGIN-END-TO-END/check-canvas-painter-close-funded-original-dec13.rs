use semio_framework_job::{RetainedCloneGrant,RetainedCloneProgress,OperationId,Generation,OriginalTurnFailure,RetainedCloneStep,receive_original_retained_work};
use semio_framework_job_testing_caller::OriginalJobFixtureCaller;
use semio_framework_value::{RetainedWorkOutcome,ValueError};
#[derive(Debug)] enum CanvasPainterCloseError { Capacity, Layer(()) }
/// 🧯 Preserves the exact close or effect failure and any completed original units.
pub enum CanvasPainterBatchError { Close(CanvasPainterCloseError), Effect(semio_framework_value::ValueError) }
/// 🧾 Keeps the partial receipt with its original close failure.
pub struct CanvasPainterBatchFailure { pub error:CanvasPainterBatchError, pub progress:semio_framework_job::RetainedCloneProgress }
impl CanvasPainterBatchFailure {
    /// 📤 Transfers the original effect failure or a typed-close classification with its receipt.
    pub fn into_value_error(self)->semio_framework_value::ValueError { match self.error {CanvasPainterBatchError::Effect(error)=>error.with_retained_progress(self.progress),CanvasPainterBatchError::Close(CanvasPainterCloseError::Capacity)=>semio_framework_value::ValueError::invariant("Canvas painter retirement capacity").with_retained_progress(self.progress),CanvasPainterBatchError::Close(CanvasPainterCloseError::Layer(_))=>semio_framework_value::ValueError::invariant("Canvas layer retirement capacity").with_retained_progress(self.progress)} }
}


#[derive(Clone,Copy)] enum CanvasPainterCloseStep { Pending, Complete }
struct Parts;impl Parts {fn is_empty(&self)->bool{true}}
struct CanvasPainterClose { parts:Parts, terminal:bool, entries:Vec<Vec<u8>>, done:usize, fail_at:Option<usize> }
impl CanvasPainterClose {
 fn next_demand(&self)->Result<RetainedCloneGrant,CanvasPainterCloseError>{if self.fail_at==Some(self.done){return Err(CanvasPainterCloseError::Capacity)}Ok(RetainedCloneGrant{maximum_items:1,maximum_release_bytes:self.entries.last().map_or(0,Vec::capacity),maximum_depth:1,..Default::default()})}
 fn close_step(&mut self, grant:RetainedCloneGrant)->Result<(CanvasPainterCloseStep,RetainedCloneProgress),CanvasPainterCloseError>{let d=self.next_demand()?;assert_eq!(grant,d,"child gets exact quoted grant");if grant.maximum_items<1||grant.maximum_release_bytes<d.maximum_release_bytes||grant.maximum_depth<1{return Ok((CanvasPainterCloseStep::Pending,Default::default()))}if let Some(value)=self.entries.pop(){drop(value);self.done+=1;Ok((CanvasPainterCloseStep::Pending,RetainedCloneProgress{copied_items:1,released_bytes:d.maximum_release_bytes,..Default::default()}))}else{self.terminal=true;Ok((CanvasPainterCloseStep::Complete,RetainedCloneProgress{copied_items:1,..Default::default()}))}}
    /// 🔂 Retires a bounded run on one original effect with exact partial receipts.
    pub fn close_batch(&mut self,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>,maximum_steps:usize)->Result<(CanvasPainterCloseStep,semio_framework_job::RetainedCloneProgress),CanvasPainterBatchFailure>{
        use semio_framework_job::RetainedCloneProgress;
        let mut left=effect.grant();let mut total=RetainedCloneProgress::default();
        let overhead=std::mem::size_of::<semio_framework_job::RetainedCloneGrant>()+std::mem::size_of::<RetainedCloneProgress>()+std::mem::size_of::<CanvasPainterCloseStep>()+std::mem::size_of::<usize>();
        let limit=if self.parts.is_empty(){maximum_steps.min(16)}else{maximum_steps.min(1)};
        for _ in 0..limit {
            let demand=self.next_demand().map_err(|error|CanvasPainterBatchFailure{error:CanvasPainterBatchError::Close(error),progress:total})?;
            if self.terminal{return Ok((CanvasPainterCloseStep::Complete,total))}
            let Some(copy)=demand.maximum_copy_bytes.checked_add(overhead) else{return Err(CanvasPainterBatchFailure{error:CanvasPainterBatchError::Close(CanvasPainterCloseError::Capacity),progress:total})};
            let Some(items)=demand.maximum_items.checked_add(1) else{return Err(CanvasPainterBatchFailure{error:CanvasPainterBatchError::Close(CanvasPainterCloseError::Capacity),progress:total})};
            if left.maximum_items<items||left.maximum_copy_bytes<copy||left.maximum_capacity_bytes<demand.maximum_capacity_bytes||left.maximum_release_bytes<demand.maximum_release_bytes||left.maximum_depth<demand.maximum_depth{return Ok((CanvasPainterCloseStep::Pending,total))}
            match effect.performed(1){Ok(true)=>{},Ok(false)=>return Ok((CanvasPainterCloseStep::Pending,total)),Err(error)=>return Err(CanvasPainterBatchFailure{error:CanvasPainterBatchError::Effect(error),progress:total})}
            let (step,mut progress)=self.close_step(demand).map_err(|error|CanvasPainterBatchFailure{error:CanvasPainterBatchError::Close(error),progress:total})?;
            let header=RetainedCloneProgress{copied_items:1,copied_bytes:overhead,..Default::default()};
            progress=progress.checked_add(header).map_err(|error|CanvasPainterBatchFailure{error:CanvasPainterBatchError::Effect(error),progress:total})?;
            total=total.checked_add(progress).map_err(|error|CanvasPainterBatchFailure{error:CanvasPainterBatchError::Effect(error),progress:total})?;
            if progress.copied_items>left.maximum_items||progress.copied_bytes>left.maximum_copy_bytes||progress.retained_capacity_bytes>left.maximum_capacity_bytes||progress.released_bytes>left.maximum_release_bytes{return Err(CanvasPainterBatchFailure{error:CanvasPainterBatchError::Close(CanvasPainterCloseError::Capacity),progress:total})}
            left.maximum_items-=progress.copied_items;left.maximum_copy_bytes-=progress.copied_bytes;left.maximum_capacity_bytes-=progress.retained_capacity_bytes;left.maximum_release_bytes-=progress.released_bytes;
            if matches!(step,CanvasPainterCloseStep::Complete){return Ok((step,total))}
        }
        Ok((CanvasPainterCloseStep::Pending,total))
    }


}
const STOCK:RetainedCloneGrant=RetainedCloneGrant{maximum_items:1<<20,maximum_copy_bytes:1<<24,maximum_capacity_bytes:1<<24,maximum_release_bytes:1<<24,maximum_depth:128};
fn caller()->OriginalJobFixtureCaller{let mut job=OriginalJobFixtureCaller::admit(OperationId(1091),Generation(9),STOCK,||Some(0),u64::MAX,1<<22);job.retain_dispatch().unwrap();job.renew_each_turn(1024,1<<22);job}
fn run(batch:bool)->(usize,usize){let mut job=caller();let mut owner=CanvasPainterClose{parts:Parts,terminal:false,entries:(0..32).map(|_|vec![1u8;32]).collect(),done:0,fail_at:None};let mut turns=0;let mut released=0;while !owner.terminal{turns+=1;assert!(turns<1000);let progress=job.turn(STOCK,|cx|cx.with_original_retirement(|cx|{let Some((value,work))=cx.with_original_source_effect(STOCK,|_,effect|owner.close_batch(effect,if batch{16}else{1}))? else{return Ok(Default::default())};let (step,p)=value.map_err(|e|e.into_value_error())?;receive_original_retained_work::<ValueError>(cx,RetainedWorkOutcome{result:Ok(match step{CanvasPainterCloseStep::Pending=>RetainedCloneStep::Progress(p),CanvasPainterCloseStep::Complete=>RetainedCloneStep::Complete(p)}),work})?;Ok(p)})).unwrap();released+=progress.released_bytes}assert_eq!(released,1024);drop(owner);let copied=job.cumulative_receipt().copied_bytes;job.retire_exact();(turns,copied)}
#[test] fn bounded_batch_reduces_actual_original_turn_receipts(){let one=run(false);let many=run(true);println!("single {:?}, batch {:?}",one,many);assert!(many.0<one.0&&many.1<=one.1)}
#[test] fn denied_grant_retains_all_owned_values(){let mut job=caller();let mut owner=CanvasPainterClose{parts:Parts,terminal:false,entries:(0..2).map(|_|vec![1u8;32]).collect(),done:0,fail_at:None};let denied=RetainedCloneGrant{maximum_release_bytes:0,..STOCK};job.turn(denied,|cx|cx.with_original_retirement(|cx|{let(value,work)=cx.with_original_source_effect(denied,|_,effect|owner.close_batch(effect,16))?.unwrap();let (_,p)=value.map_err(|e|e.into_value_error())?;assert_eq!(p,Default::default());assert_eq!(work,0);Ok(())})).unwrap();assert_eq!(owner.entries.len(),2);while !owner.terminal{job.turn(STOCK,|cx|cx.with_original_retirement(|cx|{let(value,work)=cx.with_original_source_effect(STOCK,|_,effect|owner.close_batch(effect,16))?.unwrap();let(step,p)=value.map_err(|e|e.into_value_error())?;receive_original_retained_work::<ValueError>(cx,RetainedWorkOutcome{result:Ok(match step{CanvasPainterCloseStep::Pending=>RetainedCloneStep::Progress(p),CanvasPainterCloseStep::Complete=>RetainedCloneStep::Complete(p)}),work})?;Ok(())})).unwrap()}drop(owner);job.retire_exact();}
#[test] fn error_after_work_preserves_paid_partial_receipt(){let mut job=caller();let mut owner=CanvasPainterClose{parts:Parts,terminal:false,entries:(0..4).map(|_|vec![1u8;32]).collect(),done:0,fail_at:Some(2)};let error=job.turn(STOCK,|cx|cx.with_original_retirement(|cx|{let(value,work)=cx.with_original_source_effect(STOCK,|_,effect|owner.close_batch(effect,16))?.unwrap();let failure=match value{Ok(_)=>panic!("expected error"),Err(e)=>e};assert_eq!(failure.progress.released_bytes,64);receive_original_retained_work::<ValueError>(cx,RetainedWorkOutcome{result:Err(failure.into_value_error()),work})?;Ok(())})).unwrap_err();assert_eq!(error.effects.released_bytes,64);assert_eq!(owner.entries.len(),2);owner.fail_at=None;while !owner.terminal{job.turn(STOCK,|cx|cx.with_original_retirement(|cx|{let(value,work)=cx.with_original_source_effect(STOCK,|_,effect|owner.close_batch(effect,16))?.unwrap();let(step,p)=value.map_err(|e|e.into_value_error())?;receive_original_retained_work::<ValueError>(cx,RetainedWorkOutcome{result:Ok(match step{CanvasPainterCloseStep::Pending=>RetainedCloneStep::Progress(p),CanvasPainterCloseStep::Complete=>RetainedCloneStep::Complete(p)}),work})?;Ok(())})).unwrap()}drop(owner);job.retire_exact();}
