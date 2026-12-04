//! 📖️ Original worksheet read and revision ownership.
use semio_os_kernel as store;
use semio_plugin::retained_command::{ArtifactCommandSnapshotRead,__job::{close_original_source_effect_step,receive_original_retained_work,InteractiveJobCloseStep,OriginalSourceBinding,OriginalTurnFailure,StepContext}};
use semio_framework_value::{ErasedSnapshotRetirement,RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,RetainedWorkPoll,RetirementDemand,ValueError};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSnapshot;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::revision::RevisionPollTurn;
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::cell_address::WorksheetAddressCursor;
use store::os_store::snapshot_read::{SnapshotRead,artifact_retirement_owned_birth_demands,artifact_retirement_admit_owned,artifact_retirement_box_demands,artifact_retirement_box_close_step};
use std::{mem::size_of,sync::{Arc,Mutex}};

/// 🎟️ Retains one prepaid source-bound transfer between original one-item turns.
#[derive(Default)]
pub struct WorksheetReadCapture{credit:Option<WorksheetReadCredit>}
struct WorksheetReadCredit{
    binding:OriginalSourceBinding,
    generation:u64,
    revision:[u8;32],
    owner:usize,
    carrier:usize,
    settled:bool,
}
impl Drop for WorksheetReadCapture{
    fn drop(&mut self){assert!(std::thread::panicking()||self.credit.is_none(),"worksheet read capture requires completion or paid cancellation");}
}
impl WorksheetReadCapture{
    /// 📏 Quotes credit creation and the subsequent original read/output slot transfers.
    pub fn prepare_demand()->RetirementDemand{
        RetirementDemand{copy_bytes:2*size_of::<Option<WorksheetReadCredit>>()+size_of::<bool>()+2*size_of::<Option<SnapshotRead<XlsxSnapshot>>>()+size_of::<Option<OriginalWorksheetRead>>(),depth:1,..Default::default()}
    }
    pub fn prepared(&self)->bool{self.credit.is_some()}

    /// 🎚️ Quotes either the metadata preparation or the original read transfer.
    pub fn next_demand(&self)->RetirementDemand{
        if self.credit.is_some(){RetirementDemand{depth:1,..Default::default()}}else{Self::prepare_demand()}
    }
    /// 📉 Quotes closing an unused credit in its original retirement turn.
    pub fn close_demand(&self)->RetirementDemand{
        if self.credit.is_none(){return RetirementDemand::default();}
        RetirementDemand{copy_bytes:size_of::<Option<WorksheetReadCredit>>(),depth:1,..Default::default()}
    }
    /// 🧾 Pays the transfer metadata without moving the command's original read.
    pub fn prepare(&mut self,input:&ArtifactCommandSnapshotRead<'_,XlsxSnapshot>,generation:u64,revision:[u8;32],owner:&Arc<XlsxSnapshot>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if self.credit.is_some(){return Err(ValueError::invariant("worksheet read transfer already prepared").into());}
        if input.operation.generation!=generation||input.operation.canonical_base_revision!=revision||!input.source.is_some_and(|source|source.matches(cx)){
            return Err(ValueError::invariant("worksheet read preparation source changed").into());
        }
        let carrier=input.original.ok_or_else(||ValueError::invariant("worksheet read carrier absent"))? as *const _ as usize;
        let demand=Self::prepare_demand();
        if cx.is_cancelled()||cx.should_yield()||cx.fuel_remaining()==0||!cx.retained_work_can_enter(demand){return Ok(false);}
        let grant=cx.retained_grant();let binding=OriginalSourceBinding::borrow(cx);
        let Some((result,work))=cx.with_original_source_effect(grant,|_,effect|->Result<RetainedCloneStep,ValueError>{
            if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()));}
            self.credit=Some(WorksheetReadCredit{binding,generation,revision,owner:Arc::as_ptr(owner) as usize,carrier,settled:false});
            Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
        })? else{return Ok(false);};
        receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;
        if let Some(credit)=self.credit.as_mut(){credit.settled=true;}
        Ok(self.credit.is_some())
    }
    /// 📥 Uses the credit only for the same source, operation, carrier and snapshot owner.
    pub fn take(&mut self,input:&ArtifactCommandSnapshotRead<'_,XlsxSnapshot>,generation:u64,revision:[u8;32],owner:&Arc<XlsxSnapshot>,output:&mut Option<OriginalWorksheetRead>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if output.is_some(){return Err(ValueError::invariant("worksheet read result slot occupied").into());}
        let credit=self.credit.as_ref().ok_or_else(||ValueError::invariant("worksheet read transfer is not prepared"))?;
        let carrier=input.original.map(|original|original as *const _ as usize);
        if !credit.settled||!credit.binding.matches(cx)||!input.source.is_some_and(|source|source==credit.binding)||credit.generation!=generation||credit.revision!=revision||credit.owner!=Arc::as_ptr(owner) as usize||carrier!=Some(credit.carrier){
            return Err(ValueError::invariant("worksheet read transfer authority changed").into());
        }
        {
            let original=input.original.ok_or_else(||ValueError::invariant("worksheet read carrier absent"))?;
            let Ok(read)=original.try_borrow() else{return Ok(false);};
            let read=read.as_ref().ok_or_else(||ValueError::invariant("worksheet original read absent"))?;
            if read.lease_identity().is_none()||!read.commit_authority_matches(generation,revision)||!std::ptr::eq(read.get(),owner.as_ref()){
                return Err(ValueError::invariant("worksheet original read changed").into());
            }
        }
        let Some(read)=input.take_current(generation,revision,cx)? else{return Ok(false);};
        let lease=read.lease_identity();
        *output=Some(OriginalWorksheetRead{read:Some(read),lease,generation,revision,owner:credit.owner,binding:credit.binding});
        self.credit=None;
        Ok(true)
    }
    /// ♻️ Returns an unused transfer credit on its original retirement source.
    pub fn cancel(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        let Some(credit)=self.credit.as_ref() else{return Ok(true);};
        if !credit.binding.matches(cx)||!cx.original_retirement_active(){return Err(ValueError::invariant("worksheet read credit needs original retirement").into());}
        let demand=self.close_demand();
        if cx.retirement_should_yield()||!cx.admit_work_step(demand)?{return Ok(false);}
        let grant=cx.retained_grant();
        let Some((result,work))=cx.with_original_source_effect(grant,|_,effect|->Result<RetainedCloneStep,ValueError>{
            if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()));}
            self.credit=None;
            Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
        })? else{return Ok(false);};
        receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;
        Ok(self.credit.is_none())
    }
}

