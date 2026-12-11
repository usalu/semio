//! ➕️ Original Store-read custody for an inserted worksheet revision.
use super::OriginalWorksheetRead;
use semio_framework_value::{RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,RetirementDemand,ValueError};
use semio_plugin::retained_command::__job::{receive_original_retained_work,OriginalSourceBinding,OriginalTurnFailure,StepContext};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::{
    snapshot::XlsxSnapshot,
    vocabulary::revision::{poll_original_insertion_revision_seeded_guarded,RevisionHashStream,RevisionPollTurn,WorksheetChildInsertion,XmlNode},
};
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::recalculation::ArrayCreationPreview;
use std::{future::{Future,poll_fn},mem::size_of,sync::{Arc,Mutex},task::Poll};

/// 📍 Binds one completed vacancy preview to its original Store lease and physical insertion site.
#[derive(Clone,Copy,PartialEq,Eq)]
pub struct InsertionRevisionTarget {
    binding:OriginalSourceBinding,
    lease:(usize,u16,u64),
    generation:u64,
    revision:[u8;32],
    owner:usize,
    part:usize,
    path:[usize;1],
    insertion:WorksheetChildInsertion,
    settled:bool,
}
impl InsertionRevisionTarget {
    /// 📏️ Quotes admission into the original resident target slot.
    pub fn demand()->RetirementDemand { RetirementDemand{copy_bytes:size_of::<Option<Self>>()+size_of::<bool>(),depth:1,..Default::default()} }

    /// 🎟️ Admits only the completed preview of this exact issued Store snapshot.
    pub fn receive(read:&OriginalWorksheetRead,generation:u64,revision:[u8;32],owner:&Arc<XlsxSnapshot>,preview:&ArrayCreationPreview,output:&mut Option<Self>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if output.is_some() || !read.matches_turn(cx) || !read.matches(generation,revision,owner) || !preview.matches_snapshot(owner) {
            return Err(ValueError::invariant("insertion revision requires its original preview and Store read").into());
        }
        let lease=read.lease().ok_or_else(||ValueError::invariant("insertion revision lease missing"))?;
        let demand=Self::demand();
        if cx.is_cancelled()||cx.should_yield()||cx.fuel_remaining()==0||!cx.retained_work_can_enter(demand){return Ok(false)}
        let grant=cx.retained_grant();let binding=OriginalSourceBinding::borrow(cx);
        let Some((result,work))=cx.with_original_source_effect(grant,|_,effect|->Result<RetainedCloneStep,ValueError>{
            if !effect.performed(1)? {return Ok(RetainedCloneStep::Progress(Default::default()))}
            let (part,path,insertion)=preview.revision_target(read.snapshot()).map_err(ValueError::invariant)?;
            *output=Some(Self{binding,lease,generation,revision,owner:Arc::as_ptr(owner) as usize,part,path,insertion,settled:false});
            Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
        })? else{return Ok(false)};
        receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;
        if let Some(target)=output.as_mut(){target.settled=true;}
        Ok(output.is_some())
    }
    /// 🧱 Reports the original insertion role selected by the completed worksheet preview.
    pub fn creates_row(&self) -> bool { matches!(self.insertion, WorksheetChildInsertion::Row { .. }) }

    pub(super) fn assembly_location(&self) -> (usize,WorksheetChildInsertion) { (self.part,self.insertion) }

    pub(super) fn assembly_site(&self) -> WorksheetChildInsertion { self.insertion }

    pub(super) fn assembly_issuer(&self, read: &OriginalWorksheetRead, cx: &StepContext<'_>) -> bool {
        self.settled && self.binding.matches(cx) && read.matches_turn(cx) &&
            read.lease() == Some(self.lease) && std::ptr::from_ref(read.snapshot()) as usize == self.owner
    }

