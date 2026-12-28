//! 🔐 Original-issued workbook discovery and ordered sheet metadata.
use semio_framework_value::{RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,RetirementDemand,ValueError};
use semio_plugin::retained_command::__job::{receive_original_retained_work,OriginalTurnFailure,StepContext};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSnapshot;
use std::{mem::size_of,sync::Arc};
use semio_s_artifact_stdio_xlsx_base_workbook_selection::{workbook_discovery::{WorkbookDiscoveryCursor,WorkbookDiscoveryStep},workbook_epoch::{WorkbookEpochCursor,WorkbookEpochStep}};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::iso_date::XlsxIsoEpoch;

use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::revision::{XmlNode,WorksheetChildInsertion};
use crate::{OriginalWorksheetRead,insertion_revision::InsertionRevisionOutput};
use std::sync::atomic::{AtomicU64, Ordering};
use semio_plugin::retained_command::__job::OriginalSourceBinding;

static SOURCE_ADMISSIONS: AtomicU64 = AtomicU64::new(1);
fn next_source_admission(counter:&AtomicU64)->Result<WorkbookSourceIdentity,ValueError>{counter.fetch_update(Ordering::Relaxed,Ordering::Relaxed,|id|id.checked_add(1)).map(WorkbookSourceIdentity).map_err(|_|ValueError::invariant("workbook source admission identity exhausted"))}
/// 🪪 Names one paid source admission without conferring Store authority.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct WorkbookSourceIdentity(u64);

