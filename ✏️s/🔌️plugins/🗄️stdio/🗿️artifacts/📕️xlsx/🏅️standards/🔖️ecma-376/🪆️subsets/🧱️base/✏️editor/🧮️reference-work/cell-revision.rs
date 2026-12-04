//! 🔐 Original staged-cell revision for a singleton array destination.
use super::{singleton::SingletonDestination,NumericPreview,OriginalWorksheetRead,XlsxSnapshot,Arc,StepContext,OriginalTurnFailure,RetirementDemand,ValueError,RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,receive_original_retained_work,size_of};
use semio_s_artifact_stdio_xlsx_base_worksheet_source::{insertion_revision::InsertionRevisionOutput,inverse_address::InverseAddressCheck,inverse_proved::ProvedArrayInverse};
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::set_array_anchor::inverse_transfer::ArrayAnchorInverseOwners;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::revision::{poll_original_insertion_revision_seeded_guarded,RevisionHashStream,RevisionPollTurn,WorksheetChildInsertion,XmlNode};
use std::{future::{Future,poll_fn},sync::Mutex,task::Poll};

/// 🧷 Retains immutable original proofs and the exact virtual inserted-cell path.
#[derive(Clone,Copy)]
pub struct CellRevisionInput<'a>{
    pub(super) proof:&'a InsertionRevisionOutput,witness:&'a SingletonDestination,preview:&'a NumericPreview,owner:&'a Arc<XlsxSnapshot>,addresses:&'a InverseAddressCheck,authored:&'a ProvedArrayInverse,owners:&'a ArrayAnchorInverseOwners,
    generation:u64,revision:[u8;32],site:WorksheetChildInsertion,path:[usize;3],settled:bool,
}
impl<'a> CellRevisionInput<'a>{
    pub(super) fn same_source(&self,other:&Self)->bool{
        std::ptr::eq(self.proof,other.proof)&&std::ptr::eq(self.witness,other.witness)&&std::ptr::eq(self.preview,other.preview)&&Arc::ptr_eq(self.owner,other.owner)&&std::ptr::eq(self.addresses,other.addresses)&&std::ptr::eq(self.authored,other.authored)&&std::ptr::eq(self.owners,other.owners)&&self.generation==other.generation&&self.revision==other.revision&&self.site==other.site&&self.path==other.path&&self.settled&&other.settled
    }
    /// 📏 Quotes fixed request admission.
    pub fn birth_demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Option<Self>>()+size_of::<bool>(),depth:1,..Default::default()}}
    fn current(&self,cx:&StepContext<'_>)->Result<&OriginalWorksheetRead,ValueError>{
        let read=self.proof.authenticated_read(self.generation,self.revision,self.owner,cx)?;
        if !self.settled||!self.witness.matches(read,self.generation,self.revision,self.owner,self.preview,cx){return Err(ValueError::invariant("cell revision original source changed"))}
        if self.proof.staged_formula_identity(self.generation,self.revision,self.owner,cx)?!=self.witness.formula{return Err(ValueError::invariant("cell revision formula identity changed"))}
        let preview=self.preview.original_creation_preview(read,self.generation,self.revision,self.owner,cx)?;
        if !self.authored.authenticate(self.addresses,self.proof,preview,self.owners,self.generation,self.revision,self.owner,cx)?{return Err(ValueError::invariant("cell revision authored formula is unverified"))}
        Ok(read)
    }
    /// 🎟️ Binds a singleton to the same staged insertion and original Store read.
    pub fn receive(proof:&'a InsertionRevisionOutput,witness:&'a SingletonDestination,preview:&'a NumericPreview,owner:&'a Arc<XlsxSnapshot>,addresses:&'a InverseAddressCheck,authored:&'a ProvedArrayInverse,owners:&'a ArrayAnchorInverseOwners,generation:u64,revision:[u8;32],output:&mut Option<Self>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        let read=proof.authenticated_read(generation,revision,owner,cx)?;
        if output.is_some()||!witness.matches(read,generation,revision,owner,preview,cx){return Err(ValueError::invariant("cell revision source changed").into())}
        if proof.staged_formula_identity(generation,revision,owner,cx)?!=witness.formula{return Err(ValueError::invariant("cell revision formula identity changed").into())}
        let original=preview.original_creation_preview(read,generation,revision,owner,cx)?;if !authored.authenticate(addresses,proof,original,owners,generation,revision,owner,cx)?{return Err(ValueError::invariant("cell revision authored formula is unverified").into())}
        let (_,node,site)=proof.authenticate(generation,revision,owner,cx)?;
        let path=match (witness.row,site){
            (None,WorksheetChildInsertion::Row{sheet_data,row}) if sheet_data==witness.sheet_data&&row==witness.child=>[sheet_data,row,0],
            (Some(expected),WorksheetChildInsertion::Cell{sheet_data,row,cell}) if sheet_data==witness.sheet_data&&row==expected&&cell==witness.child=>[sheet_data,row,cell],
            _=>return Err(ValueError::invariant("cell revision insertion site changed").into()),
        };
        let cell=match site{WorksheetChildInsertion::Cell{..}=>node,WorksheetChildInsertion::Row{..}=>{let XmlNode::Element{children,..}=node else{return Err(ValueError::invariant("inserted row changed").into())};let [cell]=children.as_slice() else{return Err(ValueError::invariant("inserted row is not singular").into())};cell}};
        let XmlNode::Element{attrs,..}=cell else{return Err(ValueError::invariant("inserted cell changed").into())};
        let [address]=attrs.as_slice() else{return Err(ValueError::invariant("inserted cell has unsupported attributes").into())};
        if address.name!="r"||address.value!=witness.coordinates.reference(){return Err(ValueError::invariant("inserted cell reference changed").into())}
        let demand=Self::birth_demand();if cx.is_cancelled()||cx.should_yield()||cx.fuel_remaining()==0||!cx.retained_work_can_enter(demand){return Ok(false)}
        let Some((result,units))=cx.with_original_source_effect(cx.retained_grant(),|cx,effect|->Result<RetainedCloneStep,ValueError>{
            if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}
            let read=proof.authenticated_read(generation,revision,owner,cx)?;if !witness.matches(read,generation,revision,owner,preview,cx){return Err(ValueError::invariant("cell revision source changed"))}
            if proof.staged_formula_identity(generation,revision,owner,cx)?!=witness.formula{return Err(ValueError::invariant("cell revision formula identity changed"))}
            let original=preview.original_creation_preview(read,generation,revision,owner,cx)?;if !authored.authenticate(addresses,proof,original,owners,generation,revision,owner,cx)?{return Err(ValueError::invariant("cell revision authored formula is unverified"))}
            *output=Some(Self{proof,witness,preview,owner,addresses,authored,owners,generation,revision,site,path,settled:false});
            Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
        })? else{return Ok(false)};
        receive_original_retained_work(cx,RetainedWorkOutcome{result,work:units})?;if let Some(value)=output.as_mut(){value.settled=true}Ok(output.is_some())
    }
    /// 📍 Reports the physical cell path after source-authenticated admission.
    pub fn path(&self)->[usize;3]{self.path}
    /// ♻️ Returns an unused request on the original stale-safe source.
    pub fn close(output:&mut Option<Self>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        let Some(value)=output.as_ref() else{return Ok(true)};value.proof.retirement_read(cx)?;
        let demand=Self::birth_demand();if cx.retirement_should_yield()||!cx.admit_work_step(demand)?{return Ok(false)}
        let Some((result,units))=cx.with_original_source_effect(cx.retained_grant(),|_,effect|->Result<RetainedCloneStep,ValueError>{if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}*output=None;Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))})? else{return Ok(false)};
        receive_original_retained_work(cx,RetainedWorkOutcome{result,work:units})?;Ok(output.is_none())
    }
}

