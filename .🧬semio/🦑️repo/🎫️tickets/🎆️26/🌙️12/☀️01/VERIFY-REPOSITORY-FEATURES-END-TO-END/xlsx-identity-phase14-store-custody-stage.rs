//! 🧷 Prepared Store source custody and paid original-read retirement.
use std::mem::size_of;
use semio_plugin::ArtifactApp;
use semio_plugin::retained_command::ArtifactCommandInputs;
use semio_framework_job::{InteractiveJobCloseStep,OriginalTurnFailure,StepContext};
use semio_framework_value::{ErasedSnapshotRetirement,RetainedWorkOutcome,RetainedWorkPoll,RetirementDemand,ValueError};
use semio_framework_value::retained_clone::RetainedCloneProgress;
use store::os_store::snapshot_read::{SnapshotRead,artifact_retirement_owned_birth_demands,artifact_retirement_admit_owned,artifact_retirement_box_demands,artifact_retirement_box_close_step};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSnapshot;
use semio_s_artifact_stdio_xlsx_base_inferences::standards::v_ecma_376::subsets::base::schema::inferences::cell_address::WorksheetAddressCursor;
use super::phase14_adapter::Phase14Source;
use super::phase14_cut::CutSource;
use super::phase14_handoff;

/// 🎒 Owns Store-read custody only while the phase-14 future is not using it.
pub struct Phase14StoreCustody {
    read:Option<SnapshotRead<XlsxSnapshot>>,
    source:Option<Phase14Source>,
    closing:Option<Box<dyn ErasedSnapshotRetirement>>,
    loan_key:Option<(usize,(usize,u16,u64),u64,[u8;32])>,
}

impl Phase14StoreCustody {
    /// 🌱 Creates an empty, already-owned custody slot.
    pub fn empty()->Self {Self{read:None,source:None,closing:None,loan_key:None}}