/// 📦 Owns the exact issuing Store read while the worksheet worker borrows its snapshot.
pub struct OriginalWorksheetRead {
    read:Option<SnapshotRead<XlsxSnapshot>>,
    lease:Option<(usize,u16,u64)>,
    generation:u64,
    revision:[u8;32],
    owner:usize,
    binding:OriginalSourceBinding,
}
impl Drop for OriginalWorksheetRead{
    fn drop(&mut self){assert!(std::thread::panicking()||self.read.is_none(),"worksheet Store read needs controlled retirement");}
}
impl OriginalWorksheetRead{
    /// 🧷 Reports whether this owner still retains its original read.
    pub fn has_read(&self)->bool{self.read.is_some()}
    /// 🌳 Borrows the exact immutable Store-owned snapshot without creating an alias.
    pub fn snapshot(&self)->&XlsxSnapshot{self.read.as_ref().expect("live worksheet Store read").get()}
    /// 🪪 Returns the original issuer lease identity.
    pub fn lease(&self)->Option<(usize,u16,u64)>{self.lease}
    /// 🔐 Rechecks the original issuer and its captured operation.
    pub fn current(&self)->bool{
        self.read.as_ref().is_some_and(|read|self.lease.is_some()&&read.lease_identity()==self.lease&&read.commit_authority_matches(self.generation,self.revision)&&read.get() as *const XlsxSnapshot as usize==self.owner)
    }
    /// 🧭 Checks that the current turn is the initiating physical source.
    pub fn matches_turn(&self,cx:&StepContext<'_>)->bool{self.binding.matches(cx)}
    /// 🪪 Checks the exact original operation binding without exposing its fields.
    pub fn matches_binding(&self,binding:OriginalSourceBinding)->bool{self.binding==binding}
    pub fn retained_scratch_read(&self)->Result<&SnapshotRead<XlsxSnapshot>,ValueError>{
        self.read.as_ref().filter(|read|
            self.lease.is_some() && read.lease_identity()==self.lease && std::ptr::from_ref(read.get()) as usize==self.owner
        ).ok_or_else(||ValueError::invariant("worksheet scratch requires its issued original Store read"))
    }
    /// 📎 Lends the exact issued read to scratch work on its original source.
    pub fn scratch_issuer(&self,cx:&StepContext<'_>)->Result<(&SnapshotRead<XlsxSnapshot>,u64,[u8;32]),ValueError>{
        let read=self.retained_scratch_read()?;
        if !self.binding.matches(cx) || !(cx.original_retirement_active()||read.commit_authority_matches(self.generation,self.revision)){
            return Err(ValueError::invariant("worksheet scratch requires its original source and current Store revision"));
        }
        Ok((read,self.generation,self.revision))
    }
    /// ✅ Checks the fresh operation and exact snapshot owner before publication.
    pub fn matches(&self,generation:u64,revision:[u8;32],owner:&Arc<XlsxSnapshot>)->bool{
        self.current()&&generation==self.generation&&revision==self.revision&&std::ptr::eq(self.snapshot(),owner.as_ref())
    }

    /// 🧵 Runs the live revision on the original cursor and returns both original owners.
    pub async fn run_revision(self,cursor:Box<WorksheetAddressCursor>,turns:&Mutex<RevisionPollTurn>)->(Box<WorksheetAddressCursor>,Self,Result<(),&'static str>){
        cursor.into_retained_revision(self,Self::snapshot,turns,Self::current).await
    }

    /// 📉 Quotes transfer of the live issuer read into its Store retirement owner.
    pub fn begin_close_demand()->RetirementDemand{
        RetirementDemand{copy_bytes:size_of::<Option<SnapshotRead<XlsxSnapshot>>>()+size_of::<Option<WorksheetReadRetirement>>(),depth:1,..Default::default()}
    }

    /// ♻️ Moves this exact read to its paid Store-owned retirement slot.
    pub fn begin_close(&mut self,output:&mut Option<WorksheetReadRetirement>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if !self.matches_turn(cx){return Err(ValueError::invariant("worksheet read source turn changed").into());}
        if output.is_some(){return Err(ValueError::invariant("worksheet read retirement slot occupied").into());}
        if self.read.is_none(){return Err(ValueError::invariant("worksheet Store read already transferred").into());}
        if !cx.original_retirement_active(){return Err(ValueError::invariant("worksheet read needs original retirement").into());}
        let demand=Self::begin_close_demand();
        if cx.retirement_should_yield()||!cx.admit_work_step(demand)?{return Ok(false);}
        let grant=cx.retained_grant();
        let Some((result,work))=cx.with_original_source_effect(grant,|_,effect|->Result<RetainedCloneStep,ValueError>{
            if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()));}
            *output=Some(WorksheetReadRetirement{read:self.read.take(),closing:None,binding:self.binding});
            Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
        })? else{return Ok(false);};
        receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;
        Ok(output.is_some())
    }
}