/// 🔒 Holds a completed cell-path hash and the same immutable original proofs.
pub struct CellRevisionOutput<'a>{pub(super) input:CellRevisionInput<'a>,result:Result<RevisionHashStream,&'static str>,pub(super) published:bool}
impl CellRevisionOutput<'_>{
    /// 🔐 Rechecks the original source before borrowing the exact cell revision.
    pub fn authenticate(&self,cx:&StepContext<'_>)->Result<(&RevisionHashStream,[usize;3]),ValueError>{
        if !self.published{return Err(ValueError::invariant("cell revision result is not published"))}self.input.current(cx)?;let stream=self.result.as_ref().map_err(|error|ValueError::invariant(*error))?;Ok((stream,self.input.path))
    }
    pub(super) fn details(&self,cx:&StepContext<'_>)->Result<(&SingletonDestination,&semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::cell_address::XlsxWorksheetAddress,[&XmlNode;4],u64,[usize;3]),ValueError>{
        if !self.published{return Err(ValueError::invariant("cell revision result is not published"))}let read=self.input.current(cx)?;let stream=self.result.as_ref().map_err(|error|ValueError::invariant(*error))?;
        let original=self.input.preview.original_creation_preview(read,self.input.generation,self.input.revision,self.input.owner,cx)?;
        let (worksheet,_)=original.inverse_source(read.snapshot()).map_err(ValueError::invariant)?;
        if std::ptr::from_ref(worksheet) as usize!=self.input.witness.worksheet{return Err(ValueError::invariant("cell revision worksheet identity changed"))}
        let (root,staged)=self.input.proof.cell_revision_tree().ok_or_else(||ValueError::invariant("cell revision tree changed"))?;
        let XmlNode::Element{children,..}=root else{return Err(ValueError::invariant("cell revision root changed"))};
        let data=children.get(self.input.path[0]).ok_or_else(||ValueError::invariant("cell revision data changed"))?;
        let (row,cell)=match self.input.site{
            WorksheetChildInsertion::Row{..}=>{let XmlNode::Element{children,..}=staged else{return Err(ValueError::invariant("cell revision row changed"))};(staged,children.first().ok_or_else(||ValueError::invariant("cell revision cell missing"))?)},
            WorksheetChildInsertion::Cell{row,..}=>{let XmlNode::Element{children,..}=data else{return Err(ValueError::invariant("cell revision data changed"))};(children.get(row).ok_or_else(||ValueError::invariant("cell revision row changed"))?,staged)},
        };
        Ok((self.input.witness,worksheet,[root,data,row,cell],stream.hash_value(),self.input.path))
    }
    pub(super) fn retirement_read(&self,cx:&StepContext<'_>)->Result<&OriginalWorksheetRead,ValueError>{self.input.proof.retirement_read(cx)}
    /// ♻️ Returns the completed proof on the original stale-safe source.
    pub fn close(output:&mut Option<Self>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        let Some(value)=output.as_ref() else{return Ok(true)};value.input.proof.retirement_read(cx)?;
        let demand=RetirementDemand{copy_bytes:size_of::<Option<Self>>(),depth:1,..Default::default()};if cx.retirement_should_yield()||!cx.admit_work_step(demand)?{return Ok(false)}
        let Some((result,units))=cx.with_original_source_effect(cx.retained_grant(),|_,effect|->Result<RetainedCloneStep,ValueError>{if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}*output=None;Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))})? else{return Ok(false)};
        receive_original_retained_work(cx,RetainedWorkOutcome{result,work:units})?;Ok(output.is_none())
    }
}