/// 🚦 The host retains caller-paid path storage and never copies sheet names.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum WorkbookSourceStep{Waiting,Progress,NeedPathBytes(usize),Entry,Complete}
impl From<WorkbookDiscoveryStep> for WorkbookSourceStep{fn from(value:WorkbookDiscoveryStep)->Self{match value{WorkbookDiscoveryStep::Progress=>Self::Progress,WorkbookDiscoveryStep::NeedPathBytes(need)=>Self::NeedPathBytes(need),WorkbookDiscoveryStep::Entry=>Self::Entry,WorkbookDiscoveryStep::Complete=>Self::Complete}}}
#[derive(Clone,Copy)]
enum WorkbookProof<'a>{Insertion(&'a InsertionRevisionOutput),Original{read:&'a OriginalWorksheetRead,binding:OriginalSourceBinding}}
impl<'a> WorkbookProof<'a>{
    fn same(self,other:Self)->bool{match(self,other){(Self::Insertion(a),Self::Insertion(b))=>std::ptr::eq(a,b),(Self::Original{read:a,binding:x},Self::Original{read:b,binding:y})=>std::ptr::eq(a,b)&&x==y,_=>false}}
    fn authenticated_read(self,generation:u64,revision:[u8;32],owner:&Arc<XlsxSnapshot>,cx:&StepContext<'_>)->Result<&'a OriginalWorksheetRead,ValueError>{match self{Self::Insertion(proof)=>proof.authenticated_read(generation,revision,owner,cx),Self::Original{read,binding}=>{if !binding.matches(cx)||!read.matches_turn(cx)||!read.matches(generation,revision,owner){return Err(ValueError::invariant("workbook original read changed"))}read.scratch_issuer(cx)?;Ok(read)}}}
    fn retirement_read(self,cx:&StepContext<'_>)->Result<(),ValueError>{match self{Self::Insertion(proof)=>{proof.retirement_read(cx)?;Ok(())},Self::Original{read,binding}=>{if !cx.original_retirement_active()||!binding.matches(cx)||!read.matches_turn(cx){return Err(ValueError::invariant("workbook original retirement changed"))}read.scratch_issuer(cx)?;Ok(())}}}
}
/// 🔐 Identifies a held authored entry independently of its movable workbook frame.
#[derive(Clone,Copy)]
pub struct WorkbookEntryAuthority<'a>{proof:WorkbookProof<'a>,owner:&'a Arc<XlsxSnapshot>,generation:u64,revision:[u8;32],source:WorkbookSourceIdentity,sheet:usize,name:(usize,usize),id:(usize,usize),path:(usize,usize),settled:bool}
impl<'a> WorkbookEntryAuthority<'a>{
    /// 📏 Quotes the fixed source-bound authority slot.
    pub fn birth_demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Option<Self>>()+size_of::<bool>(),depth:1,..Default::default()}}
    /// 🔎 Validates the exact held entry against a freshly borrowed workbook frame.
    pub fn matches(&self,source:&WorkbookSource<'a>,cx:&StepContext<'_>)->Result<bool,ValueError>{
        if !self.settled||self.source!=source.admission||!self.proof.same(source.proof)||!std::ptr::eq(self.owner,source.owner)||self.generation!=source.generation||self.revision!=source.revision{return Ok(false)}
        source.current(cx)?;let Some((sheet,name,id))=source.entry(cx)? else{return Ok(false)};let Some(path)=source.workbook_path(cx)? else{return Ok(false)};
        Ok(sheet==self.sheet&&(name.as_ptr() as usize,name.len())==self.name&&(id.as_ptr() as usize,id.len())==self.id&&(path.as_ptr() as usize,path.len())==self.path)
    }
    pub fn current_read(&self,cx:&StepContext<'_>)->Result<(),ValueError>{if !self.settled{return Err(ValueError::invariant("workbook authority is unsettled"))}self.proof.authenticated_read(self.generation,self.revision,self.owner,cx)?;Ok(())}
    pub fn same_workbook(&self,source:&WorkbookSource<'a>,cx:&StepContext<'_>)->Result<bool,ValueError>{
        if !self.settled||!self.proof.same(source.proof)||!std::ptr::eq(self.owner,source.owner)||self.generation!=source.generation||self.revision!=source.revision{return Ok(false)}source.current(cx)?;Ok(true)
    }
    pub fn retirement_read(&self,cx:&StepContext<'_>)->Result<(),ValueError>{self.proof.retirement_read(cx)?;Ok(())}
    /// 📏 Quotes retirement of the allocation-free authority slot.
    pub fn close_demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Option<Self>>(),depth:1,..Default::default()}}
    /// ♻️ Returns the authority on the original issuer, including after staleness.
    pub fn close(output:&mut Option<Self>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;let Some(value)=output.as_ref() else{return Ok(true)};value.proof.retirement_read(cx)?;let demand=Self::close_demand();if cx.retirement_should_yield()||!cx.admit_work_step(demand)?{return Ok(false)}
        let Some((result,work))=cx.with_original_source_effect(cx.retained_grant(),|_,effect|->Result<RetainedCloneStep,ValueError>{if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}*output=None;Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))})? else{return Ok(false)};receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;Ok(output.is_none())
    }
}
/// 🧷 Holds the exact published insertion proof and original snapshot while discovering its workbook.
pub struct WorkbookSource<'a>{
    proof:WorkbookProof<'a>,owner:&'a Arc<XlsxSnapshot>,generation:u64,revision:[u8;32],path:&'a mut [u8],
    state:WorkbookDiscoveryCursor,epoch:WorkbookEpochCursor,epoch_result:Option<XlsxIsoEpoch>,settled:bool,admission:WorkbookSourceIdentity,
}
impl<'a> WorkbookSource<'a>{
    /// 📏 Quotes custody of the original proof and pre-admitted path slice.
    pub fn birth_demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Option<Self>>()+size_of::<bool>(),depth:1,..Default::default()}}
    /// 🎟️ Binds the workbook worker to a published proof and the genuine original issuer.
    pub fn receive(proof:&'a InsertionRevisionOutput,owner:&'a Arc<XlsxSnapshot>,generation:u64,revision:[u8;32],path:&'a mut [u8],output:&mut Option<Self>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;proof.authenticated_read(generation,revision,owner,cx)?;if output.is_some(){return Err(ValueError::invariant("workbook source output occupied").into())}
        let demand=Self::birth_demand();if cx.is_cancelled()||cx.should_yield()||cx.fuel_remaining()==0||!cx.retained_work_can_enter(demand){return Ok(false)}
        let Some((result,work))=cx.with_original_source_effect(cx.retained_grant(),|_,effect|->Result<RetainedCloneStep,ValueError>{if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}let mark=RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()};let admission=next_source_admission(&SOURCE_ADMISSIONS).map_err(|error|error.with_retained_progress(mark))?;*output=Some(Self{proof:WorkbookProof::Insertion(proof),owner,generation,revision,path,state:Default::default(),epoch:Default::default(),epoch_result:None,settled:false,admission});Ok(RetainedCloneStep::Complete(mark))})? else{return Ok(false)};
        receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;if let Some(value)=output.as_mut(){value.settled=true}Ok(output.is_some())
    }
    /// 🎟️ Binds to an exact live original Store read without an insertion overlay.
    pub fn receive_original(read:&'a OriginalWorksheetRead,owner:&'a Arc<XlsxSnapshot>,generation:u64,revision:[u8;32],path:&'a mut [u8],output:&mut Option<Self>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        let proof=WorkbookProof::Original{read,binding:OriginalSourceBinding::borrow(cx)};proof.authenticated_read(generation,revision,owner,cx)?;if output.is_some(){return Err(ValueError::invariant("workbook source output occupied").into())}
        let demand=Self::birth_demand();if cx.is_cancelled()||cx.should_yield()||cx.fuel_remaining()==0||!cx.retained_work_can_enter(demand){return Ok(false)}
        let Some((result,work))=cx.with_original_source_effect(cx.retained_grant(),|cx,effect|->Result<RetainedCloneStep,ValueError>{if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}let mark=RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()};proof.authenticated_read(generation,revision,owner,cx).map_err(|error|error.with_retained_progress(mark))?;let admission=next_source_admission(&SOURCE_ADMISSIONS).map_err(|error|error.with_retained_progress(mark))?;*output=Some(Self{proof,owner,generation,revision,path,state:Default::default(),epoch:Default::default(),epoch_result:None,settled:false,admission});Ok(RetainedCloneStep::Complete(mark))})? else{return Ok(false)};
        receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;if let Some(value)=output.as_mut(){value.settled=true}Ok(output.is_some())
    }
    pub fn current(&self,cx:&StepContext<'_>)->Result<&XlsxSnapshot,ValueError>{
        if !self.settled{return Err(ValueError::invariant("workbook source receipt requires retirement"))}Ok(self.proof.authenticated_read(self.generation,self.revision,self.owner,cx)?.snapshot())
    }
    /// 🪪 Returns the current source admission identity after original validation.
    pub fn admission_identity(&self,cx:&StepContext<'_>)->Result<WorkbookSourceIdentity,ValueError>{self.current(cx)?;Ok(self.admission)}
    /// ♻️ Returns the same admission identity under stale-safe original retirement.
    pub fn retirement_admission_identity(&self,cx:&StepContext<'_>)->Result<WorkbookSourceIdentity,ValueError>{self.retirement_read(cx)?;Ok(self.admission)}
    /// 🔎 Reports whether discovery is bound directly to an original Store read.
    pub fn is_original_read(&self,cx:&StepContext<'_>)->Result<bool,ValueError>{self.current(cx)?;Ok(matches!(self.proof,WorkbookProof::Original{..}))}
    /// 🔐 Reports whether the given read is the exact authenticated Original read held by this source.
    pub fn matches_read(&self,read:&OriginalWorksheetRead,cx:&StepContext<'_>)->Result<bool,ValueError>{
        if !self.settled{return Err(ValueError::invariant("workbook source receipt requires retirement"))}Ok(std::ptr::eq(self.proof.authenticated_read(self.generation,self.revision,self.owner,cx)?,read))
    }
    pub fn insertion_tree(&self,cx:&StepContext<'_>)->Result<(&XmlNode,&XmlNode,WorksheetChildInsertion),ValueError>{
        self.current(cx)?;let WorkbookProof::Insertion(proof)=self.proof else{return Err(ValueError::invariant("workbook source has no insertion tree"))};let (_,_,site)=proof.authenticate(self.generation,self.revision,self.owner,cx)?;let (root,node)=proof.cell_revision_tree().ok_or_else(||ValueError::invariant("insertion tree absent"))?;Ok((root,node,site))
    }
    /// 🔎 Identifies an insertion-overlay worksheet, if this source has one.
    pub fn is_insertion_root(&self,root:&XmlNode,cx:&StepContext<'_>)->Result<bool,ValueError>{self.current(cx)?;match self.proof{WorkbookProof::Insertion(_)=>Ok(std::ptr::eq(self.insertion_tree(cx)?.0,root)),WorkbookProof::Original{..}=>Ok(false)}}
    pub fn retirement_read(&self,cx:&StepContext<'_>)->Result<(),ValueError>{self.proof.retirement_read(cx)?;Ok(())}
    pub fn is_complete(&self,cx:&StepContext<'_>)->Result<bool,ValueError>{self.current(cx)?;Ok(self.state.is_complete())}
    pub fn acknowledged(&self,cx:&StepContext<'_>)->Result<usize,ValueError>{self.current(cx)?;Ok(self.state.acknowledged())}
    /// 📏 Quotes one fixed cursor transition and at most one normalized target byte.
    pub fn demand()->RetirementDemand{RetirementDemand{copy_bytes:2*size_of::<WorkbookDiscoveryCursor>()+size_of::<bool>()+1,depth:1,..Default::default()}}
    /// 📏 Quotes return of the short path header and admission of a larger pre-funded slice.
    pub fn path_exchange_demand()->RetirementDemand{RetirementDemand{copy_bytes:2*size_of::<Option<&mut [u8]>>()+size_of::<&mut [u8]>()+size_of::<bool>(),depth:1,..Default::default()}}
    /// 🔁 Replaces only an unused, undersized path buffer without restarting relationship discovery.
    pub fn exchange_path(&mut self,next:&mut Option<&'a mut [u8]>,old:&mut Option<&'a mut [u8]>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;let snapshot=self.current(cx)?;if old.is_some(){return Err(ValueError::invariant("workbook path exchange state changed").into())}
        let WorkbookDiscoveryStep::NeedPathBytes(need)=self.state.status(snapshot,self.path).map_err(ValueError::invariant)? else{return Err(ValueError::invariant("workbook path exchange state changed").into())};
        if self.path.len()>=need||next.as_ref().is_none_or(|value|value.len()<need){return Err(ValueError::invariant("workbook replacement path is not sufficient").into())}
        let demand=Self::path_exchange_demand();if cx.is_cancelled()||cx.should_yield()||cx.fuel_remaining()==0||!cx.retained_work_can_enter(demand){return Ok(false)}
        let Some((result,work))=cx.with_original_source_effect(cx.retained_grant(),|_,effect|->Result<RetainedCloneStep,ValueError>{if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}self.settled=false;*old=Some(std::mem::replace(&mut self.path,next.take().expect("replacement path checked")));Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))})? else{return Ok(false)};
        receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;self.settled=true;Ok(true)
    }
    /// 🔗 Borrows the authenticated normalized workbook part path for sheet relationship resolution.
    pub fn workbook_path(&self,cx:&StepContext<'_>)->Result<Option<&[u8]>,ValueError>{
        self.current(cx)?;self.state.workbook_path(self.path).map_err(ValueError::invariant)
    }
    /// 📅 Returns the paid epoch only from this current authenticated original workbook.
    pub fn epoch(&self,cx:&StepContext<'_>)->Result<Option<XlsxIsoEpoch>,ValueError>{self.current(cx)?;Ok(self.epoch_result)}
    /// ⏭ Advances one paid workbook-property observation after workbook part discovery.
    pub fn advance_epoch(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;self.current(cx)?;
        if self.epoch_result.is_some(){return Ok(false)}
        let snapshot=self.current(cx)?;
        self.state.workbook_root(snapshot).map_err(ValueError::invariant)?.ok_or_else(||ValueError::invariant("workbook epoch root not ready"))?;
        let demand=RetirementDemand{copy_bytes:size_of::<WorkbookEpochCursor>()+size_of::<Option<XlsxIsoEpoch>>()+size_of::<bool>(),depth:1,..Default::default()};
        if cx.is_cancelled()||cx.should_yield()||cx.fuel_remaining()==0||!cx.retained_work_can_enter(demand){return Ok(false)}
        let Some((result,work))=cx.with_original_source_effect(cx.retained_grant(),|cx,effect|->Result<RetainedCloneStep,ValueError>{
            if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}
            self.settled=false;
            let progress=RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()};
            let snapshot=self.proof.authenticated_read(self.generation,self.revision,self.owner,cx).map_err(|error|error.with_retained_progress(progress))?.snapshot();
            let root=self.state.workbook_root(snapshot).map_err(|error|ValueError::invariant(error).with_retained_progress(progress))?.ok_or_else(||ValueError::invariant("workbook epoch root not ready").with_retained_progress(progress))?;
            if let WorkbookEpochStep::Ready(epoch)=self.epoch.advance(root,1).map_err(|error|ValueError::invariant(error).with_retained_progress(progress))?.1{self.epoch_result=Some(epoch)}
            Ok(RetainedCloneStep::Complete(progress))
        })? else{return Ok(false)};
        receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;self.settled=true;Ok(true)
    }
    /// 📍 Borrows an ordered authored sheet name and relationship ID while it is ready.
    pub fn entry<'b>(&'b self,cx:&StepContext<'_>)->Result<Option<(usize,&'b str,&'b str)>,ValueError>{
        let snapshot=self.current(cx)?;self.state.entry(snapshot).map_err(ValueError::invariant)
    }
    /// ⏭ Performs one paid selection, path byte, part byte or entry scan unit.
    pub fn advance(&mut self,cx:&mut StepContext<'_>)->Result<WorkbookSourceStep,OriginalTurnFailure>{
        use WorkbookSourceStep as S;cx.original_source_parent()?.validate_borrowed_context(cx)?;self.current(cx)?;
        let snapshot=self.current(cx)?;match self.state.status(snapshot,self.path).map_err(ValueError::invariant)?{WorkbookDiscoveryStep::Progress=>{},step=>return Ok(step.into())}
        let demand=Self::demand();if cx.is_cancelled()||cx.should_yield()||cx.fuel_remaining()==0||!cx.retained_work_can_enter(demand){return Ok(S::Waiting)}
        let Some((result,work))=cx.with_original_source_effect(cx.retained_grant(),|cx,effect|->Result<RetainedCloneStep,ValueError>{
            if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}self.settled=false;
            let progress=RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()};
            let snapshot=self.proof.authenticated_read(self.generation,self.revision,self.owner,cx).map_err(|error|error.with_retained_progress(progress))?.snapshot();
            self.state.advance(snapshot, self.path).map_err(|error| ValueError::invariant(error).with_retained_progress(progress))?;
Ok(RetainedCloneStep::Complete(progress))
        })? else{return Ok(S::Waiting)};
        receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;self.settled=true;Ok(self.state.status(self.current(cx)?,self.path).map_err(ValueError::invariant)?.into())
    }
    /// 🎟️ Captures the held entry without borrowing this movable workbook frame.
    pub fn capture_entry(&self,output:&mut Option<WorkbookEntryAuthority<'a>>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;self.current(cx)?;if output.is_some(){return Err(ValueError::invariant("workbook entry authority occupied").into())}
        let (sheet,name,id)=self.entry(cx)?.ok_or_else(||ValueError::invariant("workbook entry absent"))?;let path=self.workbook_path(cx)?.ok_or_else(||ValueError::invariant("workbook path absent"))?;let demand=WorkbookEntryAuthority::birth_demand();
        if cx.is_cancelled()||cx.should_yield()||cx.fuel_remaining()==0||!cx.retained_work_can_enter(demand){return Ok(false)}
        let Some((result,work))=cx.with_original_source_effect(cx.retained_grant(),|_,effect|->Result<RetainedCloneStep,ValueError>{if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}*output=Some(WorkbookEntryAuthority{proof:self.proof,owner:self.owner,generation:self.generation,revision:self.revision,source:self.admission,sheet,name:(name.as_ptr() as usize,name.len()),id:(id.as_ptr() as usize,id.len()),path:(path.as_ptr() as usize,path.len()),settled:false});Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))})? else{return Ok(false)};
        receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;if let Some(value)=output.as_mut(){value.settled=true}Ok(output.is_some())
    }
    /// ➡️ Pays to release the held metadata entry for the next physical sheet.
    pub fn acknowledge(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;self.current(cx)?;if self.entry(cx)?.is_none(){return Err(ValueError::invariant("workbook entry absent").into())}
        self.state.acknowledged().checked_add(1).ok_or_else(||ValueError::invariant("workbook entry count overflow"))?;let demand=Self::demand();if cx.is_cancelled()||cx.should_yield()||cx.fuel_remaining()==0||!cx.retained_work_can_enter(demand){return Ok(false)}
        let Some((result,work))=cx.with_original_source_effect(cx.retained_grant(),|cx,effect|->Result<RetainedCloneStep,ValueError>{if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}self.settled=false;let progress=RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()};let snapshot=self.proof.authenticated_read(self.generation,self.revision,self.owner,cx).map_err(|error|error.with_retained_progress(progress))?.snapshot();self.state.acknowledge(snapshot).map_err(|error|ValueError::invariant(error).with_retained_progress(progress))?;Ok(RetainedCloneStep::Complete(progress))})? else{return Ok(false)};
        receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;self.settled=true;Ok(true)
    }
    /// 📏 Quotes atomic acknowledgement of the held entry and its authority.
    pub fn captured_acknowledgement_demand()->RetirementDemand{let mut demand=Self::demand();demand.copy_bytes+=size_of::<Option<WorkbookEntryAuthority<'_>>>();demand}
    /// ➡️ Retires the authority in the same recorded effect that acknowledges the entry.
    pub fn acknowledge_captured(&mut self,authority:&mut Option<WorkbookEntryAuthority<'a>>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;self.current(cx)?;if !authority.as_ref().is_some_and(|value|value.matches(self,cx).unwrap_or(false)){return Err(ValueError::invariant("workbook entry authority changed").into())}
        self.state.acknowledged().checked_add(1).ok_or_else(||ValueError::invariant("workbook entry count overflow"))?;let demand=Self::captured_acknowledgement_demand();if cx.is_cancelled()||cx.should_yield()||cx.fuel_remaining()==0||!cx.retained_work_can_enter(demand){return Ok(false)}
        let Some((result,work))=cx.with_original_source_effect(cx.retained_grant(),|cx,effect|->Result<RetainedCloneStep,ValueError>{if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}self.settled=false;let progress=RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()};let snapshot=self.proof.authenticated_read(self.generation,self.revision,self.owner,cx).map_err(|error|error.with_retained_progress(progress))?.snapshot();self.state.acknowledge(snapshot).map_err(|error|ValueError::invariant(error).with_retained_progress(progress))?;*authority=None;Ok(RetainedCloneStep::Complete(progress))})? else{return Ok(false)};
        receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;self.settled=true;Ok(authority.is_none())
    }
    /// 📏 Quotes return of the source frame and borrowed path header.
    pub fn close_demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Option<Self>>(),depth:1,..Default::default()}}
    /// ♻️ Returns the frame and path to their caller under the original stale-safe issuer.
    pub fn close(output:&mut Option<Self>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;let Some(value)=output.as_ref() else{return Ok(true)};value.proof.retirement_read(cx)?;let demand=Self::close_demand();if cx.retirement_should_yield()||!cx.admit_work_step(demand)?{return Ok(false)}
        let Some((result,work))=cx.with_original_source_effect(cx.retained_grant(),|_,effect|->Result<RetainedCloneStep,ValueError>{if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}*output=None;Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))})? else{return Ok(false)};receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;Ok(output.is_none())
    }
}