    /// 🔐 Checks this target against its original physical job and captured Store read.
    pub fn matches(&self,read:&OriginalWorksheetRead,generation:u64,revision:[u8;32],owner:&Arc<XlsxSnapshot>,cx:&StepContext<'_>)->bool {
        self.settled&&self.binding.matches(cx)&&self.lease==read.lease().unwrap_or((0,0,0))&&self.generation==generation&&self.revision==revision&&self.owner==Arc::as_ptr(owner) as usize&&read.matches_turn(cx)&&read.matches(generation,revision,owner)
    }
}
struct InsertionOwners { target:InsertionRevisionTarget, read:OriginalWorksheetRead, node:Box<Option<XmlNode>> }
impl InsertionOwners {
    fn current(&self)->bool {
        self.target.settled&&self.read.current()&&self.read.matches_binding(self.target.binding)&&self.read.lease()==Some(self.target.lease)&&std::ptr::from_ref(self.read.snapshot()) as usize==self.target.owner
    }
    fn select(&self)->Option<(&XmlNode,&XmlNode)> {
        let root=self.read.snapshot().xml_parts.get(self.target.part)?.document.root.as_ref()?;
        let node=self.node.as_ref().as_ref()?;
        let XmlNode::Element{name,..}=node else{return None};
        let local=match self.target.insertion{WorksheetChildInsertion::Row{..}=>"row",WorksheetChildInsertion::Cell{..}=>"c"};
        let suffix=name.as_bytes().strip_suffix(local.as_bytes())?;
        if !suffix.is_empty()&&(suffix.len()<2||!suffix.ends_with(b":")){return None}
        Some((root,node))
    }
}
/// 📦 Returns the target, original Store read, same staged node and turn control.
pub type InsertionRevisionParts=(InsertionRevisionTarget,OriginalWorksheetRead,Box<Option<XmlNode>>,Arc<Mutex<RevisionPollTurn>>,Result<RevisionHashStream,&'static str>);

/// 🔒 Holds the computed stream with the exact source and immutable staged node until paid handback.
pub struct InsertionRevisionOutput { parts:InsertionRevisionParts, published:bool }
/// 🪪 Identifies the exact source, staged node and revision across an owned proof loan.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct InsertionRevisionIdentity {
    target: InsertionRevisionTarget,
    node: usize,
    hash: u64,
}

impl InsertionRevisionOutput {
    /// 🔐 Reports the identity of a successful published proof, including after staleness.
    pub fn identity(&self) -> Option<InsertionRevisionIdentity> {
        if !self.published || self.parts.2.as_ref().is_none() { return None; }
        Some(InsertionRevisionIdentity {
            target: self.parts.0,
            node: std::ptr::from_ref(self.parts.2.as_ref()) as usize,
            hash: self.parts.4.as_ref().ok()?.hash_value(),
        })
    }

    /// 🔎 Reports whether the original driver published a forward proof.
    pub fn is_published(&self)->bool{self.published}

    /// 🔐 Borrows a successful revision only while its original issued read and node remain current.
    pub fn authenticate(&self,generation:u64,revision:[u8;32],owner:&Arc<XlsxSnapshot>,cx:&StepContext<'_>)->Result<(&RevisionHashStream,&XmlNode,WorksheetChildInsertion),ValueError> {
        let (target,read,node,_,result)=&self.parts;
        if !self.published||!target.matches(read,generation,revision,owner,cx)||!read.current(){return Err(ValueError::invariant("insertion revision proof source changed"))}
        let node=node.as_ref().as_ref().ok_or_else(||ValueError::invariant("insertion revision proof node missing"))?;
        let stream=result.as_ref().map_err(|error|ValueError::invariant(*error))?;
        Ok((stream,node,target.insertion))
    }
    /// 🔐 Borrows the exact issued read only while the insertion proof remains authenticated.
    pub fn authenticated_read(&self,generation:u64,revision:[u8;32],owner:&Arc<XlsxSnapshot>,cx:&StepContext<'_>)->Result<&OriginalWorksheetRead,ValueError>{
        self.authenticate(generation,revision,owner,cx)?;
        Ok(&self.parts.1)
    }
    /// 🧷 Identifies the immutable authored formula retained in the staged anchor.
    pub fn staged_formula_identity(&self,generation:u64,revision:[u8;32],owner:&Arc<XlsxSnapshot>,cx:&StepContext<'_>)->Result<(usize,usize),ValueError>{
        let (_,node,site)=self.authenticate(generation,revision,owner,cx)?;
        let formula=staged_formula(node,site).ok_or_else(||ValueError::invariant("staged anchor formula absent"))?;
        Ok((formula.as_ptr() as usize,formula.len()))
    }
    /// 🔐 Rechecks the held original read without moving the staged node.
    pub fn cell_revision_current(&self)->bool{
        let (target,read,_,_,result)=&self.parts;
        self.published&&result.is_ok()&&target.settled&&read.current()&&read.matches_binding(target.binding)&&read.lease()==Some(target.lease)&&std::ptr::from_ref(read.snapshot()) as usize==target.owner
    }
    /// 🌳 Borrows the exact worksheet root and immutable staged node for a second address hash.
    pub fn cell_revision_tree(&self)->Option<(&XmlNode,&XmlNode)>{
        if !self.cell_revision_current(){return None}
        let (target,read,node,_,_)=&self.parts;
        Some((read.snapshot().xml_parts.get(target.part)?.document.root.as_ref()?,node.as_ref().as_ref()?))
    }
    /// ♻️ Borrows the same held read for original retirement, including after staleness.
    pub fn retirement_read(&self,cx:&StepContext<'_>)->Result<&OriginalWorksheetRead,ValueError>{
        let (target,read,_,_,_)=&self.parts;
        if !cx.original_retirement_active()||!target.binding.matches(cx)||!read.matches_turn(cx)||!read.has_read()||!read.matches_binding(target.binding)||read.lease()!=Some(target.lease)||std::ptr::from_ref(read.snapshot()) as usize!=target.owner{return Err(ValueError::invariant("insertion revision retirement source changed"))}
        Ok(read)
    }
    pub(super) fn original_target(&self)->InsertionRevisionTarget { self.parts.0 }