/// 🧹 Retains the original read and its Store-owned child until closure completes.
pub struct WorksheetReadRetirement{
    read:Option<SnapshotRead<XlsxSnapshot>>,
    closing:Option<Box<dyn ErasedSnapshotRetirement>>,
    binding:OriginalSourceBinding,
}
impl Drop for WorksheetReadRetirement{
    fn drop(&mut self){assert!(std::thread::panicking()||self.is_empty(),"worksheet Store read retirement incomplete");}
}
impl WorksheetReadRetirement{
    /// 📏 Reports the next real Store-read retirement demand.
    pub fn demand(&self,copy:usize)->Result<RetirementDemand,ValueError>{
        if let Some(active)=self.closing.as_ref(){artifact_retirement_box_demands(active,copy)}else{artifact_retirement_owned_birth_demands(&self.read)}
    }
    /// ⏭️ Drives one Store-owned original retirement turn.
    pub fn close_step(&mut self,cx:&mut StepContext<'_>)->Result<InteractiveJobCloseStep,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if !self.binding.matches(cx){return Err(ValueError::invariant("worksheet read retirement source changed").into());}
        let demand=self.demand(cx.retained_grant().maximum_copy_bytes)?;
        close_original_source_effect_step(cx,demand,|effect|{
            if self.closing.is_some(){return artifact_retirement_box_close_step(&mut self.closing,effect.grant().maximum_copy_bytes,effect);}
            let turn=artifact_retirement_admit_owned(&mut self.read,&mut self.closing,effect);
            RetainedWorkPoll::Complete(RetainedWorkOutcome{result:turn.result.map_err(Into::into),work:turn.work})
        })
    }
    /// ✅ Confirms the captured read and retirement child have both returned.
    pub fn is_empty(&self)->bool{self.read.is_none()&&self.closing.is_none()}
}


#[path = "effect.rs"]
pub mod effect;
#[path = "revision.rs"]
pub mod revision;
#[path = "future-birth.rs"]
pub mod future_birth;
#[path = "control.rs"]
pub mod control;
#[path = "preview-close.rs"]
pub mod preview_close;
#[path = "session.rs"]
pub mod session;
#[path = "worksheet-cursor.rs"]
pub mod worksheet_cursor;