    /// 📥 Takes the issuing command read exactly once, retaining it even if subsequent projection fails.
    pub fn take_current<A:ArtifactApp<Snapshot=XlsxSnapshot>>(&mut self,input:&ArtifactCommandInputs<'_,A>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure> {
        if self.read.is_some()||self.source.is_some()||self.closing.is_some()||self.loan_key.is_some(){return Err(ValueError::invariant("phase14 custody occupied").into());}
        let demand=RetirementDemand{copy_bytes:size_of::<Option<SnapshotRead<XlsxSnapshot>>>(),depth:1,..Default::default()};
        if cx.is_cancelled()||cx.should_yield()||!cx.admit_work_step(demand)?||cx.retained_grant().maximum_items<2{return Ok(false);}
        cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()})?;
        let generation=input.operation.generation;let revision=input.operation.canonical_base_revision;
        let Some(read)=input.snapshot_read.take_current(generation,revision,cx)? else{return Ok(false);};
        self.read=Some(read);
        Ok(true)
    }

    /// 🧭 Checks issuer and snapshot identity and moves the paid read into a source slot.
    pub fn prepare<A:ArtifactApp<Snapshot=XlsxSnapshot>>(&mut self,input:&ArtifactCommandInputs<'_,A>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        Phase14Source::capture_metered(&mut self.read,&mut self.source,input,cx)
    }

    /// 🎯 Checks the live address projection against the exact captured Store source.
    pub fn target<A:ArtifactApp<Snapshot=XlsxSnapshot>>(&self,cursor:&WorksheetAddressCursor,input:&ArtifactCommandInputs<'_,A>)->Result<Option<(usize,[usize;1])>,ValueError>{
        let source=self.source.as_ref().ok_or_else(||ValueError::invariant("phase14 prepared source missing"))?;
        if !source.matches(input){return Err(ValueError::invariant("phase14 source no longer current"));}
        let owner=input.snapshot_owner.ok_or_else(||ValueError::invariant("phase14 owner missing"))?;
        let Some(target)=cursor.revision_target(owner).map_err(ValueError::invariant)? else{return Ok(None);};
        let part=target.part_index();
        let root=source.worksheet_root(part).ok_or_else(||ValueError::invariant("phase14 worksheet root missing"))?;
        if !std::ptr::eq(root,target.root()){return Err(ValueError::invariant("phase14 worksheet source changed"));}
        Ok(Some((part,target.path())))
    }

    /// 🚀 Moves the prepared source to the future's caller-owned input slot.
    pub fn take_source(&mut self,output:&mut Option<Phase14Source>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        if self.source.is_none()||self.loan_key.is_some()||output.is_some(){return Err(ValueError::invariant("phase14 source transfer slot mismatch").into());}
        let demand=RetirementDemand{copy_bytes:2*size_of::<Option<Phase14Source>>(),depth:1,..Default::default()};
        if !phase14_handoff::admit(cx,demand,false)?{return Ok(false);}
        let grant=cx.retained_grant();
        let Some((result,performed))=cx.with_original_source_effect(grant,|_,effect|->Result<bool,ValueError>{
            if !effect.performed(1)?{return Ok(false);}
            *output=self.source.take();self.loan_key=output.as_ref().map(CutSource::key);Ok(true)
        })? else {return Ok(false);};
        cx.consume_fuel(u64::try_from(performed).unwrap_or(u64::MAX));result.map_err(Into::into)
    }

    /// 📨 Receives returned source custody under the initiating original-retirement turn.
    pub fn return_source(&mut self,source:&mut Option<Phase14Source>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        if self.read.is_some()||self.source.is_some()||self.closing.is_some()||self.loan_key.is_none()||source.as_ref().map(CutSource::key)!=self.loan_key{return Err(ValueError::invariant("phase14 source return slot mismatch").into());}
        let demand=RetirementDemand{copy_bytes:size_of::<Option<Phase14Source>>()+size_of::<Option<SnapshotRead<XlsxSnapshot>>>(),depth:1,..Default::default()};
        if !phase14_handoff::admit(cx,demand,true)?{return Ok(false);}
        let grant=cx.retained_grant();
        let Some((result,performed))=cx.with_original_source_effect(grant,|_,effect|->Result<bool,ValueError>{
            if !effect.performed(1)?{return Ok(false);}
            self.read=Some(source.take().ok_or_else(||ValueError::invariant("phase14 source disappeared"))?.into_read());self.loan_key=None;Ok(true)
        })? else {return Ok(false);};
        cx.consume_fuel(u64::try_from(performed).unwrap_or(u64::MAX));result.map_err(Into::into)
    }

    /// 📏 Quotes Store-owned read retirement or the retained child cursor's next close.
    pub fn close_demands(&self,copy:usize)->Result<RetirementDemand,ValueError>{
        if self.source.is_some()||self.loan_key.is_some(){return Err(ValueError::invariant("phase14 prepared source requires return first"));}
        if let Some(active)=&self.closing{artifact_retirement_box_demands(active,copy)}else{artifact_retirement_owned_birth_demands(&self.read)}
    }

    /// ♻️ Delegates release of the original issuer read to its Store-owned retirement cursor.
    pub fn close_step(&mut self,cx:&mut StepContext<'_>)->Result<InteractiveJobCloseStep,OriginalTurnFailure>{
        let demand=self.close_demands(cx.retained_grant().maximum_copy_bytes)?;
        semio_framework_job::close_original_source_effect_step(cx,demand,|effect|{
            if self.closing.is_some(){return artifact_retirement_box_close_step(&mut self.closing,effect.grant().maximum_copy_bytes,effect);}
            let turn=artifact_retirement_admit_owned(&mut self.read,&mut self.closing,effect);
            RetainedWorkPoll::Complete(RetainedWorkOutcome{result:turn.result.map_err(Into::into),work:turn.work})
        })
    }

    /// ✅ Confirms neither read nor its Store retirement owner remains here.
    pub fn is_empty(&self)->bool{self.read.is_none()&&self.source.is_none()&&self.closing.is_none()&&self.loan_key.is_none()}
}
