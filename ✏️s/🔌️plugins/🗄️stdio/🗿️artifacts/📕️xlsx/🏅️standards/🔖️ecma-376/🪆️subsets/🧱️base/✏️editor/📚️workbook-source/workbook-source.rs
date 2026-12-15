//! 🔐 Original-issued workbook discovery and ordered sheet metadata.
use super::{Arc,OriginalTurnFailure,RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,RetirementDemand,StepContext,ValueError,XlsxSnapshot,receive_original_retained_work,size_of};
use super::workbook_entries::{WorkbookEntriesCursor,WorkbookEntryStatus};
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::cell_address::{WorkbookRelationshipCursor,WorksheetPartCursor,RelationshipTargetCursor};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::revision::{XmlNode,WorksheetChildInsertion};
use semio_s_artifact_stdio_xlsx_base_worksheet_source::{OriginalWorksheetRead,insertion_revision::InsertionRevisionOutput};

/// 🚦 The host retains caller-paid path storage and never copies sheet names.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum WorkbookSourceStep{Waiting,Progress,NeedPathBytes(usize),Entry,Complete}
/// 🔐 Identifies a held authored entry independently of its movable workbook frame.
#[derive(Clone,Copy)]
pub struct WorkbookEntryAuthority<'a>{proof:&'a InsertionRevisionOutput,owner:&'a Arc<XlsxSnapshot>,generation:u64,revision:[u8;32],sheet:usize,name:(usize,usize),id:(usize,usize),path:(usize,usize),settled:bool}
impl<'a> WorkbookEntryAuthority<'a>{
    /// 📏 Quotes the fixed source-bound authority slot.
    pub fn birth_demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Option<Self>>()+size_of::<bool>(),depth:1,..Default::default()}}
    /// 🔎 Validates the exact held entry against a freshly borrowed workbook frame.
    pub fn matches(&self,source:&WorkbookSource<'a>,cx:&StepContext<'_>)->Result<bool,ValueError>{
        if !self.settled||!std::ptr::eq(self.proof,source.proof)||!std::ptr::eq(self.owner,source.owner)||self.generation!=source.generation||self.revision!=source.revision{return Ok(false)}
        source.current(cx)?;let Some((sheet,name,id))=source.entry(cx)? else{return Ok(false)};let Some(path)=source.workbook_path(cx)? else{return Ok(false)};
        Ok(sheet==self.sheet&&(name.as_ptr() as usize,name.len())==self.name&&(id.as_ptr() as usize,id.len())==self.id&&(path.as_ptr() as usize,path.len())==self.path)
    }
    pub fn current_read(&self,cx:&StepContext<'_>)->Result<(),ValueError>{if !self.settled{return Err(ValueError::invariant("workbook authority is unsettled"))}self.proof.authenticated_read(self.generation,self.revision,self.owner,cx)?;Ok(())}
    pub fn same_workbook(&self,source:&WorkbookSource<'a>,cx:&StepContext<'_>)->Result<bool,ValueError>{
        if !self.settled||!std::ptr::eq(self.proof,source.proof)||!std::ptr::eq(self.owner,source.owner)||self.generation!=source.generation||self.revision!=source.revision{return Ok(false)}source.current(cx)?;Ok(true)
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
/// 🧭 Allocation-free workbook discovery state, advanced only with an authenticated source and a paid turn.
#[derive(Default)]
pub struct WorkbookDiscoveryCursor {
    relationship: WorkbookRelationshipCursor,
    target: RelationshipTargetCursor,
    part: WorksheetPartCursor,
    entries: WorkbookEntriesCursor,
    phase: u8,
    acknowledged: usize,
}

impl WorkbookDiscoveryCursor {
    /// 🔎 Reports the next bounded action without consuming a sheet entry.
    pub fn status(&self, snapshot: &XlsxSnapshot, path: &[u8]) -> Result<WorkbookSourceStep, ValueError> {
        if self.phase == 4 { return Ok(WorkbookSourceStep::Complete); }
        if self.phase == 3 && self.entry(snapshot)?.is_some() { return Ok(WorkbookSourceStep::Entry); }
        if self.phase == 1 {
            let target = self.relationship.target(&snapshot.opc).ok_or_else(|| ValueError::invariant("workbook relationship missing"))?;
            let need = RelationshipTargetCursor::required_capacity(b"", target);
            if path.len() < need { return Ok(WorkbookSourceStep::NeedPathBytes(need)); }
        }
        Ok(WorkbookSourceStep::Progress)
    }

    /// 🔢 Reports the number of ordered sheet entries already acknowledged.
    pub fn acknowledged(&self) -> usize { self.acknowledged }

    /// 🔗 Borrows the already normalized workbook path from caller-owned storage.
    pub fn workbook_path<'a>(&self, path: &'a [u8]) -> Result<Option<&'a [u8]>, ValueError> {
        if self.phase < 2 { return Ok(None); }
        let range = self.target.result_range(path.len()).ok_or_else(|| ValueError::invariant("workbook path incomplete"))?;
        Ok(Some(&path[range]))
    }

    /// 📍 Borrows the held ordered sheet entry from the same immutable snapshot.
    pub fn entry<'a>(&self, snapshot: &'a XlsxSnapshot) -> Result<Option<(usize, &'a str, &'a str)>, ValueError> {
        if self.phase != 3 { return Ok(None); }
        let index = self.part.part_index().ok_or_else(|| ValueError::invariant("workbook part absent"))?;
        let root = snapshot.xml_parts.get(index).and_then(|part| part.document.root.as_ref()).ok_or_else(|| ValueError::invariant("workbook root absent"))?;
        self.entries.entry(root).map_err(ValueError::invariant)
    }

    /// ➡️ Advances past one held entry after the caller has paid for the transition.
    pub fn acknowledge(&mut self, snapshot: &XlsxSnapshot) -> Result<(), ValueError> {
        if self.entry(snapshot)?.is_none() { return Err(ValueError::invariant("workbook entry absent")); }
        let next = self.acknowledged.checked_add(1).ok_or_else(|| ValueError::invariant("workbook entry count overflow"))?;
        let index = self.part.part_index().ok_or_else(|| ValueError::invariant("workbook part absent"))?;
        let root = snapshot.xml_parts.get(index).and_then(|part| part.document.root.as_ref()).ok_or_else(|| ValueError::invariant("workbook root absent"))?;
        self.entries.acknowledge(root, 1).map_err(ValueError::invariant)?;
        self.acknowledged = next;
        Ok(())
    }

    /// ⏭ Advances one relationship, normalized path byte, part byte or entry scan unit.
    pub fn advance(&mut self, snapshot: &XlsxSnapshot, path: &mut [u8]) -> Result<(), ValueError> {
        if self.status(snapshot, path)? != WorkbookSourceStep::Progress { return Err(ValueError::invariant("workbook discovery is not ready to advance")); }
        match self.phase {
            0 => { if self.relationship.advance(&snapshot.opc, 1).1 { self.phase = 1; } },
            1 => {
                let target = self.relationship.target(&snapshot.opc).ok_or_else(|| ValueError::invariant("workbook relationship missing"))?;
                let mut grant = 1;
                if self.target.advance(b"", target, path, &mut grant) { self.phase = 2; }
            },
            2 => {
                let range = self.target.result_range(path.len()).ok_or_else(|| ValueError::invariant("workbook path incomplete"))?;
                if self.part.advance(snapshot, &path[range], 1).1 {
                    if self.part.part_index().is_none() { return Err(ValueError::invariant("workbook part missing")); }
                    self.phase = 3;
                }
            },
            3 => {
                let index = self.part.part_index().ok_or_else(|| ValueError::invariant("workbook part absent"))?;
                let root = snapshot.xml_parts.get(index).and_then(|part| part.document.root.as_ref()).ok_or_else(|| ValueError::invariant("workbook root absent"))?;
                let (_, status) = self.entries.advance(root, 1).map_err(ValueError::invariant)?;
                if status == WorkbookEntryStatus::Complete { self.phase = 4; }
            },
            _ => return Err(ValueError::invariant("workbook source state invalid")),
        }
        Ok(())
    }
}