/// 📦 Returns the immutable proof with the exact original shared turn-control owner.
pub struct CellRevisionTurnOutput<'a>{pub(super) proof:CellRevisionOutput<'a>,pub(super) control:Arc<Mutex<RevisionPollTurn>>}
impl<'a> CellRevisionTurnOutput<'a>{
    /// 🔐 Borrows the completed source-bound cell proof.
    pub fn proof(&self)->&CellRevisionOutput<'a>{&self.proof}
    /// 📏 Quotes the original proof and shared-control handback.
    pub fn split_demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Option<Self>>()+size_of::<Option<CellRevisionOutput<'a>>>()+size_of::<Option<Arc<Mutex<RevisionPollTurn>>>>(),depth:1,..Default::default()}}
    /// ♻️ Returns the proof and exact future-owned control on the original retirement source.
    pub fn split(input:&mut Option<Self>,proof:&mut Option<CellRevisionOutput<'a>>,control:&mut Option<Arc<Mutex<RevisionPollTurn>>>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        let Some(value)=input.as_ref() else{return Ok(false)};value.proof.input.proof.retirement_read(cx)?;
        if proof.is_some()||control.is_some(){return Err(ValueError::invariant("cell revision return slots occupied").into())}
        let demand=Self::split_demand();if cx.retirement_should_yield()||!cx.admit_work_step(demand)?{return Ok(false)}
        let Some((result,units))=cx.with_original_source_effect(cx.retained_grant(),|_,effect|->Result<RetainedCloneStep,ValueError>{
            if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}
            let value=input.take().expect("cell revision output checked");*proof=Some(value.proof);*control=Some(value.control);
            Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
        })? else{return Ok(false)};
        receive_original_retained_work(cx,RetainedWorkOutcome{result,work:units})?;Ok(input.is_none())
    }
}

/// 🧵 Runs the existing pinned insertion cursor with the owned original control.
pub async fn run<'a>(input:CellRevisionInput<'a>,control:Arc<Mutex<RevisionPollTurn>>)->CellRevisionTurnOutput<'a>{
    let turns=control.as_ref();
    let path=input.path;let site=input.site;
    let (input,_,result)=poll_original_insertion_revision_seeded_guarded(input,|value|value.proof.cell_revision_tree(),path,RevisionHashStream::default(),turns,|value|value.settled&&value.proof.cell_revision_current(),site).await;
    let copy_bytes=size_of::<CellRevisionTurnOutput<'a>>()+size_of::<CellRevisionInput<'a>>();let mut announced=false;
    let result=poll_fn(|_|{
        let mut turn=turns.lock().expect("single cell revision driver");
        if !announced{announced=true;turn.return_copy_bytes=copy_bytes;return Poll::Pending}
        let (funded,copy,_,_)=turn.take_grants();if !funded{return Poll::Pending}
        turn.copy_required=copy_bytes;if copy<copy_bytes{return Poll::Pending}
        turn.work=1;turn.copied=copy_bytes;turn.return_copy_bytes=0;
        Poll::Ready(if turn.cancel{Err("cell revision cancelled")}else if !input.proof.cell_revision_current(){Err("cell revision source changed")}else{result})
    }).await;
    CellRevisionTurnOutput{proof:CellRevisionOutput{input,result,published:false},control}
}

/// 📐 Reports the future's exact layout before reserving pinned storage.
pub fn future_layout<'a>()->std::alloc::Layout{
    fn layout<'a,F:Future<Output=CellRevisionTurnOutput<'a>>+Send>(_:fn(CellRevisionInput<'a>,Arc<Mutex<RevisionPollTurn>>)->F)->std::alloc::Layout{std::alloc::Layout::new::<F>()}
    layout(run)
}

#[path = "cell-birth.rs"]
pub mod birth;
#[path = "cell-driver.rs"]
pub mod driver;
#[path = "cell-control.rs"]
pub mod control;