    pub(super) fn inverse_source(&self,generation:u64,revision:[u8;32],owner:&Arc<XlsxSnapshot>,cx:&StepContext<'_>) -> Result<(&OriginalWorksheetRead,&RevisionHashStream,&XmlNode,WorksheetChildInsertion,usize),ValueError> {
        let (stream,node,insertion)=self.authenticate(generation,revision,owner,cx)?;
        Ok((&self.parts.1,stream,node,insertion,self.parts.0.part))
    }

    /// 📏️ Quotes return of the original source, node, control, and revision.
    pub fn handback_demand()->RetirementDemand { RetirementDemand{copy_bytes:size_of::<Option<Self>>()+size_of::<Option<InsertionRevisionParts>>(),depth:1,..Default::default()} }
    /// ♻️ Returns the owned input only on its original retirement source, invalidating the proof.
    pub fn handback(input:&mut Option<Self>,output:&mut Option<InsertionRevisionParts>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        let Some(value)=input.as_ref() else{return Ok(false)};
        if output.is_some()||!cx.original_retirement_active()||!value.parts.0.binding.matches(cx)||value.parts.1.lease()!=Some(value.parts.0.lease){return Err(ValueError::invariant("insertion revision handback source changed").into())}
        let demand=Self::handback_demand();if cx.retirement_should_yield()||!cx.admit_work_step(demand)?{return Ok(false)}
        let grant=cx.retained_grant();
        let Some((result,work))=cx.with_original_source_effect(grant,|_,effect|->Result<RetainedCloneStep,ValueError>{
            if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}
            *output=Some(input.take().expect("validated insertion output").parts);
            Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
        })? else{return Ok(false)};
        receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;Ok(output.is_some())
    }
}

/// 📥 Carries the remaining control and revision after restoring worksheet and node ownership.
pub struct InsertionRevisionHandback<'a> {
    pub target: &'a mut Option<InsertionRevisionTarget>,
    pub control: &'a mut Option<Arc<Mutex<RevisionPollTurn>>>,
}

/// 📏 Quotes reassignment to the original composite owners after worker handback.
pub fn restore_insertion_handback_demand() -> RetirementDemand {
    RetirementDemand {
        copy_bytes:size_of::<Option<InsertionRevisionParts>>()+size_of::<Option<OriginalWorksheetRead>>()+
            size_of::<Option<Box<Option<XmlNode>>>>()+size_of::<Option<InsertionRevisionTarget>>()+
            size_of::<Option<Arc<Mutex<RevisionPollTurn>>>>(),
        depth:1,..Default::default()
    }
}

