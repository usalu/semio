//! 🧳️ Funded retained decision and inverse of the Puzzle5d mutations: diff rows and inverse rows are built stepwise under the caller's grant.
use crate::standards::v1::subsets::any::schema::diff::{Puzzle5dDiff,Puzzle5dFastenerModification,Puzzle5dFastenerPatch,Puzzle5dFastenersDelta,Puzzle5dPartModification,Puzzle5dPartPatch,Puzzle5dPartsDelta,Puzzle5dTargetVolumeModification,Puzzle5dTargetVolumePatch,Puzzle5dTargetVolumesDelta};
use crate::standards::v1::subsets::any::schema::document_records::{Puzzle5dPart,Puzzle5dTargetVolume};
use crate::Puzzle5dSnapshot;
use protocol::{RetainedMutation,RetainedMutationPreparation,RetainedMutationDecision,RetainedMutationCloseContext,RetainedDiagnosticPreparation,RetainedDiagnosticSpec,RetainedFieldPreparation,MutationMessage,MutationMessageLedgerRetirement};
use semio_framework_value::{RetirementDemand,ValueError,ValueRefusalKind,retained_clone::{RetainedCloneRef,RetainedCloneGrant,RetainedCloneProgress,RetainedCloneStep,RetainedCloneClose,retained_clone_grant_admits}};
use semio_framework_value::factory::vector::FactoryVectorRetirement;
use semio_framework_value::{OriginalRetirementCloseLoan,OriginalRetirementPoll,RetainedAllocationEffect,RetainedWorkOutcome,RetirementPollExit};
use protocol::list_delta::RowPatch;
use protocol::{RetainedDone as Done,RetainedFlight as Flight,RetainedReply as Reply,retained_conclude as conclude,retained_native_child as native_child};
use std::mem::{ManuallyDrop,size_of};

#[path="../🪜️listed/🦀️.rs"]
mod listed;
#[path="../🧭️seam/🦀️.rs"]
mod seam;
pub use seam::{Puzzle5dRetained,Scope,Shape};
pub use listed::{Cmd,Inv,Kind,Leaf,Selecting};

pub type Text=String;
pub type OptText=Option<String>;
pub type Ref<'a,T>=RetainedCloneRef<'a,T>;
pub type S=Puzzle5dSnapshot;

/// 🗂️ The table a funded leaf edits: the document root or one id-keyed row table.
#[derive(Clone,Copy,PartialEq,Eq)]
pub enum Table{Doc,Parts,Volumes,Fasteners,Compat}

/// 🩹️ The scalar patch a leaf computes before its text and id are cloned in under grant.
pub enum Patch{Doc(Puzzle5dDiff),Part(Puzzle5dPartPatch),Volume(Puzzle5dTargetVolumePatch),Fastener(Puzzle5dFastenerPatch)}

/// 🔎️ A leaf verdict on its original row: nothing to change, or the scalar patch.
pub enum Probe{Same,Change(Patch)}

impl Patch{fn is_empty(&self)->bool{match self{Self::Doc(_)=>false,Self::Part(p)=>p.is_empty(),Self::Volume(p)=>p.is_empty(),Self::Fastener(p)=>p.is_empty()}}}
impl Probe{pub fn of(patch:Patch)->Self{if patch.is_empty(){Self::Same}else{Self::Change(patch)}}}

impl Table{
    fn id_at(self,b:&S,at:usize)->Option<&str>{match self{Self::Doc=>None,Self::Parts=>b.parts.get(at).map(|r|r.id.as_str()),Self::Volumes=>b.target_volumes.get(at).map(|r|r.id.as_str()),Self::Fasteners=>b.fasteners.get(at).map(|r|r.id.as_str()),Self::Compat=>None}}
    fn head(self)->usize{match self{Self::Doc=>size_of::<Puzzle5dDiff>(),Self::Parts=>size_of::<Puzzle5dPartModification>(),Self::Volumes=>size_of::<Puzzle5dTargetVolumeModification>(),Self::Fasteners=>size_of::<Puzzle5dFastenerModification>(),Self::Compat=>0}}
    fn capacity(self)->usize{if self==Self::Doc{0}else{self.head()}}
    fn put_id(self,d:&mut Puzzle5dDiff,v:Text)->bool{
        match self{
            Self::Doc=>false,
            Self::Parts=>d.parts.as_mut().and_then(|t|t.modified.first_mut()).map(|r|r.id=v).is_some(),
            Self::Volumes=>d.target_volumes.as_mut().and_then(|t|t.modified.first_mut()).map(|r|r.id=v).is_some(),
            Self::Fasteners=>d.fasteners.as_mut().and_then(|t|t.modified.first_mut()).map(|r|r.id=v).is_some(),
            Self::Compat=>false,
        }
    }
    fn start(patch:Patch)->Result<(Puzzle5dDiff,usize),()>{
        match patch{
            Patch::Doc(diff)=>Ok((diff,0)),
            Patch::Part(patch)=>{let mut rows=Vec::new();rows.try_reserve_exact(1).map_err(|_|())?;rows.push(Puzzle5dPartModification{id:Text::default(),patch});let bytes=rows.capacity()*size_of::<Puzzle5dPartModification>();Ok((Puzzle5dDiff{parts:Some(Puzzle5dPartsDelta{modified:rows,..Default::default()}),..Default::default()},bytes))},
            Patch::Volume(patch)=>{let mut rows=Vec::new();rows.try_reserve_exact(1).map_err(|_|())?;rows.push(Puzzle5dTargetVolumeModification{id:Text::default(),patch});let bytes=rows.capacity()*size_of::<Puzzle5dTargetVolumeModification>();Ok((Puzzle5dDiff{target_volumes:Some(Puzzle5dTargetVolumesDelta{modified:rows,..Default::default()}),..Default::default()},bytes))},
            Patch::Fastener(patch)=>{let mut rows=Vec::new();rows.try_reserve_exact(1).map_err(|_|())?;rows.push(Puzzle5dFastenerModification{id:Text::default(),patch});let bytes=rows.capacity()*size_of::<Puzzle5dFastenerModification>();Ok((Puzzle5dDiff{fasteners:Some(Puzzle5dFastenersDelta{modified:rows,..Default::default()}),..Default::default()},bytes))},
        }
    }
}

/// 🪆️ The id or document text slot of a leaf: where its text is read, written into the diff and into the inverse.
pub struct KeySpec<M>{
    pub source:for<'a> fn(Ref<'a,M>)->Ref<'a,Text>,
    pub base:Option<for<'a> fn(Ref<'a,S>,Option<usize>)->Ref<'a,Text>>,
    pub put:fn(&mut Puzzle5dDiff,Text)->bool,
    pub put_inverse:fn(&mut M,Text)->bool,
}

/// 🪆️ The optional text field of a leaf: where it is read from the command, from the base, and where its funded clone is written.
pub struct TextSpec<M>{
    pub source:for<'a> fn(Ref<'a,M>)->Ref<'a,OptText>,
    pub base:for<'a> fn(Ref<'a,S>,Option<usize>)->Ref<'a,OptText>,
    pub put_patch:fn(&mut Puzzle5dDiff,OptText)->bool,
    pub put_inverse:fn(&mut M,OptText)->bool,
}

/// 🪢️ A text slot of an insertion leaf: where its text is read from the command and where its funded clone lands in the new row.
pub struct StrSpec<M>{
    pub source:for<'a> fn(Ref<'a,M>)->Ref<'a,Text>,
    pub put:fn(&mut Puzzle5dDiff,Text)->bool,
}

/// 🧱️ A whole-row slot of an insertion leaf: the authored row is cloned once into the new insertion.
pub struct RowSpec<M,R>{
    pub source:for<'a> fn(Ref<'a,M>)->Ref<'a,R>,
    pub put:fn(&mut Puzzle5dDiff,R)->bool,
}

/// 🔁️ An extra inverse text of a leaf: read from the command or from the original row, written into the inverse command.
pub struct InvB<M>{
    pub source:for<'a> fn(Ref<'a,M>,Ref<'a,S>,Option<usize>)->Ref<'a,Text>,
    pub put:fn(&mut M,Text)->bool,
}

/// 🧱️ A whole original row cloned into the inverse command.
pub struct InvRow<M,R>{
    pub source:for<'a> fn(Ref<'a,S>,Option<usize>)->Ref<'a,R>,
    pub put:fn(&mut M,R)->bool,
}