/// 🧷 Holds the exact published insertion proof and original snapshot while discovering its workbook.
pub struct WorkbookSource<'a>{
    proof:&'a InsertionRevisionOutput,owner:&'a Arc<XlsxSnapshot>,generation:u64,revision:[u8;32],path:&'a mut [u8],
    state:WorkbookDiscoveryCursor,settled:bool,
}
impl<'a> WorkbookSource<'a>{
    /// 📏 Quotes custody of the original proof and pre-admitted path slice.
    pub fn birth_demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Option<Self>>()+size_of::<bool>(),depth:1,..Default::default()}}
    /// 🎟️ Binds the workbook worker to a published proof and the genuine original issuer.
    pub fn receive(proof:&'a InsertionRevisionOutput,owner:&'a Arc<XlsxSnapshot>,generation:u64,revision:[u8;32],path:&'a mut [u8],output:&mut Option<Self>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;proof.authenticated_read(generation,revision,owner,cx)?;if output.is_some(){return Err(ValueError::invariant("workbook source output occupied").into())}
        let demand=Self::birth_demand();if cx.is_cancelled()||cx.should_yield()||cx.fuel_remaining()==0||!cx.retained_work_can_enter(demand){return Ok(false)}
        let Some((result,work))=cx.with_original_source_effect(cx.retained_grant(),|_,effect|->Result<RetainedCloneStep,ValueError>{if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}*output=Some(Self{proof,owner,generation,revision,path,state:Default::default(),settled:false});Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))})? else{return Ok(false)};
        receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;if let Some(value)=output.as_mut(){value.settled=true}Ok(output.is_some())
    }
    pub fn current(&self,cx:&StepContext<'_>)->Result<&XlsxSnapshot,ValueError>{
        if !self.settled{return Err(ValueError::invariant("workbook source receipt requires retirement"))}Ok(self.proof.authenticated_read(self.generation,self.revision,self.owner,cx)?.snapshot())
    }
    /// 🔐 Reports whether the given read is the exact authenticated Original read held by this source.
    pub fn matches_read(&self,read:&OriginalWorksheetRead,cx:&StepContext<'_>)->Result<bool,ValueError>{
        if !self.settled{return Err(ValueError::invariant("workbook source receipt requires retirement"))}Ok(std::ptr::eq(self.proof.authenticated_read(self.generation,self.revision,self.owner,cx)?,read))
    }
    pub fn insertion_tree(&self,cx:&StepContext<'_>)->Result<(&XmlNode,&XmlNode,WorksheetChildInsertion),ValueError>{
        self.current(cx)?;let (_,_,site)=self.proof.authenticate(self.generation,self.revision,self.owner,cx)?;let (root,node)=self.proof.cell_revision_tree().ok_or_else(||ValueError::invariant("insertion tree absent"))?;Ok((root,node,site))
    }
    pub fn retirement_read(&self,cx:&StepContext<'_>)->Result<(),ValueError>{self.proof.retirement_read(cx)?;Ok(())}
    pub fn is_complete(&self,cx:&StepContext<'_>)->Result<bool,ValueError>{self.current(cx)?;Ok(self.state.phase==4)}
    pub fn acknowledged(&self,cx:&StepContext<'_>)->Result<usize,ValueError>{self.current(cx)?;Ok(self.state.acknowledged)}
    /// 📏 Quotes one fixed cursor transition and at most one normalized target byte.
    pub fn demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<WorkbookRelationshipCursor>()+size_of::<RelationshipTargetCursor>()+size_of::<WorksheetPartCursor>()+size_of::<WorkbookEntriesCursor>()+size_of::<u8>()+size_of::<usize>()+size_of::<bool>()+1,depth:1,..Default::default()}}
    /// 📏 Quotes return of the short path header and admission of a larger pre-funded slice.
    pub fn path_exchange_demand()->RetirementDemand{RetirementDemand{copy_bytes:2*size_of::<Option<&mut [u8]>>()+size_of::<&mut [u8]>()+size_of::<bool>(),depth:1,..Default::default()}}
    /// 🔁 Replaces only an unused, undersized path buffer without restarting relationship discovery.
    pub fn exchange_path(&mut self,next:&mut Option<&'a mut [u8]>,old:&mut Option<&'a mut [u8]>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;let snapshot=self.current(cx)?;if self.state.phase!=1||old.is_some(){return Err(ValueError::invariant("workbook path exchange state changed").into())}
        let target=self.state.relationship.target(&snapshot.opc).ok_or_else(||ValueError::invariant("workbook relationship missing"))?;let need=RelationshipTargetCursor::required_capacity(b"",target);
        if self.path.len()>=need||next.as_ref().is_none_or(|value|value.len()<need){return Err(ValueError::invariant("workbook replacement path is not sufficient").into())}
        let demand=Self::path_exchange_demand();if cx.is_cancelled()||cx.should_yield()||cx.fuel_remaining()==0||!cx.retained_work_can_enter(demand){return Ok(false)}
        let Some((result,work))=cx.with_original_source_effect(cx.retained_grant(),|_,effect|->Result<RetainedCloneStep,ValueError>{if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}self.settled=false;*old=Some(std::mem::replace(&mut self.path,next.take().expect("replacement path checked")));Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))})? else{return Ok(false)};
        receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;self.settled=true;Ok(true)
    }
    /// 🔗 Borrows the authenticated normalized workbook part path for sheet relationship resolution.
    pub fn workbook_path(&self,cx:&StepContext<'_>)->Result<Option<&[u8]>,ValueError>{
        self.current(cx)?;self.state.workbook_path(self.path)
    }
    /// 📍 Borrows an ordered authored sheet name and relationship ID while it is ready.
    pub fn entry<'b>(&'b self,cx:&StepContext<'_>)->Result<Option<(usize,&'b str,&'b str)>,ValueError>{
        let snapshot=self.current(cx)?;self.state.entry(snapshot)
    }
    /// ⏭ Performs one paid selection, path byte, part byte or entry scan unit.
    pub fn advance(&mut self,cx:&mut StepContext<'_>)->Result<WorkbookSourceStep,OriginalTurnFailure>{
        use WorkbookSourceStep as S;cx.original_source_parent()?.validate_borrowed_context(cx)?;self.current(cx)?;
        if self.state.phase==4{return Ok(S::Complete)}if self.state.phase==3&&self.entry(cx)?.is_some(){return Ok(S::Entry)}
        if self.state.phase==1{let read=self.proof.authenticated_read(self.generation,self.revision,self.owner,cx)?;let target=self.state.relationship.target(&read.snapshot().opc).ok_or_else(||ValueError::invariant("workbook relationship missing"))?;let need=RelationshipTargetCursor::required_capacity(b"",target);if self.path.len()<need{return Ok(S::NeedPathBytes(need))}}
        let demand=Self::demand();if cx.is_cancelled()||cx.should_yield()||cx.fuel_remaining()==0||!cx.retained_work_can_enter(demand){return Ok(S::Waiting)}
        let Some((result,work))=cx.with_original_source_effect(cx.retained_grant(),|cx,effect|->Result<RetainedCloneStep,ValueError>{
            if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}self.settled=false;
            let progress=RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()};
            let snapshot=self.proof.authenticated_read(self.generation,self.revision,self.owner,cx).map_err(|error|error.with_retained_progress(progress))?.snapshot();
            self.state.advance(snapshot, self.path).map_err(|error| error.with_retained_progress(progress))?;
Ok(RetainedCloneStep::Complete(progress))
        })? else{return Ok(S::Waiting)};
        receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;self.settled=true;if self.state.phase==4{Ok(S::Complete)}else if self.state.phase==3&&self.entry(cx)?.is_some(){Ok(S::Entry)}else{Ok(S::Progress)}
    }
    /// 🎟️ Captures the held entry without borrowing this movable workbook frame.
    pub fn capture_entry(&self,output:&mut Option<WorkbookEntryAuthority<'a>>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;self.current(cx)?;if output.is_some(){return Err(ValueError::invariant("workbook entry authority occupied").into())}
        let (sheet,name,id)=self.entry(cx)?.ok_or_else(||ValueError::invariant("workbook entry absent"))?;let path=self.workbook_path(cx)?.ok_or_else(||ValueError::invariant("workbook path absent"))?;let demand=WorkbookEntryAuthority::birth_demand();
        if cx.is_cancelled()||cx.should_yield()||cx.fuel_remaining()==0||!cx.retained_work_can_enter(demand){return Ok(false)}
        let Some((result,work))=cx.with_original_source_effect(cx.retained_grant(),|_,effect|->Result<RetainedCloneStep,ValueError>{if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}*output=Some(WorkbookEntryAuthority{proof:self.proof,owner:self.owner,generation:self.generation,revision:self.revision,sheet,name:(name.as_ptr() as usize,name.len()),id:(id.as_ptr() as usize,id.len()),path:(path.as_ptr() as usize,path.len()),settled:false});Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))})? else{return Ok(false)};
        receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;if let Some(value)=output.as_mut(){value.settled=true}Ok(output.is_some())
    }
    /// ➡️ Pays to release the held metadata entry for the next physical sheet.
    pub fn acknowledge(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;self.current(cx)?;if self.entry(cx)?.is_none(){return Err(ValueError::invariant("workbook entry absent").into())}
        self.state.acknowledged.checked_add(1).ok_or_else(||ValueError::invariant("workbook entry count overflow"))?;let demand=Self::demand();if cx.is_cancelled()||cx.should_yield()||cx.fuel_remaining()==0||!cx.retained_work_can_enter(demand){return Ok(false)}
        let Some((result,work))=cx.with_original_source_effect(cx.retained_grant(),|cx,effect|->Result<RetainedCloneStep,ValueError>{if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}self.settled=false;let progress=RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()};let snapshot=self.proof.authenticated_read(self.generation,self.revision,self.owner,cx).map_err(|error|error.with_retained_progress(progress))?.snapshot();self.state.acknowledge(snapshot).map_err(|error|error.with_retained_progress(progress))?;Ok(RetainedCloneStep::Complete(progress))})? else{return Ok(false)};
        receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;self.settled=true;Ok(true)
    }
    /// 📏 Quotes atomic acknowledgement of the held entry and its authority.
    pub fn captured_acknowledgement_demand()->RetirementDemand{let mut demand=Self::demand();demand.copy_bytes+=size_of::<Option<WorkbookEntryAuthority<'_>>>();demand}
    /// ➡️ Retires the authority in the same recorded effect that acknowledges the entry.
    pub fn acknowledge_captured(&mut self,authority:&mut Option<WorkbookEntryAuthority<'a>>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;self.current(cx)?;if !authority.as_ref().is_some_and(|value|value.matches(self,cx).unwrap_or(false)){return Err(ValueError::invariant("workbook entry authority changed").into())}
        self.state.acknowledged.checked_add(1).ok_or_else(||ValueError::invariant("workbook entry count overflow"))?;let demand=Self::captured_acknowledgement_demand();if cx.is_cancelled()||cx.should_yield()||cx.fuel_remaining()==0||!cx.retained_work_can_enter(demand){return Ok(false)}
        let Some((result,work))=cx.with_original_source_effect(cx.retained_grant(),|cx,effect|->Result<RetainedCloneStep,ValueError>{if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}self.settled=false;let progress=RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()};let snapshot=self.proof.authenticated_read(self.generation,self.revision,self.owner,cx).map_err(|error|error.with_retained_progress(progress))?.snapshot();self.state.acknowledge(snapshot).map_err(|error|error.with_retained_progress(progress))?;*authority=None;Ok(RetainedCloneStep::Complete(progress))})? else{return Ok(false)};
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