/// 🔁 Restores the same read and box under the original retirement issuer.
pub fn restore_insertion_handback(
    input:&mut Option<InsertionRevisionParts>,staging:&mut super::anchor_original::OriginalAnchorStaging,
    read:&mut Option<OriginalWorksheetRead>,output:InsertionRevisionHandback<'_>,
    cx:&mut StepContext<'_>,
)->Result<bool,OriginalTurnFailure>{
    cx.original_source_parent()?.validate_borrowed_context(cx)?;
    let Some((target,source,node,_,_))=input.as_ref() else { return Ok(false); };
    if read.is_some()||output.target.is_some()||output.control.is_some()||!cx.original_retirement_active()||
        !target.assembly_issuer(source,cx)||!staging.returns_original_box(target,node.as_ref()){
        return Err(ValueError::invariant("original insertion handback owners changed").into());
    }
    let demand=restore_insertion_handback_demand();
    if cx.retirement_should_yield()||!cx.admit_work_step(demand)?{return Ok(false);}
    let Some((result,work))=cx.with_original_source_effect(cx.retained_grant(),|_,effect|->Result<RetainedCloneStep,ValueError>{
        if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()));}
        let (target,source,node,control,_)=input.take().expect("checked insertion handback");
        *read=Some(source);
        *staging.boxed_slot()=Some(node);
        *output.target=Some(target);
        *output.control=Some(control);
        Ok(RetainedCloneStep::Complete(RetainedCloneProgress{
            copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()
        }))
    })? else{return Ok(false);};
    receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;
    Ok(output.target.is_some())
}

pub(super) fn staged_formula(node:&XmlNode,site:WorksheetChildInsertion)->Option<&String>{
    let cell=match site{
        WorksheetChildInsertion::Cell{..}=>node,
        WorksheetChildInsertion::Row{..}=>{
            let XmlNode::Element{children,..}=node else{return None;};
            let [cell]=children.as_slice() else{return None;};cell
        }
    };
    let XmlNode::Element{children,..}=cell else{return None;};
    let [XmlNode::Element{children,..}]=children.as_slice() else{return None;};
    let [XmlNode::Text{text}]=children.as_slice() else{return None;};
    Some(text)
}

/// 🧵 Runs only inside caller-funded stable future storage and returns every input on all outcomes.
pub(super) async fn run(target:InsertionRevisionTarget,read:OriginalWorksheetRead,node:Box<Option<XmlNode>>,control:Arc<Mutex<RevisionPollTurn>>)->InsertionRevisionOutput {
    let path=target.path;let insertion=target.insertion;
    let (owners,_,result)=poll_original_insertion_revision_seeded_guarded(
        InsertionOwners{target,read,node},InsertionOwners::select,path,RevisionHashStream::default(),control.as_ref(),InsertionOwners::current,insertion,
    ).await;
    let copy_bytes=size_of::<InsertionRevisionOutput>()+size_of::<InsertionOwners>();
    let mut announced=false;
    let result=poll_fn(|_|{
        let mut turn=control.lock().expect("single insertion revision driver");
        if !announced {announced=true;turn.return_copy_bytes=copy_bytes;return Poll::Pending}
        let (funded,copy,_,_)=turn.take_grants();
        if !funded{return Poll::Pending}
        turn.copy_required=copy_bytes;
        if copy<copy_bytes{return Poll::Pending}
        turn.work=1;turn.copied=copy_bytes;turn.return_copy_bytes=0;
        Poll::Ready(if turn.cancel {Err("revision cancelled")} else if !owners.current(){Err("revision source authority changed")}else{result})
    }).await;
    InsertionRevisionOutput{parts:(owners.target,owners.read,owners.node,control,result),published:false}
}

/// 📐 Reports the real worker layout before a caller reserves pinned future storage.
pub fn future_layout()->std::alloc::Layout {
    fn layout<F:Future<Output=InsertionRevisionOutput>+Send+'static>(_:impl FnOnce(InsertionRevisionTarget,OriginalWorksheetRead,Box<Option<XmlNode>>,Arc<Mutex<RevisionPollTurn>>)->F)->std::alloc::Layout { std::alloc::Layout::new::<F>() }
    layout(run)
}

#[path = "insertion-future-birth.rs"]
pub mod birth;

#[path = "insertion-driver.rs"]
pub mod driver;