/// 🚫️ What an insertion does when its key already exists: a fatal duplicate or an unchanged no-op.
#[derive(Clone,Copy,PartialEq,Eq)]
pub enum Dup{Fatal,Noop}

/// 🌱️ The extra field access of an insertion leaf: its key scan, skeleton, slot chain and slots.
pub struct InsSpec<M>{
    pub head:usize,
    pub capacity:usize,
    pub found:fn(&M,&S,usize)->Option<bool>,
    pub dup:Dup,
    pub start:fn(&M,&S,Option<usize>)->Result<(Puzzle5dDiff,usize),()>,
    pub remove:bool,
    pub inv_chain:&'static [u8],
    pub chain:&'static [u8],
    pub a:Option<StrSpec<M>>,
    pub b:Option<StrSpec<M>>,
    pub part:Option<RowSpec<M,Puzzle5dPart>>,
    pub volume:Option<RowSpec<M,Puzzle5dTargetVolume>>,
    pub inv_a:Option<InvB<M>>,
    pub inv_b:Option<InvB<M>>,
    pub inv_part:Option<InvRow<M,Puzzle5dPart>>,
    pub inv_volume:Option<InvRow<M,Puzzle5dTargetVolume>>,
}

/// 🧭️ The field access of one leaf: its table, row key, verdict on the base, inverse skeleton and its two text slots.
pub struct Spec<M>{
    pub table:Table,
    pub key:fn(&M)->&str,
    pub probe:fn(&M,&S,Option<usize>)->Probe,
    pub inverse:fn(&M,&S,Option<usize>)->M,
    pub id:Option<KeySpec<M>>,
    pub text:Option<TextSpec<M>>,
    pub ins:Option<InsSpec<M>>,
}

fn invalid()->ValueError{ValueError::literal(ValueRefusalKind::InvariantViolated,"Puzzle5d retained mutation custody changed")}
fn unsupported()->ValueError{ValueError::literal(ValueRefusalKind::UnsupportedOwner,"Puzzle5d retained mutation leaf is not funded")}
fn progress(d:RetirementDemand)->RetainedCloneProgress{RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()}}
fn fixed(copy_bytes:usize)->RetirementDemand{RetirementDemand{copy_bytes,depth:1,..Default::default()}}
fn mutation_head<M>()->usize{size_of::<M>()}
/// 📏️ Smallest child body: one index, one number and the byte a list keeps for its own head, so fixed-array prefixes always advance even inside a list.
const CHILD_BODY_FLOOR:usize=std::mem::size_of::<usize>()+std::mem::size_of::<f64>()+1;
fn nested(mut d:RetirementDemand,head:usize)->Result<RetirementDemand,ValueError>{d.copy_bytes=d.copy_bytes.checked_add(head).ok_or_else(invalid)?;d.depth=d.depth.checked_add(1).ok_or_else(invalid)?;Ok(d)}
fn child(g:RetainedCloneGrant,head:usize)->RetainedCloneGrant{RetainedCloneGrant{maximum_copy_bytes:g.maximum_copy_bytes-head,maximum_depth:g.maximum_depth-1,..g}}
fn paid(mut p:RetainedCloneProgress,head:usize)->RetainedCloneProgress{p.copied_items=p.copied_items.max(1);p.copied_bytes+=head;p}
fn stalled(p:RetainedCloneProgress,ready:bool)->Result<(),ValueError>{if p==RetainedCloneProgress::default()&&!ready{Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"Puzzle5d retained child made no progress"))}else{Ok(())}}

/// 📏️ Records the retained extent of the turn on its effect, as the child receipt requires whenever a step retains capacity.
fn record_extent(effect:&mut RetainedAllocationEffect<'_>,result:&Result<RetainedCloneStep,RetirementPollExit>){
    if let Ok(step)=result{let allocated=step.progress().retained_capacity_bytes;if allocated!=0&&effect.actual().is_none(){*effect.actual()=Some(allocated)}}
}

/// 🪢️ Settles one field slot of the close ladder: begins its closure, then retires it under the issuer's grant.
fn field_close<T:semio_framework_value::retained_clone::RetainedClone>(field:&mut RetainedFieldPreparation<T>,flight:&mut Flight,route:u8,mut original:Option<&mut OriginalRetirementCloseLoan<'_>>,body:usize,effect:&mut RetainedAllocationEffect<'_>,recover:bool,work:&mut u128)->Result<RetainedCloneStep,RetirementPollExit>{
    if !field.close_started(){
        let turn=field.begin_close_paid(effect);
        *work+=turn.work;
        return Ok(RetainedCloneStep::Progress(turn.result?));
    }
    if recover{if flight.resume(effect,body,0,original.as_deref_mut())?!=route{return Err(invalid().into())}}else{flight.start(effect,route,body,0,original.as_deref_mut())?;}
    let before=effect.performed_work();
    let mut stored=None;
    let slot=semio_framework_value::retained_clone::OriginalEffectReply::borrow(&mut stored)?;
    drop(match (recover,original){
        (false,None)=>field.close_into(body,effect,slot),
        (true,None)=>field.recover_close_into(body,effect,slot),
        (false,Some(loan))=>field.close_original_into(loan,body,effect,slot),
        (true,Some(loan))=>field.recover_close_original_into(loan,body,effect,slot),
    }?);
    *work+=effect.performed_work().saturating_sub(before);
    flight.settle(&mut stored).ok_or(RetirementPollExit::Pending(0))?.map_err(Into::into)
}

/// 🪢️ Runs one poll-shaped retirement under a retained route so a pending poll resumes on the recovery turn.
fn poll_close(flight:&mut Flight,route:u8,mut original:Option<&mut OriginalRetirementCloseLoan<'_>>,body:usize,effect:&mut RetainedAllocationEffect<'_>,recover:bool,work:&mut u128,action:impl FnOnce(Option<&mut OriginalRetirementCloseLoan<'_>>,&mut RetainedAllocationEffect<'_>)->OriginalRetirementPoll)->Result<RetainedCloneStep,RetirementPollExit>{
    if recover{if flight.resume(effect,body,0,original.as_deref_mut())?!=route{return Err(invalid().into())}}else{flight.start(effect,route,body,0,original.as_deref_mut())?;}
    match action(original,effect){
        semio_framework_value::RetainedWorkPoll::Complete(turn)=>{*work+=turn.work;flight.settle(&mut Some(()));turn.result.map_err(Into::into)},
        semio_framework_value::RetainedWorkPoll::Pending{work:performed}=>{*work+=performed;Err(RetirementPollExit::Pending(0))},
    }
}

/// 🪢️ Retires an owned output through the generic owner retirement.
fn owner_close<T:semio_framework_value::RetireOwned>(retirement:&mut RetainedCloneClose,output:&mut Option<T>,flight:&mut Flight,route:u8,original:Option<&mut OriginalRetirementCloseLoan<'_>>,body:usize,effect:&mut RetainedAllocationEffect<'_>,recover:bool,work:&mut u128)->Result<RetainedCloneStep,RetirementPollExit>{
    if !retirement.is_empty(){
        return poll_close(flight,route,original,body,effect,recover,work,|original,effect|if let Some(original)=original{retirement.step_original(original,body,effect)}else{retirement.step_granted(body,effect)});
    }
    let turn=retirement.begin_granted(output,effect);
    *work+=turn.work;
    Ok(turn.result?.unwrap_or(RetainedCloneStep::Complete(Default::default())))
}

const DID:u8=1;const DVAL:u8=2;const DDIAG:u8=3;const IID:u8=4;const IVAL:u8=5;
const DA:u8=14;const DB:u8=15;const DRP:u8=16;const DRV:u8=17;const IB:u8=18;const CDA:u8=19;const CDB:u8=20;const CIB:u8=21;const CRP:u8=22;const CRV:u8=23;
const CDIAG:u8=6;const CDID:u8=7;const CDVAL:u8=8;const CIID:u8=9;const CIVAL:u8=10;const COUT:u8=11;const CROWS:u8=12;const CADMIT:u8=13;

/// 🧳️ One preparation serves the decision and the inverse of a Puzzle5d command and closes every owned partial exactly.
pub struct Puzzle5dMutationPreparation<M:Puzzle5dRetained>{
    flight:Flight,
    diagnostic:RetainedDiagnosticPreparation<0>,
    dclosing:bool,
    messages:ManuallyDrop<Option<Vec<MutationMessage>>>,
    ledger:ManuallyDrop<Option<MutationMessageLedgerRetirement>>,
    output:ManuallyDrop<Option<Puzzle5dDiff>>,
    rows:ManuallyDrop<Option<Vec<M>>>,
    retirement:RetainedCloneClose,
    row_close:Option<FactoryVectorRetirement<M>>,
    did:RetainedFieldPreparation<Text>,
    dval:RetainedFieldPreparation<OptText>,
    iid:RetainedFieldPreparation<Text>,
    ival:RetainedFieldPreparation<OptText>,
    da:RetainedFieldPreparation<Text>,
    db:RetainedFieldPreparation<Text>,
    ib:RetainedFieldPreparation<Text>,
    rpart:RetainedFieldPreparation<Puzzle5dPart>,
    rvol:RetainedFieldPreparation<Puzzle5dTargetVolume>,
    x:listed::Slots<M>,
    reason:Option<&'static str>,
    cursor:usize,
    at:Option<usize>,
    decision_phase:u8,
    inverse_phase:u8,
    decision_done:bool,
    inverse_done:bool,
    closing:bool,
}

impl<M:Puzzle5dRetained> Puzzle5dMutationPreparation<M>{
    /// 🔬️ The decision phase, inverse phase, scan cursor and part row of the next turn, for failure texts of the testkit.
    #[cfg(any(test,feature="testkit"))]
    pub fn turn_state(&self)->String{format!("decision_phase={} inverse_phase={} cursor={} at={:?} closing={} diagnostic_empty={} dclosing={} messages={} ledger={} output={} rows={}",self.decision_phase,self.inverse_phase,self.cursor,self.at,self.closing,self.diagnostic.terminal_is_empty(),self.dclosing,self.messages.is_some(),self.ledger.is_some(),self.output.is_some(),self.rows.is_some())}
    fn spec(m:&M)->Result<&'static Spec<M>,ValueError>{M::spec(m).ok_or_else(unsupported)}
    fn diff(&mut self)->Result<&mut Puzzle5dDiff,ValueError>{self.output.as_mut().ok_or_else(invalid)}
    fn inverts(&self,sp:&Spec<M>)->bool{sp.table==Table::Doc||sp.ins.as_ref().is_some_and(|i|!i.remove)||self.at.is_some()}
    fn head(sp:&Spec<M>)->usize{sp.ins.as_ref().map_or_else(||sp.table.head(),|i|i.head)}
    fn first(sp:&Spec<M>)->Option<u8>{match sp.ins.as_ref(){Some(i)=>i.chain.first().copied(),None=>if sp.id.is_some(){Some(4)}else if sp.text.is_some(){Some(6)}else{None}}}
    fn after(sp:&Spec<M>,done:u8)->Option<u8>{match sp.ins.as_ref(){Some(i)=>i.chain.iter().position(|&x|x==done).and_then(|k|i.chain.get(k+1).copied()),None=>if done==4&&sp.text.is_some(){Some(6)}else{None}}}
    fn inv_first(sp:&Spec<M>)->Option<u8>{match sp.ins.as_ref(){Some(i)=>i.inv_chain.first().copied(),None=>if sp.id.is_some(){Some(1)}else{Some(3)}}}
    fn inv_next(sp:&Spec<M>,done:u8)->Option<u8>{match sp.ins.as_ref(){Some(i)=>i.inv_chain.iter().position(|&x|x==done).and_then(|k|i.inv_chain.get(k+1).copied()),None=>if done==1&&sp.text.is_some(){Some(3)}else{None}}}
    fn ins(sp:&Spec<M>)->Result<&InsSpec<M>,ValueError>{sp.ins.as_ref().ok_or_else(invalid)}
    fn inverse_key<'a>(sp:&Spec<M>,m:Ref<'a,M>,b:Ref<'a,S>,at:Option<usize>)->Result<Ref<'a,Text>,ValueError>{
        let ks=sp.id.as_ref().ok_or_else(invalid)?;
        Ok(match ks.base{Some(base)=>base(b,at),None=>(ks.source)(m)})
    }
}

impl<M:Puzzle5dRetained> RetainedMutationPreparation<S,M> for Puzzle5dMutationPreparation<M>{
    fn new()->Self{Self{flight:Default::default(),diagnostic:Default::default(),dclosing:false,messages:ManuallyDrop::new(None),ledger:ManuallyDrop::new(None),output:ManuallyDrop::new(None),rows:ManuallyDrop::new(None),retirement:Default::default(),row_close:None,did:Default::default(),dval:Default::default(),iid:Default::default(),ival:Default::default(),da:Default::default(),db:Default::default(),ib:Default::default(),rpart:Default::default(),rvol:Default::default(),x:Default::default(),reason:None,cursor:0,at:None,decision_phase:0,inverse_phase:0,decision_done:false,inverse_done:false,closing:false}}
    fn birth_work()->Result<u64,ValueError>{
        let owners=[
            RetainedFieldPreparation::<Text>::embedded_birth_work()?.checked_mul(5).ok_or_else(invalid)?,
            RetainedFieldPreparation::<OptText>::embedded_birth_work()?.checked_mul(2).ok_or_else(invalid)?,
            RetainedFieldPreparation::<Puzzle5dPart>::embedded_birth_work()?,
            RetainedFieldPreparation::<Puzzle5dTargetVolume>::embedded_birth_work()?,
            Self::x_birth_work()?,
        ];
        owners.into_iter().try_fold(1u64,|work,owner|work.checked_add(owner).ok_or_else(invalid))
    }
    fn decision_demand(&self,m:Ref<'_,M>,_b:Ref<'_,S>,body:usize,max:u64)->Result<RetirementDemand,ValueError>{
        if M::listed_leaf(m.get()).is_some(){if self.closing||self.decision_done{return Err(invalid())}return self.x_decision_demand(m,_b,body,max)}
        if self.closing||self.decision_done{return Err(invalid())}
        let sp=Self::spec(m.get())?;
        let inner=body.saturating_sub(1).max(CHILD_BODY_FLOOR);
        let head=Self::head(sp);
        Ok(match self.decision_phase{
            0|2=>fixed(2*size_of::<bool>()),
            1=>fixed(2*size_of::<usize>()),
            3=>RetirementDemand{capacity_bytes:sp.ins.as_ref().map_or_else(||sp.table.capacity(),|i|i.capacity),..fixed(size_of::<Puzzle5dDiff>()+head)},
            4=>nested(self.did.demand((sp.id.as_ref().ok_or_else(invalid)?.source)(m),inner,max.saturating_sub(1))?,1)?,
            5=>nested(self.did.exchange_demand()?,head)?,
            6=>nested(self.dval.demand((sp.text.as_ref().ok_or_else(invalid)?.source)(m),inner,max.saturating_sub(1))?,1)?,
            7=>nested(self.dval.exchange_demand()?,head)?,
            20=>nested(self.da.demand((Self::ins(sp)?.a.as_ref().ok_or_else(invalid)?.source)(m),inner,max.saturating_sub(1))?,1)?,
            21=>nested(self.da.exchange_demand()?,head)?,
            22=>nested(self.db.demand((Self::ins(sp)?.b.as_ref().ok_or_else(invalid)?.source)(m),inner,max.saturating_sub(1))?,1)?,
            23=>nested(self.db.exchange_demand()?,head)?,
            24=>nested(self.rpart.demand((Self::ins(sp)?.part.as_ref().ok_or_else(invalid)?.source)(m),inner,max.saturating_sub(1))?,1)?,
            25=>nested(self.rpart.exchange_demand()?,head)?,
            26=>nested(self.rvol.demand((Self::ins(sp)?.volume.as_ref().ok_or_else(invalid)?.source)(m),inner,max.saturating_sub(1))?,1)?,
            27=>nested(self.rvol.exchange_demand()?,head)?,
            10=>RetainedDiagnosticPreparation::<0>::start_demand(),
            11=>self.diagnostic.demand([],body,max)?,
            12=>RetainedDiagnosticPreparation::<0>::take_into_demand(),
            14=>RetirementDemand{capacity_bytes:size_of::<MutationMessage>(),..fixed(size_of::<Vec<MutationMessage>>())},
            13=>if self.dclosing{self.diagnostic.close_demand(body)?}else{fixed(15*size_of::<bool>())},
            _=>return Err(invalid()),
        })
    }
    fn decision_work_demand(&self,m:Ref<'_,M>,b:Ref<'_,S>,body:usize,max:u64)->Result<u64,ValueError>{
        if M::listed_leaf(m.get()).is_some(){return self.x_decision_work_demand(m,b,body,max)}
        self.decision_demand(m,b,body,max)?;
        let sp=Self::spec(m.get())?;
        let inner=body.saturating_sub(1).max(CHILD_BODY_FLOOR);
        let child_max=max.saturating_sub(1);
        let work=match self.decision_phase{
            4=>self.did.advance_work_demand((sp.id.as_ref().ok_or_else(invalid)?.source)(m),inner,child_max)?.checked_add(1),
            20=>self.da.advance_work_demand((Self::ins(sp)?.a.as_ref().ok_or_else(invalid)?.source)(m),inner,child_max)?.checked_add(1),
            22=>self.db.advance_work_demand((Self::ins(sp)?.b.as_ref().ok_or_else(invalid)?.source)(m),inner,child_max)?.checked_add(1),
            24=>self.rpart.advance_work_demand((Self::ins(sp)?.part.as_ref().ok_or_else(invalid)?.source)(m),inner,child_max)?.checked_add(1),
            26=>self.rvol.advance_work_demand((Self::ins(sp)?.volume.as_ref().ok_or_else(invalid)?.source)(m),inner,child_max)?.checked_add(1),
            5|7|21|23|25|27=>Some(2),
            6=>self.dval.advance_work_demand((sp.text.as_ref().ok_or_else(invalid)?.source)(m),inner,child_max)?.checked_add(1),
            11=>Some(self.diagnostic.advance_work_demand([],body,max)?),
            12=>Some(self.diagnostic.take_work_demand()?),
            13=>if self.dclosing{Some(self.diagnostic.close_work_demand(body)?)}else{Some(1)},
            _=>Some(1),
        };
        let work=work.ok_or_else(invalid)?;
        Ok(if work>0&&work<=max{work}else{0})
    }
    fn decide_reply<'r>(&mut self,m:Ref<'_,M>,b:Ref<'_,S>,body:usize,max:u64,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>,recover:bool)->Result<Done<'r>,ValueError>{
        if M::listed_leaf(m.get()).is_some(){return self.x_decide_reply(m,b,body,max,effect,reply,recover)}
        let start=effect.performed_work();
        let g=effect.grant();
        let mut work=0;
        let result=(||->Result<RetainedCloneStep,RetirementPollExit>{
            let d=if recover{Default::default()}else{
                let d=self.decision_demand(m,b,body,max)?;
                if !retained_clone_grant_admits(g,d)||self.decision_work_demand(m,b,body,max)?==0{return Ok(RetainedCloneStep::Progress(Default::default()))}
                d
            };
            let sp=Self::spec(m.get())?;
            let inner=body.saturating_sub(1).max(CHILD_BODY_FLOOR);
            let child_max=max.saturating_sub(1);
            let head=Self::head(sp);
            let mut p=progress(d);
            macro_rules! advance{($slot:ident,$route:ident,$src:expr,$next:expr)=>{{
                let q=protocol::retained_routed!(self.flight,effect,recover,$route,inner,child_max,None,work,|reply|
                    self.$slot.advance_into($src,inner,child_max,&mut effect.nested(child(g,1)),reply),
                    self.$slot.recover_advance_into($src,inner,child_max,&mut effect.nested(child(g,1)),reply)
                ).map_err(RetirementPollExit::from)?.progress();
                stalled(q,self.$slot.value().is_some())?;p=paid(q,1);work+=1;
                if self.$slot.value().is_some(){self.decision_phase=$next}
            }}}
            macro_rules! take{($slot:ident,$put:expr,$after:expr)=>{{
                let mut v=None;
                let q=native_child(effect,&mut work,|e,r|self.$slot.take_into(&mut v,&mut e.nested(child(g,head)),r))??.progress();
                if !($put)(self.diff()?,v.ok_or_else(invalid)?){return Err(invalid().into())}
                p=paid(q,head);work+=1;
                match $after{Some(next)=>self.decision_phase=next,None=>{self.decision_done=true;return Ok(RetainedCloneStep::Complete(p))}}
            }}}
            match self.decision_phase{
                0=>{work+=1;self.decision_phase=if sp.table==Table::Doc{2}else{1}},
                1=>{
                    work+=1;
                    if let Some(ins)=sp.ins.as_ref(){
                        match (ins.found)(m.get(),b.get(),self.cursor){
                            None=>if ins.remove{self.reason=Some("mutation.target-missing");self.decision_phase=10}else{self.decision_phase=3},
                            Some(true) if ins.remove=>{self.at=Some(self.cursor);self.decision_phase=3},
                            Some(false)=>self.cursor+=1,
                            Some(true)=>{if ins.dup==Dup::Fatal{self.reason=Some("mutation.duplicate-id")}else{*self.output=Some(Puzzle5dDiff::default())}self.decision_phase=10}
                        }
                        return Ok(RetainedCloneStep::Progress(p))
                    }
                    match sp.table.id_at(b.get(),self.cursor){
                        None=>{self.reason=Some("mutation.target-missing");self.decision_phase=10},
                        Some(id)=>if id==(sp.key)(m.get()){self.at=Some(self.cursor);self.decision_phase=2}else{self.cursor+=1},
                    }
                },
                2=>{
                    work+=1;
                    if matches!((sp.probe)(m.get(),b.get(),self.at),Probe::Same){*self.output=Some(Puzzle5dDiff::default());self.decision_phase=10}else{self.decision_phase=3}
                },
                3=>{
                    work+=1;
                    let allocated=match sp.ins.as_ref(){
                        Some(ins)=>(ins.start)(m.get(),b.get(),self.at),
                        None=>{let Probe::Change(patch)=(sp.probe)(m.get(),b.get(),self.at)else{return Err(invalid().into())};Table::start(patch)}
                    };
                    let Ok((diff,bytes))=allocated else{return Err(ValueError::literal(ValueRefusalKind::AllocationFailed,"Puzzle5d diff row allocation refused").with_retained_progress(p).into())};
                    p.retained_capacity_bytes=bytes;
                    *self.output=Some(diff);
                    if !p.fits(g){return Err(ValueError::literal(ValueRefusalKind::AllocationFailed,"Puzzle5d diff row allocation refused").with_retained_progress(p).into())}
                    match Self::first(sp){Some(next)=>self.decision_phase=next,None=>{self.decision_done=true;return Ok(RetainedCloneStep::Complete(p))}}
                },
                4=>{
                    let ks=sp.id.as_ref().ok_or_else(invalid)?;
                    let q=protocol::retained_routed!(self.flight,effect,recover,DID,inner,child_max,None,work,|reply|
                        self.did.advance_into((ks.source)(m),inner,child_max,&mut effect.nested(child(g,1)),reply),
                        self.did.recover_advance_into((ks.source)(m),inner,child_max,&mut effect.nested(child(g,1)),reply)
                    ).map_err(RetirementPollExit::from)?.progress();
                    stalled(q,self.did.value().is_some())?;p=paid(q,1);work+=1;
                    if self.did.value().is_some(){self.decision_phase=5}
                },
                5=>{
                    let ks=sp.id.as_ref().ok_or_else(invalid)?;
                    let mut v=None;
                    let q=native_child(effect,&mut work,|e,r|self.did.take_into(&mut v,&mut e.nested(child(g,head)),r))??.progress();
                    let put=if sp.table==Table::Doc||sp.ins.is_some(){(ks.put)(self.diff()?,v.ok_or_else(invalid)?)}else{sp.table.put_id(self.diff()?,v.ok_or_else(invalid)?)};
                    if !put{return Err(invalid().into())}
                    p=paid(q,head);work+=1;
                    match Self::after(sp,4){Some(next)=>self.decision_phase=next,None=>{self.decision_done=true;return Ok(RetainedCloneStep::Complete(p))}}
                },
                6=>{
                    let ts=sp.text.as_ref().ok_or_else(invalid)?;
                    let q=protocol::retained_routed!(self.flight,effect,recover,DVAL,inner,child_max,None,work,|reply|
                        self.dval.advance_into((ts.source)(m),inner,child_max,&mut effect.nested(child(g,1)),reply),
                        self.dval.recover_advance_into((ts.source)(m),inner,child_max,&mut effect.nested(child(g,1)),reply)
                    ).map_err(RetirementPollExit::from)?.progress();
                    stalled(q,self.dval.value().is_some())?;p=paid(q,1);work+=1;
                    if self.dval.value().is_some(){self.decision_phase=7}
                },
                7=>{
                    let ts=sp.text.as_ref().ok_or_else(invalid)?;
                    let mut v=None;
                    let q=native_child(effect,&mut work,|e,r|self.dval.take_into(&mut v,&mut e.nested(child(g,head)),r))??.progress();
                    if !(ts.put_patch)(self.diff()?,v.ok_or_else(invalid)?){return Err(invalid().into())}
                    p=paid(q,head);work+=1;
                    match Self::after(sp,6){Some(next)=>self.decision_phase=next,None=>{self.decision_done=true;return Ok(RetainedCloneStep::Complete(p))}}
                },
                20=>advance!(da,DA,(Self::ins(sp)?.a.as_ref().ok_or_else(invalid)?.source)(m),21),
                21=>take!(da,Self::ins(sp)?.a.as_ref().ok_or_else(invalid)?.put,Self::after(sp,20)),
                22=>advance!(db,DB,(Self::ins(sp)?.b.as_ref().ok_or_else(invalid)?.source)(m),23),
                23=>take!(db,Self::ins(sp)?.b.as_ref().ok_or_else(invalid)?.put,Self::after(sp,22)),
                24=>advance!(rpart,DRP,(Self::ins(sp)?.part.as_ref().ok_or_else(invalid)?.source)(m),25),
                25=>take!(rpart,Self::ins(sp)?.part.as_ref().ok_or_else(invalid)?.put,Self::after(sp,24)),
                26=>advance!(rvol,DRV,(Self::ins(sp)?.volume.as_ref().ok_or_else(invalid)?.source)(m),27),
                27=>take!(rvol,Self::ins(sp)?.volume.as_ref().ok_or_else(invalid)?.put,Self::after(sp,26)),
                10=>{
                    work+=1;
                    let (level,code,message)=match self.reason{
                        Some(code)=>(if code=="mutation.duplicate-id"{semio_framework_diagnostic::Severity::Fatal}else{semio_framework_diagnostic::Severity::Error},code,"The Puzzle5d command requires an admissible original target and value."),
                        None=>(semio_framework_diagnostic::Severity::Warning,"mutation.no-op","The original Puzzle5d value already equals the authored value."),
                    };
                    p=self.diagnostic.start(RetainedDiagnosticSpec::fixed(level,code,message),g)?;
                    self.decision_phase=11;
                },
                11=>{
                    let s=protocol::retained_routed!(self.flight,effect,recover,DDIAG,body,max,None,work,|reply|
                        self.diagnostic.advance_into([],body,max,effect,reply),
                        self.diagnostic.recover_advance_into([],body,max,effect,reply)
                    ).map_err(RetirementPollExit::from)?;
                    p=s.progress();
                    if matches!(s,RetainedCloneStep::Complete(_)){self.decision_phase=14}
                },
                14=>{
                    work+=1;
                    let mut rows=Vec::new();
                    let reserved=rows.try_reserve_exact(1);
                    p.retained_capacity_bytes=rows.capacity()*size_of::<MutationMessage>();
                    *self.messages=Some(rows);
                    if reserved.is_err()||!p.fits(g){return Err(ValueError::literal(ValueRefusalKind::AllocationFailed,"Puzzle5d message list allocation refused").with_retained_progress(p).into())}
                    self.decision_phase=12;
                },
                12=>{
                    let turn=self.diagnostic.take_into(self.messages.as_mut().ok_or_else(invalid)?,g);
                    work+=turn.work;
                    p=turn.result.map_err(RetirementPollExit::from)?.ok_or_else(invalid)?;
                    self.dclosing=false;
                    self.decision_phase=13;
                },
                13=>{
                    if !self.dclosing{work+=1;self.diagnostic.begin_close();self.dclosing=true}
                    else{
                        let s=protocol::retained_routed!(self.flight,effect,recover,DDIAG,body,max,None,work,|reply|
                            self.diagnostic.close_into(body,effect,reply),
                            self.diagnostic.recover_close_into(body,effect,reply)
                        ).map_err(RetirementPollExit::from)?;
                        p=s.progress();
                        if self.diagnostic.terminal_is_empty(){
                            self.diagnostic=Default::default();self.dclosing=false;self.decision_done=true;
                            return Ok(RetainedCloneStep::Complete(p))
                        }
                    }
                },
                _=>return Err(invalid().into()),
            }
            Ok(RetainedCloneStep::Progress(p))
        })();
        record_extent(effect,&result);
        conclude(effect,start,result,work,|step|step.progress(),reply)
    }
    fn take_decision(&mut self)->RetainedMutationDecision<Puzzle5dDiff>{
        let messages=self.messages.take().unwrap_or_default();
        match self.reason{
            Some(_)=>RetainedMutationDecision::Refused(messages),
            None=>RetainedMutationDecision::Admitted(self.output.take().expect("funded Puzzle5d decision"),messages),
        }
    }
    fn inverse_demand(&self,m:Ref<'_,M>,b:Ref<'_,S>,_d:Ref<'_,Puzzle5dDiff>,body:usize,max:u64)->Result<RetirementDemand,ValueError>{
        if M::listed_leaf(m.get()).is_some(){if self.closing||self.inverse_done{return Err(invalid())}return self.x_inverse_demand(m,b,_d,body,max)}
        if self.closing||self.inverse_done{return Err(invalid())}
        let sp=Self::spec(m.get())?;
        let inner=body.saturating_sub(1).max(CHILD_BODY_FLOOR);
        Ok(match self.inverse_phase{
            0=>RetirementDemand{capacity_bytes:if self.inverts(sp)&&_d.get()!=&Puzzle5dDiff::default(){size_of::<M>()}else{0},..fixed(2*mutation_head::<M>())},
            1=>nested(self.iid.demand(Self::inverse_key(sp,m,b,self.at)?,inner,max.saturating_sub(1))?,1)?,
            2=>nested(self.iid.exchange_demand()?,mutation_head::<M>())?,
            3=>nested(self.ival.demand((sp.text.as_ref().ok_or_else(invalid)?.base)(b,self.at),inner,max.saturating_sub(1))?,1)?,
            4=>nested(self.ival.exchange_demand()?,mutation_head::<M>())?,
            5=>nested(self.ib.demand((Self::ins(sp)?.inv_b.as_ref().ok_or_else(invalid)?.source)(m,b,self.at),inner,max.saturating_sub(1))?,1)?,
            6=>nested(self.ib.exchange_demand()?,mutation_head::<M>())?,
            7=>nested(self.da.demand((Self::ins(sp)?.inv_a.as_ref().ok_or_else(invalid)?.source)(m,b,self.at),inner,max.saturating_sub(1))?,1)?,
            8=>nested(self.da.exchange_demand()?,mutation_head::<M>())?,
            9=>nested(self.rvol.demand((Self::ins(sp)?.inv_volume.as_ref().ok_or_else(invalid)?.source)(b,self.at),inner,max.saturating_sub(1))?,1)?,
            10=>nested(self.rvol.exchange_demand()?,mutation_head::<M>())?,
            11=>nested(self.rpart.demand((Self::ins(sp)?.inv_part.as_ref().ok_or_else(invalid)?.source)(b,self.at),inner,max.saturating_sub(1))?,1)?,
            12=>nested(self.rpart.exchange_demand()?,mutation_head::<M>())?,
            _=>return Err(invalid()),
        })
    }
    fn inverse_work_demand(&self,m:Ref<'_,M>,b:Ref<'_,S>,diff:Ref<'_,Puzzle5dDiff>,body:usize,max:u64)->Result<u64,ValueError>{
        if M::listed_leaf(m.get()).is_some(){return self.x_inverse_work_demand(m,b,diff,body,max)}
        self.inverse_demand(m,b,diff,body,max)?;
        let sp=Self::spec(m.get())?;
        let inner=body.saturating_sub(1).max(CHILD_BODY_FLOOR);
        let work=match self.inverse_phase{
            1=>self.iid.advance_work_demand(Self::inverse_key(sp,m,b,self.at)?,inner,max.saturating_sub(1))?.checked_add(1),
            2|4|6|8|10|12=>Some(2),
            7=>self.da.advance_work_demand((Self::ins(sp)?.inv_a.as_ref().ok_or_else(invalid)?.source)(m,b,self.at),inner,max.saturating_sub(1))?.checked_add(1),
            9=>self.rvol.advance_work_demand((Self::ins(sp)?.inv_volume.as_ref().ok_or_else(invalid)?.source)(b,self.at),inner,max.saturating_sub(1))?.checked_add(1),
            11=>self.rpart.advance_work_demand((Self::ins(sp)?.inv_part.as_ref().ok_or_else(invalid)?.source)(b,self.at),inner,max.saturating_sub(1))?.checked_add(1),
            3=>self.ival.advance_work_demand((sp.text.as_ref().ok_or_else(invalid)?.base)(b,self.at),inner,max.saturating_sub(1))?.checked_add(1),
            5=>self.ib.advance_work_demand((Self::ins(sp)?.inv_b.as_ref().ok_or_else(invalid)?.source)(m,b,self.at),inner,max.saturating_sub(1))?.checked_add(1),
            _=>Some(1),
        }.ok_or_else(invalid)?;
        Ok(if work<=max{work}else{0})
    }
    fn inverse_reply<'r>(&mut self,m:Ref<'_,M>,b:Ref<'_,S>,diff:Ref<'_,Puzzle5dDiff>,body:usize,max:u64,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>,recover:bool)->Result<Done<'r>,ValueError>{
        if M::listed_leaf(m.get()).is_some(){return self.x_inverse_reply(m,b,diff,body,max,effect,reply,recover)}
        let start=effect.performed_work();
        let g=effect.grant();
        let mut work=0;
        let result=(||->Result<RetainedCloneStep,RetirementPollExit>{
            let d=if recover{Default::default()}else{
                let d=self.inverse_demand(m,b,diff,body,max)?;
                if !retained_clone_grant_admits(g,d)||self.inverse_work_demand(m,b,diff,body,max)?==0{return Ok(RetainedCloneStep::Progress(Default::default()))}
                d
            };
            let sp=Self::spec(m.get())?;
            let inner=body.saturating_sub(1).max(CHILD_BODY_FLOOR);
            let child_max=max.saturating_sub(1);
            let mut p=progress(d);
            match self.inverse_phase{
                0=>{
                    work+=1;
                    *self.rows=Some(Vec::new());
                    if !self.inverts(sp)||diff.get()==&Puzzle5dDiff::default(){self.inverse_done=true;return Ok(RetainedCloneStep::Complete(p))}
                    let rows=self.rows.as_mut().ok_or_else(invalid)?;
                    let allocated=rows.try_reserve_exact(1);
                    p.retained_capacity_bytes=rows.capacity()*size_of::<M>();
                    if allocated.is_err()||!p.fits(g){return Err(ValueError::literal(ValueRefusalKind::AllocationFailed,"Puzzle5d inverse row allocation refused").with_retained_progress(p).into())}
                    rows.push((sp.inverse)(m.get(),b.get(),self.at));
                    match Self::inv_first(sp){Some(next)=>self.inverse_phase=next,None=>{self.inverse_done=true;return Ok(RetainedCloneStep::Complete(p))}}
                },
                1=>{
                    let q=protocol::retained_routed!(self.flight,effect,recover,IID,inner,child_max,None,work,|reply|
                        self.iid.advance_into(Self::inverse_key(sp,m,b,self.at)?,inner,child_max,&mut effect.nested(child(g,1)),reply),
                        self.iid.recover_advance_into(Self::inverse_key(sp,m,b,self.at)?,inner,child_max,&mut effect.nested(child(g,1)),reply)
                    ).map_err(RetirementPollExit::from)?.progress();
                    stalled(q,self.iid.value().is_some())?;p=paid(q,1);work+=1;
                    if self.iid.value().is_some(){self.inverse_phase=2}
                },
                2=>{
                    let ks=sp.id.as_ref().ok_or_else(invalid)?;
                    let mut v=None;
                    let q=native_child(effect,&mut work,|e,r|self.iid.take_into(&mut v,&mut e.nested(child(g,mutation_head::<M>())),r))??.progress();
                    if !(ks.put_inverse)(self.rows.as_mut().and_then(|r|r.first_mut()).ok_or_else(invalid)?,v.ok_or_else(invalid)?){return Err(invalid().into())}
                    p=paid(q,mutation_head::<M>());work+=1;
                    match Self::inv_next(sp,1){Some(next)=>self.inverse_phase=next,None=>{self.inverse_done=true;return Ok(RetainedCloneStep::Complete(p))}}
                },
                5=>{
                    let ib=Self::ins(sp)?.inv_b.as_ref().ok_or_else(invalid)?;
                    let q=protocol::retained_routed!(self.flight,effect,recover,IB,inner,child_max,None,work,|reply|
                        self.ib.advance_into((ib.source)(m,b,self.at),inner,child_max,&mut effect.nested(child(g,1)),reply),
                        self.ib.recover_advance_into((ib.source)(m,b,self.at),inner,child_max,&mut effect.nested(child(g,1)),reply)
                    ).map_err(RetirementPollExit::from)?.progress();
                    stalled(q,self.ib.value().is_some())?;p=paid(q,1);work+=1;
                    if self.ib.value().is_some(){self.inverse_phase=6}
                },
                6=>{
                    let ib=Self::ins(sp)?.inv_b.as_ref().ok_or_else(invalid)?;
                    let mut v=None;
                    let q=native_child(effect,&mut work,|e,r|self.ib.take_into(&mut v,&mut e.nested(child(g,mutation_head::<M>())),r))??.progress();
                    if !(ib.put)(self.rows.as_mut().and_then(|r|r.first_mut()).ok_or_else(invalid)?,v.ok_or_else(invalid)?){return Err(invalid().into())}
                    p=paid(q,mutation_head::<M>());work+=1;
                    match Self::inv_next(sp,5){Some(next)=>self.inverse_phase=next,None=>{self.inverse_done=true;return Ok(RetainedCloneStep::Complete(p))}}
                },
                3=>{
                    let ts=sp.text.as_ref().ok_or_else(invalid)?;
                    let q=protocol::retained_routed!(self.flight,effect,recover,IVAL,inner,child_max,None,work,|reply|
                        self.ival.advance_into((ts.base)(b,self.at),inner,child_max,&mut effect.nested(child(g,1)),reply),
                        self.ival.recover_advance_into((ts.base)(b,self.at),inner,child_max,&mut effect.nested(child(g,1)),reply)
                    ).map_err(RetirementPollExit::from)?.progress();
                    stalled(q,self.ival.value().is_some())?;p=paid(q,1);work+=1;
                    if self.ival.value().is_some(){self.inverse_phase=4}
                },
                4=>{
                    let ts=sp.text.as_ref().ok_or_else(invalid)?;
                    let mut v=None;
                    let q=native_child(effect,&mut work,|e,r|self.ival.take_into(&mut v,&mut e.nested(child(g,mutation_head::<M>())),r))??.progress();
                    if !(ts.put_inverse)(self.rows.as_mut().and_then(|r|r.first_mut()).ok_or_else(invalid)?,v.ok_or_else(invalid)?){return Err(invalid().into())}
                    p=paid(q,mutation_head::<M>());work+=1;
                    match Self::inv_next(sp,3){Some(next)=>self.inverse_phase=next,None=>{self.inverse_done=true;return Ok(RetainedCloneStep::Complete(p))}}
                },
                7=>{
                    let ia=Self::ins(sp)?.inv_a.as_ref().ok_or_else(invalid)?;
                    let q=protocol::retained_routed!(self.flight,effect,recover,DA,inner,child_max,None,work,|reply|
                        self.da.advance_into((ia.source)(m,b,self.at),inner,child_max,&mut effect.nested(child(g,1)),reply),
                        self.da.recover_advance_into((ia.source)(m,b,self.at),inner,child_max,&mut effect.nested(child(g,1)),reply)
                    ).map_err(RetirementPollExit::from)?.progress();
                    stalled(q,self.da.value().is_some())?;p=paid(q,1);work+=1;
                    if self.da.value().is_some(){self.inverse_phase=8}
                },
                8=>{
                    let ia=Self::ins(sp)?.inv_a.as_ref().ok_or_else(invalid)?;
                    let mut v=None;
                    let q=native_child(effect,&mut work,|e,r|self.da.take_into(&mut v,&mut e.nested(child(g,mutation_head::<M>())),r))??.progress();
                    if !(ia.put)(self.rows.as_mut().and_then(|r|r.first_mut()).ok_or_else(invalid)?,v.ok_or_else(invalid)?){return Err(invalid().into())}
                    p=paid(q,mutation_head::<M>());work+=1;
                    match Self::inv_next(sp,7){Some(next)=>self.inverse_phase=next,None=>{self.inverse_done=true;return Ok(RetainedCloneStep::Complete(p))}}
                },
                9=>{
                    let ir=Self::ins(sp)?.inv_volume.as_ref().ok_or_else(invalid)?;
                    let q=protocol::retained_routed!(self.flight,effect,recover,DRV,inner,child_max,None,work,|reply|
                        self.rvol.advance_into((ir.source)(b,self.at),inner,child_max,&mut effect.nested(child(g,1)),reply),
                        self.rvol.recover_advance_into((ir.source)(b,self.at),inner,child_max,&mut effect.nested(child(g,1)),reply)
                    ).map_err(RetirementPollExit::from)?.progress();
                    stalled(q,self.rvol.value().is_some())?;p=paid(q,1);work+=1;
                    if self.rvol.value().is_some(){self.inverse_phase=10}
                },
                10=>{
                    let ir=Self::ins(sp)?.inv_volume.as_ref().ok_or_else(invalid)?;
                    let mut v=None;
                    let q=native_child(effect,&mut work,|e,r|self.rvol.take_into(&mut v,&mut e.nested(child(g,mutation_head::<M>())),r))??.progress();
                    if !(ir.put)(self.rows.as_mut().and_then(|r|r.first_mut()).ok_or_else(invalid)?,v.ok_or_else(invalid)?){return Err(invalid().into())}
                    p=paid(q,mutation_head::<M>());work+=1;
                    match Self::inv_next(sp,9){Some(next)=>self.inverse_phase=next,None=>{self.inverse_done=true;return Ok(RetainedCloneStep::Complete(p))}}
                },
                11=>{
                    let ir=Self::ins(sp)?.inv_part.as_ref().ok_or_else(invalid)?;
                    let q=protocol::retained_routed!(self.flight,effect,recover,DRP,inner,child_max,None,work,|reply|
                        self.rpart.advance_into((ir.source)(b,self.at),inner,child_max,&mut effect.nested(child(g,1)),reply),
                        self.rpart.recover_advance_into((ir.source)(b,self.at),inner,child_max,&mut effect.nested(child(g,1)),reply)
                    ).map_err(RetirementPollExit::from)?.progress();
                    stalled(q,self.rpart.value().is_some())?;p=paid(q,1);work+=1;
                    if self.rpart.value().is_some(){self.inverse_phase=12}
                },
                12=>{
                    let ir=Self::ins(sp)?.inv_part.as_ref().ok_or_else(invalid)?;
                    let mut v=None;
                    let q=native_child(effect,&mut work,|e,r|self.rpart.take_into(&mut v,&mut e.nested(child(g,mutation_head::<M>())),r))??.progress();
                    if !(ir.put)(self.rows.as_mut().and_then(|r|r.first_mut()).ok_or_else(invalid)?,v.ok_or_else(invalid)?){return Err(invalid().into())}
                    p=paid(q,mutation_head::<M>());work+=1;
                    match Self::inv_next(sp,11){Some(next)=>self.inverse_phase=next,None=>{self.inverse_done=true;return Ok(RetainedCloneStep::Complete(p))}}
                },
                _=>return Err(invalid().into()),
            }
            Ok(RetainedCloneStep::Progress(p))
        })();
        record_extent(effect,&result);
        conclude(effect,start,result,work,|step|step.progress(),reply)
    }
    fn take_inverse(&mut self)->Vec<M>{self.rows.take().expect("funded Puzzle5d inverse")}
    fn begin_close(&mut self){self.closing=true;self.diagnostic.begin_close();self.x_begin_close();}
    fn close_started(&self)->bool{self.closing}
    fn begin_close_demand(&self)->RetirementDemand{if self.closing{Default::default()}else{fixed(13*size_of::<bool>())}}
    fn begin_close_work_demand(&self)->u64{u64::from(!self.closing)}
    fn begin_close_paid(&mut self,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedCloneProgress,ValueError>{
        let d=self.begin_close_demand();
        if self.closing||!retained_clone_grant_admits(effect.grant(),d){return RetainedWorkOutcome{result:Ok(Default::default()),work:0}}
        match effect.remaining_work_units().and_then(|remaining|if remaining==0{Ok(false)}else{effect.performed(1)}){
            Ok(true)=>{self.begin_close();RetainedWorkOutcome{result:Ok(progress(d)),work:1}},
            Ok(false)=>RetainedWorkOutcome{result:Ok(Default::default()),work:0},
            Err(error)=>RetainedWorkOutcome{result:Err(error),work:0},
        }
    }
    fn close_demand(&self,c:RetainedMutationCloseContext<'_,M>,body:usize)->Result<RetirementDemand,ValueError>{
        if !self.diagnostic.terminal_is_empty(){return self.diagnostic.close_demand(body)}
        if let Some(l)=self.ledger.as_ref(){return semio_framework_value::ErasedSnapshotRetirement::next_demand(l,body)}
        if self.messages.is_some(){return Ok(fixed(size_of::<MutationMessageLedgerRetirement>()+2*size_of::<Vec<MutationMessage>>()))}
        if let Some(q)=self.x_close_quote(body){return q.map(|(d,_)|d)}
        macro_rules! slot{($f:ident)=>{if !self.$f.terminal_is_empty(){return if self.$f.close_started(){self.$f.close_demand(body)}else{Ok(self.$f.begin_close_demand())}}}}
        slot!(did);slot!(dval);slot!(iid);slot!(ival);slot!(da);slot!(db);slot!(ib);slot!(rpart);slot!(rvol);
        if !self.retirement.is_empty()||self.output.is_some(){return self.retirement.next_owner_demands::<Puzzle5dDiff>(self.output.is_some(),&None,body)}
        if let Some(r)=self.row_close.as_ref(){return if r.terminal_is_empty(){Ok(fixed(2*size_of::<Option<FactoryVectorRetirement<M>>>()))}else{r.demands(c.mutations,body)}}
        if self.rows.is_some(){return Ok(FactoryVectorRetirement::<M>::constructor_demand())}
        Ok(Default::default())
    }
    fn close_work_demand(&self,c:RetainedMutationCloseContext<'_,M>,body:usize)->Result<u64,ValueError>{
        if !self.diagnostic.terminal_is_empty(){return self.diagnostic.close_work_demand(body)}
        if let Some(ledger)=self.ledger.as_ref(){return semio_framework_value::ErasedSnapshotRetirement::next_computational_work(ledger,body)}
        if self.messages.is_some(){return Ok(1)}
        if let Some(q)=self.x_close_quote(body){return q.map(|(_,w)|w)}
        macro_rules! slot{($f:ident)=>{if !self.$f.terminal_is_empty(){return if self.$f.close_started(){self.$f.close_work_demand(body)}else{Ok(self.$f.begin_close_work_demand())}}}}
        slot!(did);slot!(dval);slot!(iid);slot!(ival);slot!(da);slot!(db);slot!(ib);slot!(rpart);slot!(rvol);
        if !self.retirement.is_empty()||self.output.is_some(){return self.retirement.next_owner_work::<Puzzle5dDiff>(self.output.is_some(),&None,body)}
        if let Some(rows)=self.row_close.as_ref(){return if rows.terminal_is_empty(){Ok(1)}else{rows.close_work_demand(c.mutations,body)}}
        Ok(u64::from(self.rows.is_some()))
    }
    fn requires_original_birth(&self)->bool{
        if !self.flight.idle(){return false}
        if !self.diagnostic.terminal_is_empty(){return self.diagnostic.requires_original_birth()}
        if self.ledger.is_some()||self.messages.is_some(){return false}
        if let Some(r)=self.x_requires_original_birth(){return r}
        macro_rules! slot{($f:ident)=>{if !self.$f.terminal_is_empty(){return self.$f.close_started()&&self.$f.requires_original_birth()}}}
        slot!(did);slot!(dval);slot!(iid);slot!(ival);slot!(da);slot!(db);slot!(ib);slot!(rpart);slot!(rvol);
        if !self.retirement.is_empty(){return self.retirement.requires_original_birth()}
        self.output.is_none()&&self.row_close.as_ref().is_some_and(FactoryVectorRetirement::requires_original_birth)
    }
    fn requires_original_control(&self)->bool{
        if let Some(loaned)=self.flight.loaned(){return loaned}
        if !self.diagnostic.terminal_is_empty(){return self.diagnostic.requires_original_control()}
        if self.ledger.is_some()||self.messages.is_some(){return false}
        if let Some(r)=self.x_requires_original_control(){return r}
        macro_rules! slot{($f:ident)=>{if !self.$f.terminal_is_empty(){return self.$f.close_started()&&self.$f.requires_original_control()}}}
        slot!(did);slot!(dval);slot!(iid);slot!(ival);slot!(da);slot!(db);slot!(ib);slot!(rpart);slot!(rvol);
        if !self.retirement.is_empty(){return self.retirement.requires_original_control()}
        self.output.is_none()&&self.row_close.as_ref().is_some_and(FactoryVectorRetirement::requires_original_control)
    }
    fn close_original_birth_step(&mut self,original:&mut OriginalRetirementCloseLoan<'_>,grant:RetainedCloneGrant)->OriginalRetirementPoll{
        if !self.diagnostic.terminal_is_empty(){return self.diagnostic.close_original_birth_step(original,grant)}
        if let Some(r)=self.x_close_original_birth_step(original,grant){return r}
        macro_rules! slot{($f:ident)=>{if !self.$f.terminal_is_empty(){return self.$f.close_original_birth_step(original,grant)}}}
        slot!(did);slot!(dval);slot!(iid);slot!(ival);slot!(da);slot!(db);slot!(ib);slot!(rpart);slot!(rvol);
        if !self.retirement.is_empty(){return self.retirement.step_original_birth(original,grant)}
        self.row_close.as_mut().expect("selected original Puzzle5d inverse rows").close_original_birth_step(original,grant)
    }
    fn close_reply<'r>(&mut self,c:RetainedMutationCloseContext<'_,M>,mut original:Option<&mut OriginalRetirementCloseLoan<'_>>,body:usize,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>,recover:bool)->Result<Done<'r>,ValueError>{
        let start=effect.performed_work();
        let g=effect.grant();
        let mut work=0;
        let result=(||->Result<RetainedCloneStep,RetirementPollExit>{
            if !self.closing{return Err(invalid().into())}
            let d=if recover{Default::default()}else{
                let d=self.close_demand(c,body)?;
                if !retained_clone_grant_admits(g,d)||self.close_work_demand(c,body)?>effect.remaining_work_units()?{return Ok(RetainedCloneStep::Progress(Default::default()))}
                d
            };
            let step=if !self.diagnostic.terminal_is_empty(){
                if recover{if self.flight.resume(effect,body,0,original.as_deref_mut())?!=CDIAG{return Err(invalid().into())}}else{self.flight.start(effect,CDIAG,body,0,original.as_deref_mut())?;}
                let before=effect.performed_work();
                let mut stored=None;
                let reply=semio_framework_value::retained_clone::OriginalEffectReply::borrow(&mut stored)?;
                drop(match (recover,original){
                    (false,None)=>self.diagnostic.close_into(body,effect,reply),
                    (true,None)=>self.diagnostic.recover_close_into(body,effect,reply),
                    (false,Some(loan))=>self.diagnostic.close_original_into(loan,body,effect,reply),
                    (true,Some(loan))=>self.diagnostic.recover_close_original_into(loan,body,effect,reply),
                }?);
                work+=effect.performed_work().saturating_sub(before);
                self.flight.settle(&mut stored).ok_or(RetirementPollExit::Pending(0))?.map_err(RetirementPollExit::from)?
            }else if let Some(ledger)=self.ledger.as_mut(){
                let step=ledger.close_step(g)?;
                work+=u128::from(ledger.last_turn_work());
                if ledger.terminal_is_empty(){self.ledger.take();}
                step
            }else if let Some(rows)=self.messages.take(){
                *self.ledger=Some(MutationMessageLedgerRetirement::new(String::new(),rows));
                work+=1;
                RetainedCloneStep::Progress(progress(d))
            }else if let Some(step)=self.x_close_step(original.as_deref_mut(),body,effect,recover,&mut work){step?
            }else if !self.did.terminal_is_empty(){field_close(&mut self.did,&mut self.flight,CDID,original,body,effect,recover,&mut work)?
            }else if !self.dval.terminal_is_empty(){field_close(&mut self.dval,&mut self.flight,CDVAL,original,body,effect,recover,&mut work)?
            }else if !self.iid.terminal_is_empty(){field_close(&mut self.iid,&mut self.flight,CIID,original,body,effect,recover,&mut work)?
            }else if !self.ival.terminal_is_empty(){field_close(&mut self.ival,&mut self.flight,CIVAL,original,body,effect,recover,&mut work)?
            }else if !self.da.terminal_is_empty(){field_close(&mut self.da,&mut self.flight,CDA,original,body,effect,recover,&mut work)?
            }else if !self.db.terminal_is_empty(){field_close(&mut self.db,&mut self.flight,CDB,original,body,effect,recover,&mut work)?
            }else if !self.ib.terminal_is_empty(){field_close(&mut self.ib,&mut self.flight,CIB,original,body,effect,recover,&mut work)?
            }else if !self.rpart.terminal_is_empty(){field_close(&mut self.rpart,&mut self.flight,CRP,original,body,effect,recover,&mut work)?
            }else if !self.rvol.terminal_is_empty(){field_close(&mut self.rvol,&mut self.flight,CRV,original,body,effect,recover,&mut work)?
            }else if !self.retirement.is_empty()||self.output.is_some(){
                owner_close(&mut self.retirement,&mut self.output,&mut self.flight,COUT,original,body,effect,recover,&mut work)?
            }else if let Some(rows)=self.row_close.as_mut(){
                if rows.terminal_is_empty(){self.row_close=None;work+=1;RetainedCloneStep::Progress(progress(d))}
                else{poll_close(&mut self.flight,CROWS,original,body,effect,recover,&mut work,|original,effect|if let Some(original)=original{rows.close_original_step(original,body,effect)}else{rows.close_step(c.mutations,body,effect)})?}
            }else if self.rows.is_some(){
                poll_close(&mut self.flight,CADMIT,None,body,effect,recover,&mut work,|_,effect|FactoryVectorRetirement::admit(&mut self.rows,&mut self.row_close,effect).map_err(Into::into))?
            }else{return Ok(RetainedCloneStep::Complete(Default::default()))};
            Ok(RetainedCloneStep::Progress(step.progress()))
        })();
        record_extent(effect,&result);
        conclude(effect,start,result,work,|step|step.progress(),reply)
    }
    fn terminal_is_empty(&self)->bool{
        self.closing&&self.x_terminal_is_empty()&&self.diagnostic.terminal_is_empty()&&self.messages.is_none()&&self.ledger.is_none()&&self.did.terminal_is_empty()&&self.dval.terminal_is_empty()&&self.iid.terminal_is_empty()&&self.ival.terminal_is_empty()&&self.da.terminal_is_empty()&&self.db.terminal_is_empty()&&self.ib.terminal_is_empty()&&self.rpart.terminal_is_empty()&&self.rvol.terminal_is_empty()&&self.output.is_none()&&self.rows.is_none()&&self.row_close.is_none()&&self.retirement.is_empty()
    }
}

impl<M:Puzzle5dRetained> Drop for Puzzle5dMutationPreparation<M>{fn drop(&mut self){assert!(std::thread::panicking()||self.terminal_is_empty(),"Puzzle5d retained mutation requires exact issuer closure");}}
