//! 🧳️ Funded retained decision and inverse of the Puzzle3d mutations: diff rows and inverse rows are built stepwise under the caller's grant.
use super::{Puzzle3dMutation,Puzzle3dSnapshot,Puzzle3dDiff};
use semio_s_artifact_puzzle_3d_model::{Puzzle3dAttraction,Puzzle3dReferenceSource,Puzzle3dKindCatalogs,Puzzle3dObject,Puzzle3dTargetVolume,Puzzle3dReference,Puzzle3dVortex};
use protocol::{RetainedMutation,RetainedMutationPreparation,RetainedMutationDecision,RetainedMutationCloseContext,RetainedDiagnosticPreparation,RetainedDiagnosticSpec,RetainedDiagnosticList,RetainedDiagnosticTarget,TextReadView,RetainedFieldPreparation,MutationMessage,MutationMessageLedgerRetirement};
use semio_framework_value::{RetirementDemand,ValueError,ValueRefusalKind,retained_clone::{RetainedCloneRef,RetainedCloneGrant,RetainedCloneProgress,RetainedCloneStep,RetainedCloneClose,retained_clone_grant_admits}};
use semio_framework_value::factory::vector::FactoryVectorRetirement;
use semio_framework_value::{OriginalRetirementCloseLoan,OriginalRetirementPoll,RetainedAllocationEffect,RetainedWorkOutcome,RetirementPollExit};
use protocol::retained::{Done,Flight,Reply,conclude,native_child};
use std::mem::{ManuallyDrop,size_of};

#[macro_use]
#[path="📐️rows/🦀️.rs"]
mod rows;
#[path="➕️inserts/🦀️.rs"]
mod inserts;
#[path="➖️removes/🦀️.rs"]
mod removes;
#[path="🪺️nested/🦀️.rs"]
mod nested_rows;
#[path="🌊️cascades/🦀️.rs"]
mod cascades;
#[path="✋️selection/🦀️.rs"]
mod selection;
use semio_framework_replication_retained_selection_index::{index,messages};
#[path="📨️texts/🦀️.rs"]
mod texts;

pub(crate) type Text=String;
pub(crate) type OptText=Option<Text>;
pub(crate) type OptCat=Option<Puzzle3dKindCatalogs>;
pub(crate) type Ref<'a,T>=RetainedCloneRef<'a,T>;
pub(crate) type Inverse=Vec<Puzzle3dMutation>;
pub(crate) type Msg=messages::Msg<Puzzle3dMutation>;
pub(crate) type Msgs=messages::Msgs<Puzzle3dMutation>;

/// 🪆️ One cloned field of a leaf: the slot ordinal of its type, where it is read from the command and the base snapshot, and where its funded clone is written.
pub(crate) struct Step<T:'static,O:'static>{
    pub n:usize,
    pub source:for<'a> fn(Ref<'a,Puzzle3dMutation>,Ref<'a,Puzzle3dSnapshot>,usize)->Ref<'a,T>,
    pub put:fn(&mut O,&Puzzle3dMutation,&Puzzle3dSnapshot,usize,T),
    pub when:fn(&Puzzle3dMutation,&Puzzle3dSnapshot,usize)->bool,
}

/// 🧭️ The verdict on the found target: go on, nothing to change, or the nested target is missing.
#[derive(Clone,Copy,PartialEq,Eq)]
pub(crate) enum Verdict{Go,Same,Missing}

pub(crate) fn always(_:&Puzzle3dMutation,_:&Puzzle3dSnapshot,_:usize)->bool{true}

impl<O:'static> Fill<O>{
    fn when(&self)->fn(&Puzzle3dMutation,&Puzzle3dSnapshot,usize)->bool{match self{Fill::T(s)=>s.when,Fill::O(s)=>s.when,Fill::S(s)=>s.when,Fill::C(s)=>s.when,Fill::Obj(s)=>s.when,Fill::Vol(s)=>s.when,Fill::Rfc(s)=>s.when,Fill::V(s)=>s.when}}
    fn skip(fills:&[Self],from:usize,m:&Puzzle3dMutation,b:&Puzzle3dSnapshot,at:usize)->usize{(from..fills.len()).find(|&i|(fills[i].when())(m,b,at)).unwrap_or(fills.len())}
}

/// 🪆️ The typed clone steps a leaf runs, each owning one field slot of its type.
pub(crate) enum Fill<O:'static>{
    T(Step<Text,O>),
    O(Step<OptText,O>),
    S(Step<Puzzle3dReferenceSource,O>),
    C(Step<OptCat,O>),
    Obj(Step<Puzzle3dObject,O>),
    Vol(Step<Puzzle3dTargetVolume,O>),
    Rfc(Step<Puzzle3dReference,O>),
    V(Step<Puzzle3dVortex,O>),
}

/// 🔎️ How the target of a leaf is found: an existing row, a fresh row that is a refusal or a no-op when present, or the document itself.
#[derive(Clone,Copy)]
pub(crate) enum Mode{Target,Fresh{fatal:bool},Single,Selection(&'static selection::SelLeaf)}

/// 🌊️ The attractions a removal severs: which ones touch the removed row, where their ids and rows are read, and where the removals and the reconnects are written, one attraction per turn.
pub(crate) struct Cascade{
    pub touches:fn(&Puzzle3dMutation,&Puzzle3dSnapshot,usize,&Puzzle3dAttraction)->bool,
    pub id:for<'a> fn(Ref<'a,Puzzle3dSnapshot>,usize)->Ref<'a,Text>,
    pub row:for<'a> fn(Ref<'a,Puzzle3dSnapshot>,usize)->Ref<'a,Puzzle3dAttraction>,
    pub open:fn(&mut Puzzle3dDiff,usize)->Result<usize,std::collections::TryReserveError>,
    pub removal_bytes:usize,
    pub put_diff:fn(&mut Puzzle3dDiff,usize,Text),
    pub put_inverse:fn(&mut Inverse,Puzzle3dAttraction,usize),
}

/// 🧭️ The field access of one leaf over the snapshot, the diff and the inverse rows.
pub(crate) struct Spec{
    pub mode:Mode,
    pub count:fn(&Puzzle3dSnapshot)->usize,
    pub is_at:fn(&Puzzle3dSnapshot,usize,&Puzzle3dMutation)->bool,
    pub place:fn(&Puzzle3dMutation,&Puzzle3dSnapshot)->usize,
    pub invalid:fn(&Puzzle3dMutation)->bool,
    pub check:fn(&Puzzle3dMutation,&Puzzle3dSnapshot,usize)->Verdict,
    pub open:fn(&mut Puzzle3dDiff,&Puzzle3dMutation,&Puzzle3dSnapshot,usize)->Result<usize,std::collections::TryReserveError>,
    pub open_bytes:usize,
    pub row_bytes:usize,
    pub skeleton:fn(&Puzzle3dMutation,&Puzzle3dSnapshot,usize,&mut Inverse),
    pub ireserve:usize,
    pub cascade:Option<&'static Cascade>,
    pub msgs:Msgs,
    pub dfills:&'static [Fill<Puzzle3dDiff>],
    pub ifills:&'static [Fill<Inverse>],
}

macro_rules! fm{($self:ident,$f:expr;$p:ident,$s:ident=>$body:expr)=>{match $f{
    Fill::T($s)=>{let $p=&mut $self.t[$s.n];$body},Fill::O($s)=>{let $p=&mut $self.o[$s.n];$body},Fill::S($s)=>{let $p=&mut $self.s[$s.n];$body},Fill::C($s)=>{let $p=&mut $self.c[$s.n];$body},
    Fill::Obj($s)=>{let $p=&mut $self.ob[$s.n];$body},Fill::Vol($s)=>{let $p=&mut $self.vo[$s.n];$body},Fill::Rfc($s)=>{let $p=&mut $self.rf[$s.n];$body},Fill::V($s)=>{let $p=&mut $self.vx[$s.n];$body},
}}}
macro_rules! fr{($self:ident,$f:expr;$p:ident,$s:ident=>$body:expr)=>{match $f{
    Fill::T($s)=>{let $p=&$self.t[$s.n];$body},Fill::O($s)=>{let $p=&$self.o[$s.n];$body},Fill::S($s)=>{let $p=&$self.s[$s.n];$body},Fill::C($s)=>{let $p=&$self.c[$s.n];$body},
    Fill::Obj($s)=>{let $p=&$self.ob[$s.n];$body},Fill::Vol($s)=>{let $p=&$self.vo[$s.n];$body},Fill::Rfc($s)=>{let $p=&$self.rf[$s.n];$body},Fill::V($s)=>{let $p=&$self.vx[$s.n];$body},
}}}

fn invalid()->ValueError{ValueError::literal(ValueRefusalKind::InvariantViolated,"Puzzle3d retained mutation custody changed")}
fn unsupported()->ValueError{ValueError::literal(ValueRefusalKind::UnsupportedOwner,"Puzzle3d retained mutation leaf is not funded")}
fn progress(d:RetirementDemand)->RetainedCloneProgress{RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()}}
fn fixed(copy_bytes:usize)->RetirementDemand{RetirementDemand{copy_bytes,depth:1,..Default::default()}}
fn nested(mut d:RetirementDemand,head:usize)->Result<RetirementDemand,ValueError>{d.copy_bytes=d.copy_bytes.checked_add(head).ok_or_else(invalid)?;d.depth=d.depth.checked_add(1).ok_or_else(invalid)?;Ok(d)}
fn child(g:RetainedCloneGrant,head:usize)->RetainedCloneGrant{RetainedCloneGrant{maximum_copy_bytes:g.maximum_copy_bytes-head,maximum_depth:g.maximum_depth-1,..g}}
fn paid(mut p:RetainedCloneProgress,head:usize)->RetainedCloneProgress{p.copied_items=p.copied_items.max(1);p.copied_bytes+=head;p}
fn stalled(p:RetainedCloneProgress,ready:bool)->Result<(),ValueError>{if p==RetainedCloneProgress::default()&&!ready{Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"Puzzle3d retained child made no progress"))}else{Ok(())}}

/// 🪢️ Settles one field slot of the close ladder: begins its closure, then retires it under the issuer's grant.
/// 📏️ Records the retained extent of the turn on its effect, as the child receipt requires whenever a step retains capacity.
fn record_extent(effect:&mut RetainedAllocationEffect<'_>,result:&Result<RetainedCloneStep,RetirementPollExit>){
    if let Ok(step)=result{let allocated=step.progress().retained_capacity_bytes;if allocated!=0&&effect.actual().is_none(){*effect.actual()=Some(allocated)}}
}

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

/// 🧱️ The smallest body a child step may run in: one index and the largest array element a cloned record holds, so no child quotes zero work.
const CHILD_BODY_FLOOR:usize=size_of::<usize>()+if size_of::<Puzzle3dVortex>()>size_of::<f64>(){size_of::<Puzzle3dVortex>()}else{size_of::<f64>()};
const ADV:u8=1;const DIAG:u8=3;
const CT:u8=4;const CO:u8=5;const CS:u8=6;const CC:u8=7;const COB:u8=8;const CVO:u8=9;const CRF:u8=10;const CVX:u8=11;
const CDIAG:u8=12;const COUT:u8=13;const CROWS:u8=14;const CADMIT:u8=15;const CRA:u8=16;const CSET:usize=3;

/// 🧳️ One preparation serves the decision and the inverse of a Puzzle3d command and closes every owned partial exactly.
pub struct Puzzle3dMutationPreparation{
    flight:Flight,
    diagnostic:RetainedDiagnosticPreparation<0>,
    d1:RetainedDiagnosticPreparation<1>,
    d2:RetainedDiagnosticPreparation<2>,
    list:Option<RetainedDiagnosticList>,
    plan:messages::Plan,
    lscan:usize,
    second:bool,
    noop:bool,
    dk:u8,
    dclosing:bool,
    messages:ManuallyDrop<Option<Vec<MutationMessage>>>,
    ledger:ManuallyDrop<Option<MutationMessageLedgerRetirement>>,
    output:ManuallyDrop<Option<Puzzle3dDiff>>,
    rows:ManuallyDrop<Option<Inverse>>,
    retirement:RetainedCloneClose,
    row_close:Option<FactoryVectorRetirement<Puzzle3dMutation>>,
    t:[RetainedFieldPreparation<Text>;4],
    o:[RetainedFieldPreparation<OptText>;3],
    s:[RetainedFieldPreparation<Puzzle3dReferenceSource>;2],
    c:[RetainedFieldPreparation<OptCat>;2],
    ob:[RetainedFieldPreparation<Puzzle3dObject>;1],
    vo:[RetainedFieldPreparation<Puzzle3dTargetVolume>;1],
    rf:[RetainedFieldPreparation<Puzzle3dReference>;1],
    vx:[RetainedFieldPreparation<Puzzle3dVortex>;2],
    ra:[RetainedFieldPreparation<Puzzle3dAttraction>;1],
    sel:Option<selection::Sel>,
    reason:Option<&'static str>,
    cursor:usize,
    scan:usize,
    n:usize,
    picked:usize,
    cur:usize,
    k:usize,
    at:Option<usize>,
    decision_phase:u8,
    inverse_phase:u8,
    decision_done:bool,
    inverse_done:bool,
    closing:bool,
}

impl Puzzle3dMutationPreparation{
    fn extra(&self,sp:&Spec)->usize{sp.cascade.map_or(0,|c|c.removal_bytes*self.n)}
    fn diff_finish(&mut self,sp:&Spec,m:&Puzzle3dMutation)->bool{
        if sp.cascade.is_some()&&self.n>0{self.scan=0;self.picked=0;self.decision_phase=40;false}else{self.finish(sp,m)}
    }
    fn inverse_fills(&mut self,sp:&Spec,m:&Puzzle3dMutation,b:&Puzzle3dSnapshot,at:usize)->bool{
        self.k=Fill::skip(sp.ifills,0,m,b,at);
        if self.k==sp.ifills.len(){self.inverse_done=true;true}else{self.inverse_phase=20;false}
    }

    fn row_msg(&self,sp:&Spec)->Result<Msg,ValueError>{
        match self.reason{Some("mutation.invariant")=>sp.msgs.invariant,Some("mutation.duplicate-id")=>sp.msgs.duplicate,Some(_)=>if self.second{sp.msgs.second}else{sp.msgs.missing},None=>sp.msgs.same}.ok_or_else(invalid)
    }
    fn plan_for(&self,sp:&Spec,m:&Puzzle3dMutation)->messages::Plan{
        let mut plan=messages::Plan::default();
        match (&sp.mode,self.reason){
            (Mode::Selection(l),Some("mutation.invariant"))=>plan.push(if !(l.ok)(m){messages::NOT_FINITE}else if (l.targets)(m).is_empty(){messages::EMPTY}else{messages::DUPLICATE}),
            (Mode::Selection(_),Some(_))=>plan.push(messages::UNKNOWN),
            (Mode::Selection(_),None)=>if let Some(s)=&self.sel{
                if s.missing>0{plan.push(messages::PARTIAL_MISSING)}
                if s.locked>0{plan.push(messages::PARTIAL_LOCKED)}
                if self.noop{plan.push(messages::NO_CHANGE)}else if s.followers>0||s.amod_count()>0{plan.push(messages::CASCADE)}
            },
            (_,reason)=>if reason.is_some()||self.noop{plan.push(messages::ROW)},
        }
        plan
    }
    fn finish(&mut self,sp:&Spec,m:&Puzzle3dMutation)->bool{
        if self.plan_for(sp,m).len()==0{self.decision_done=true;true}else{self.decision_phase=9;false}
    }
    fn list_len(&self,sp:&Spec,kind:u8,m:&Puzzle3dMutation)->Result<usize,ValueError>{
        let nt=(Self::leaf(sp)?.targets)(m).len();
        let s=||self.sel.as_ref().ok_or_else(invalid);
        Ok(match kind{messages::PARTIAL_MISSING=>s()?.missing,messages::PARTIAL_LOCKED=>s()?.locked,messages::CASCADE=>s()?.followers+s()?.amod_count(),_=>nt})
    }
    fn begin_message(&mut self,sp:&Spec,m:&Puzzle3dMutation)->Result<(),ValueError>{
        let kind=self.plan.current().ok_or_else(invalid)?;
        self.lscan=0;
        if kind==messages::ROW{self.dk=self.row_msg(sp)?.srcs.len() as u8;self.decision_phase=10}
        else{self.dk=match kind{messages::DUPLICATE|messages::UNKNOWN=>1,messages::CASCADE=>2,_=>0};let list=RetainedDiagnosticList::new(self.list_len(sp,kind,m)?);self.decision_phase=if list.is_done(){15}else{14};self.list=Some(list)}
        Ok(())
    }
    fn end_message(&mut self,sp:&Spec,m:&Puzzle3dMutation)->Result<bool,ValueError>{
        if !(match self.dk{0=>self.diagnostic.terminal_is_empty(),1=>self.d1.terminal_is_empty(),_=>self.d2.terminal_is_empty()}&&self.list.as_ref().is_none_or(|l|l.terminal_is_empty())){return Err(invalid())}
        match self.dk{0=>self.diagnostic=Default::default(),1=>self.d1=Default::default(),_=>self.d2=Default::default()}
        self.list=None;
        self.plan.advance();
        if self.plan.current().is_some(){self.begin_message(sp,m)?;Ok(false)}else{self.decision_done=true;Ok(true)}
    }
    fn list_view<'a>(&self,sp:&Spec,kind:u8,m:&'a Puzzle3dMutation,b:&'a Puzzle3dSnapshot)->Result<(bool,Option<TextReadView<'a>>),ValueError>{
        let l=self.list.as_ref().ok_or_else(invalid)?;
        if !l.needs_source(){return Ok((false,None))}
        let s=||self.sel.as_ref().ok_or_else(invalid);
        let (id,hit)=match kind{
            messages::CASCADE=>{let s=s()?;let f=s.followers;(if self.lscan<f{b.objects[s.follower_at(self.lscan)].id.as_str()}else{b.attractions[s.amod_at(self.lscan-f)].id.as_str()},true)},
            messages::PARTIAL_MISSING|messages::PARTIAL_LOCKED=>{let t=(Self::leaf(sp)?.targets)(m);(t[self.lscan].as_str(),s()?.class_of(self.lscan)==if kind==messages::PARTIAL_MISSING{selection::MISSING}else{selection::LOCKED})},
            _=>((Self::leaf(sp)?.targets)(m)[self.lscan].as_str(),true),
        };
        Ok((!hit,hit.then(||TextReadView::from_str(id))))
    }
    fn list_spec(&self,sp:&Spec,kind:u8,m:&Puzzle3dMutation)->Result<(RetainedDiagnosticSpec,usize),ValueError>{
        let nt=(Self::leaf(sp)?.targets)(m).len();
        let total=nt.max(self.list_len(sp,kind,m)?);
        Ok(match kind{
            messages::NOT_FINITE=>(Self::leaf(sp)?.bad,total),messages::EMPTY=>(messages::EMPTY_SPEC,total),messages::DUPLICATE=>(messages::DUPLICATE_SPEC,total),messages::UNKNOWN=>(texts::UNKNOWN_SPEC,total),
            messages::PARTIAL_MISSING=>(messages::PARTIAL_MISSING_SPEC,total),messages::PARTIAL_LOCKED=>(messages::PARTIAL_LOCKED_SPEC,total),messages::CASCADE=>(texts::CASCADE_SPEC,total),messages::NO_CHANGE=>(messages::NO_CHANGE_SPEC,total),
            _=>return Err(invalid()),
        })
    }
    fn ctx<'a>(&self,sp:&Spec,kind:u8,m:&'a Puzzle3dMutation)->SlotCtx<'a>{
        let (nt,dup)=match &sp.mode{Mode::Selection(l)=>{let t=(l.targets)(m);(t.len(),self.sel.as_ref().and_then(|s|t.get(s.dup_at)).map_or("",|x|x.as_str()))},_=>(0,"")};
        let nums=match (kind,&self.sel){(messages::UNKNOWN,_)=>[nt as f64,0.0],(messages::CASCADE,Some(s))=>[s.followers as f64,s.amod_count() as f64],_=>[0.0;2]};
        SlotCtx{kind,row:if kind==messages::ROW{self.row_msg(sp).ok()}else{None},nums,dup}
    }
    fn diag_active(&self)->Option<u8>{
        if !self.diagnostic.terminal_is_empty(){Some(0)}else if !self.d1.terminal_is_empty(){Some(1)}else if !self.d2.terminal_is_empty(){Some(2)}else if self.list.as_ref().is_some_and(|l|!l.terminal_is_empty()){Some(3)}else{None}
    }
    fn leaf(sp:&Spec)->Result<&'static selection::SelLeaf,ValueError>{match sp.mode{Mode::Selection(l)=>Ok(l),_=>Err(invalid())}}
    fn spec(m:&Puzzle3dMutation)->Result<&'static Spec,ValueError>{rows::spec(m).or_else(||inserts::spec(m)).or_else(||removes::spec(m)).or_else(||nested_rows::spec(m)).or_else(||selection::spec(m)).ok_or_else(unsupported)}
}


/// 🏷️ The detail and target slots one message reads: command ids, the repeated id, or counts.
struct SlotCtx<'a>{kind:u8,row:Option<Msg>,nums:[f64;2],dup:&'a str}
impl<'a> SlotCtx<'a>{
    fn slots<const N:usize>(&self,m:&'a Puzzle3dMutation)->[RetainedDiagnosticTarget<'a>;N]{
        std::array::from_fn(|i|match self.kind{
            messages::ROW=>RetainedDiagnosticTarget::Text(TextReadView::from_str((self.row.expect("admitted row message").srcs[i])(m))),
            messages::DUPLICATE=>RetainedDiagnosticTarget::Text(TextReadView::from_str(self.dup)),
            _=>RetainedDiagnosticTarget::Number(self.nums[i]),
        })
    }
}

macro_rules! diag{($self:ident,|$d:ident|$e:expr)=>{match $self.dk{0=>{let $d=&mut $self.diagnostic;$e},1=>{let $d=&mut $self.d1;$e},_=>{let $d=&mut $self.d2;$e}}}}
macro_rules! diag_ref{($self:ident,|$d:ident|$e:expr)=>{match $self.dk{0=>{let $d=&$self.diagnostic;$e},1=>{let $d=&$self.d1;$e},_=>{let $d=&$self.d2;$e}}}}

impl RetainedMutation<Puzzle3dSnapshot> for Puzzle3dMutation{type Preparation=Puzzle3dMutationPreparation;}

macro_rules! each_slot{($self:ident,$m:ident)=>{$m!($self.t,CT);$m!($self.o,CO);$m!($self.s,CS);$m!($self.c,CC);$m!($self.ob,COB);$m!($self.vo,CVO);$m!($self.rf,CRF);$m!($self.vx,CVX);$m!($self.ra,CRA);}}

impl RetainedMutationPreparation<Puzzle3dSnapshot,Puzzle3dMutation> for Puzzle3dMutationPreparation{
    fn new()->Self{Self{flight:Default::default(),diagnostic:Default::default(),d1:Default::default(),d2:Default::default(),list:None,plan:Default::default(),lscan:0,second:false,noop:false,dk:0,dclosing:false,messages:ManuallyDrop::new(None),ledger:ManuallyDrop::new(None),output:ManuallyDrop::new(None),rows:ManuallyDrop::new(None),retirement:Default::default(),row_close:None,t:Default::default(),o:Default::default(),s:Default::default(),c:Default::default(),ob:Default::default(),vo:Default::default(),rf:Default::default(),vx:Default::default(),ra:Default::default(),sel:None,reason:None,cursor:0,scan:0,n:0,picked:0,cur:0,k:0,at:None,decision_phase:0,inverse_phase:0,decision_done:false,inverse_done:false,closing:false}}
    fn birth_work()->Result<u64,ValueError>{
        let owners=[
            RetainedFieldPreparation::<Text>::embedded_birth_work()?.checked_mul(4).ok_or_else(invalid)?,
            RetainedFieldPreparation::<OptText>::embedded_birth_work()?.checked_mul(3).ok_or_else(invalid)?,
            RetainedFieldPreparation::<Puzzle3dReferenceSource>::embedded_birth_work()?.checked_mul(2).ok_or_else(invalid)?,
            RetainedFieldPreparation::<OptCat>::embedded_birth_work()?.checked_mul(2).ok_or_else(invalid)?,
            RetainedFieldPreparation::<Puzzle3dObject>::embedded_birth_work()?,
            RetainedFieldPreparation::<Puzzle3dTargetVolume>::embedded_birth_work()?,
            RetainedFieldPreparation::<Puzzle3dReference>::embedded_birth_work()?,
            RetainedFieldPreparation::<Puzzle3dVortex>::embedded_birth_work()?.checked_mul(2).ok_or_else(invalid)?,
            RetainedFieldPreparation::<Puzzle3dAttraction>::embedded_birth_work()?,
        ];
        owners.into_iter().try_fold(1u64,|work,owner|work.checked_add(owner).ok_or_else(invalid))
    }
    fn decision_demand(&self,m:Ref<'_,Puzzle3dMutation>,b:Ref<'_,Puzzle3dSnapshot>,body:usize,max:u64)->Result<RetirementDemand,ValueError>{
        if self.closing||self.decision_done{return Err(invalid())}
        let sp=Self::spec(m.get())?;
        let inner=body.saturating_sub(1).max(CHILD_BODY_FLOOR);
        Ok(match self.decision_phase{
            0|2=>fixed(2*size_of::<bool>()),
            1=>fixed(2*size_of::<usize>()),
            3=>RetirementDemand{capacity_bytes:sp.open_bytes+self.extra(sp),..fixed(size_of::<Puzzle3dDiff>()+sp.row_bytes)},
            30|40=>fixed(2*size_of::<usize>()),
            60=>{let l=Self::leaf(sp)?;RetirementDemand{capacity_bytes:selection::Sel::bytes(l,m.get(),b.get()),..fixed(2*size_of::<usize>())}},
            selection::COLALLOC=>RetirementDemand{capacity_bytes:self.sel.as_ref().ok_or_else(invalid)?.col_bytes(),..fixed(2*size_of::<usize>())},
            selection::SOLVE_FROM..=selection::SOLVE_TO=>fixed(2*size_of::<usize>()),
            68=>RetirementDemand{capacity_bytes:self.sel.as_ref().ok_or_else(invalid)?.diff_bytes(),..fixed(size_of::<Puzzle3dDiff>())},
            71=>{let (kind,at)=self.sel.as_ref().ok_or_else(invalid)?.diff_item();nested(self.t[CSET].demand(selection::id_source(b,kind,at),inner,max.saturating_sub(1))?,1)?},
            72=>{let (kind,_)=self.sel.as_ref().ok_or_else(invalid)?.diff_item();nested(self.t[CSET].exchange_demand()?,selection::Sel::diff_row_bytes(kind))?},
            73=>{let f=&self.t[CSET];if f.close_started(){f.close_demand(body)?}else{f.begin_close_demand()}},
            41=>{let cs=sp.cascade.ok_or_else(invalid)?;nested(self.t[CSET].demand((cs.id)(b,self.cur),inner,max.saturating_sub(1))?,1)?},
            42=>{let cs=sp.cascade.ok_or_else(invalid)?;nested(self.t[CSET].exchange_demand()?,cs.removal_bytes)?},
            43=>{let f=&self.t[CSET];if f.close_started(){f.close_demand(body)?}else{f.begin_close_demand()}},
            20=>{let at=self.at.ok_or_else(invalid)?;nested(fr!(self,sp.dfills.get(self.k).ok_or_else(invalid)?;p,st=>p.demand((st.source)(m,b,at),inner,max.saturating_sub(1))?),1)?},
            21=>nested(fr!(self,sp.dfills.get(self.k).ok_or_else(invalid)?;p,st=>{let _=st;p.exchange_demand()?}),sp.row_bytes)?,
            9=>RetirementDemand{capacity_bytes:self.plan_for(sp,m.get()).len()*size_of::<MutationMessage>(),..fixed(size_of::<Vec<MutationMessage>>())},
            10=>RetainedDiagnosticPreparation::<0>::start_demand(),
            11=>{let ctx=self.ctx(sp,self.plan.current().ok_or_else(invalid)?,m.get());diag_ref!(self,|d|d.target_demand(ctx.slots(m.get()),body,max)?)},
            12=>RetainedDiagnosticPreparation::<0>::take_into_demand(),
            13=>if self.dclosing{diag_ref!(self,|d|d.close_demand(body)?)}else{fixed(15*size_of::<bool>())},
            14=>{let (skip,view)=self.list_view(sp,self.plan.current().ok_or_else(invalid)?,m.get(),b.get())?;if skip{fixed(size_of::<usize>())}else{self.list.as_ref().ok_or_else(invalid)?.demand(view,body,max)?}},
            15=>RetainedDiagnosticPreparation::<0>::start_list_demand(),
            _=>return Err(invalid()),
        })
    }
    fn decision_work_demand(&self,m:Ref<'_,Puzzle3dMutation>,b:Ref<'_,Puzzle3dSnapshot>,body:usize,max:u64)->Result<u64,ValueError>{
        self.decision_demand(m,b,body,max)?;
        let sp=Self::spec(m.get())?;
        let inner=body.saturating_sub(1).max(CHILD_BODY_FLOOR);
        let child_max=max.saturating_sub(1);
        let work=match self.decision_phase{
            20=>{let at=self.at.ok_or_else(invalid)?;fr!(self,sp.dfills.get(self.k).ok_or_else(invalid)?;p,st=>p.advance_work_demand((st.source)(m,b,at),inner,child_max)?).checked_add(1)},
            21=>Some(2),
            41=>{let cs=sp.cascade.ok_or_else(invalid)?;self.t[CSET].advance_work_demand((cs.id)(b,self.cur),inner,child_max)?.checked_add(1)},
            42|72=>Some(2),
            43|73=>{let f=&self.t[CSET];Some(if f.close_started(){f.close_work_demand(body)?}else{f.begin_close_work_demand()})},
            71=>{let (kind,at)=self.sel.as_ref().ok_or_else(invalid)?.diff_item();self.t[CSET].advance_work_demand(selection::id_source(b,kind,at),inner,child_max)?.checked_add(1)},
            11=>{let ctx=self.ctx(sp,self.plan.current().ok_or_else(invalid)?,m.get());Some(diag_ref!(self,|d|d.advance_targets_work_demand(ctx.slots(m.get()),body,max)?))},
            12=>Some(diag_ref!(self,|d|d.take_work_demand()?)),
            13=>if self.dclosing{Some(diag_ref!(self,|d|d.close_work_demand(body)?))}else{Some(1)},
            14=>{let (skip,view)=self.list_view(sp,self.plan.current().ok_or_else(invalid)?,m.get(),b.get())?;if skip{Some(1)}else{Some(self.list.as_ref().ok_or_else(invalid)?.work_demand(view,body,max)?)}},
            _=>Some(1),
        };
        let work=work.ok_or_else(invalid)?;
        Ok(if work>0&&work<=max{work}else{0})
    }
    fn decide_reply<'r>(&mut self,m:Ref<'_,Puzzle3dMutation>,b:Ref<'_,Puzzle3dSnapshot>,body:usize,max:u64,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>,recover:bool)->Result<Done<'r>,ValueError>{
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
            let mut p=progress(d);
            match self.decision_phase{
                0=>{
                    work+=1;
                    if (sp.invalid)(m.get()){self.reason=Some("mutation.invariant");self.decision_phase=9}
                    else if matches!(sp.mode,Mode::Single){self.at=Some(0);self.decision_phase=2}
                    else if matches!(sp.mode,Mode::Selection(_)){self.at=Some(0);self.decision_phase=60}
                    else{self.decision_phase=1}
                },
                1=>{
                    work+=1;
                    let found=self.cursor<(sp.count)(b.get())&&(sp.is_at)(b.get(),self.cursor,m.get());
                    match sp.mode{
                        Mode::Target=>{
                            if self.cursor>=(sp.count)(b.get()){self.reason=Some("mutation.target-missing");self.decision_phase=9}
                            else if found{self.at=Some(self.cursor);self.decision_phase=2}
                            else{self.cursor+=1}
                        },
                        Mode::Fresh{fatal}=>{
                            if found{
                                self.at=Some((sp.place)(m.get(),b.get()));
                                if fatal{self.reason=Some("mutation.duplicate-id");self.at=None}else{*self.output=Some(Puzzle3dDiff::default());self.noop=true}
                                self.decision_phase=9;
                            }else if self.cursor>=(sp.count)(b.get()){self.at=Some((sp.place)(m.get(),b.get()));self.decision_phase=3}
                            else{self.cursor+=1}
                        },
                        Mode::Single|Mode::Selection(_)=>return Err(invalid().into()),
                    }
                },
                2=>{
                    work+=1;
                    let at=self.at.ok_or_else(invalid)?;
                    match (sp.check)(m.get(),b.get(),at){
                        Verdict::Same=>{*self.output=Some(Puzzle3dDiff::default());self.noop=true;self.decision_phase=9},
                        Verdict::Missing=>{self.reason=Some("mutation.target-missing");self.second=true;self.at=None;self.decision_phase=9},
                        Verdict::Go=>{self.scan=0;self.decision_phase=if sp.cascade.is_some(){30}else{3}},
                    }
                },
                3=>{
                    work+=1;
                    let at=self.at.ok_or_else(invalid)?;
                    *self.output=Some(Puzzle3dDiff::default());
                    let allocated=(sp.open)(self.output.as_mut().ok_or_else(invalid)?,m.get(),b.get(),at);
                    let Ok(capacity)=allocated else{return Err(ValueError::literal(ValueRefusalKind::AllocationFailed,"Puzzle3d diff row allocation refused").into())};
                    let extra=match sp.cascade.filter(|_|self.n>0){
                        Some(cs)=>match (cs.open)(self.output.as_mut().ok_or_else(invalid)?,self.n){Ok(bytes)=>bytes,Err(_)=>return Err(ValueError::literal(ValueRefusalKind::AllocationFailed,"Puzzle3d cascade row allocation refused").into())},
                        None=>0,
                    };
                    p.retained_capacity_bytes=capacity+extra;
                    if !p.fits(g){return Err(ValueError::literal(ValueRefusalKind::AllocationFailed,"Puzzle3d diff row allocation exceeds the grant").with_retained_progress(p).into())}
                    self.k=Fill::skip(sp.dfills,0,m.get(),b.get(),at);
                    if self.k==sp.dfills.len(){if self.diff_finish(sp,m.get()){return Ok(RetainedCloneStep::Complete(p))}}else{self.decision_phase=20}
                },
                30=>{
                    work+=1;
                    let at=self.at.ok_or_else(invalid)?;
                    let cs=sp.cascade.ok_or_else(invalid)?;
                    if let Some(a)=b.get().attractions.get(self.scan){
                        if (cs.touches)(m.get(),b.get(),at,a){self.n+=1}
                        self.scan+=1;
                    }
                    if self.scan>=b.get().attractions.len(){self.decision_phase=3}
                },
                40=>{
                    work+=1;
                    let at=self.at.ok_or_else(invalid)?;
                    let cs=sp.cascade.ok_or_else(invalid)?;
                    let a=b.get().attractions.get(self.scan).ok_or_else(invalid)?;
                    if (cs.touches)(m.get(),b.get(),at,a){self.cur=self.scan;self.decision_phase=41}
                    self.scan+=1;
                },
                41=>{
                    let cs=sp.cascade.ok_or_else(invalid)?;
                    let src=(cs.id)(b,self.cur);
                    let pp=&mut self.t[CSET];
                    let q=protocol::retained_routed!(self.flight,effect,recover,ADV,inner,child_max,None,work,|reply|
                        pp.advance_into(src,inner,child_max,&mut effect.nested(child(g,1)),reply),
                        pp.recover_advance_into(src,inner,child_max,&mut effect.nested(child(g,1)),reply)
                    ).map_err(RetirementPollExit::from)?.progress();
                    stalled(q,pp.value().is_some())?;
                    if pp.value().is_some(){self.decision_phase=42}
                    p=paid(q,1);work+=1;
                },
                42=>{
                    let cs=sp.cascade.ok_or_else(invalid)?;
                    let mut v=None;
                    let q=native_child(effect,&mut work,|e,r|self.t[CSET].take_into(&mut v,&mut e.nested(child(g,cs.removal_bytes)),r))??.progress();
                    (cs.put_diff)(self.output.as_mut().ok_or_else(invalid)?,self.cur,v.ok_or_else(invalid)?);
                    p=paid(q,cs.removal_bytes);work+=1;
                    self.picked+=1;
                    if self.picked>=self.n{if self.finish(sp,m.get()){return Ok(RetainedCloneStep::Complete(p))}}else{self.decision_phase=43}
                },
                43=>{
                    let step=field_close(&mut self.t[CSET],&mut self.flight,CT,None,body,effect,recover,&mut work)?;
                    p=step.progress();
                    if self.t[CSET].terminal_is_empty(){self.t[CSET]=Default::default();self.decision_phase=40}
                },
                60=>{
                    work+=1;
                    let l=Self::leaf(sp)?;
                    let mut scratch=selection::Sel::default();
                    let allocated=scratch.alloc(l,m.get(),b.get());
                    p.retained_capacity_bytes=scratch.held();
                    self.sel=Some(scratch);
                    if allocated.is_err()||!p.fits(g){return Err(ValueError::literal(ValueRefusalKind::AllocationFailed,"Puzzle3d selection scratch allocation refused").with_retained_progress(p).into())}
                    self.decision_phase=selection::SOLVE_FROM;
                },
                selection::COLALLOC=>{
                    work+=1;
                    let s=self.sel.as_mut().ok_or_else(invalid)?;
                    let allocated=s.alloc_cols(b.get().objects.len());
                    p.retained_capacity_bytes=s.col_bytes();
                    if allocated.is_err()||!p.fits(g){return Err(ValueError::literal(ValueRefusalKind::AllocationFailed,"Puzzle3d selection index allocation refused").with_retained_progress(p).into())}
                    self.decision_phase=s.col_start();
                },
                selection::SOLVE_FROM..=selection::SOLVE_TO=>{
                    work+=1;
                    let l=Self::leaf(sp)?;
                    let s=self.sel.as_mut().ok_or_else(invalid)?;
                    let next=s.solve(self.decision_phase,l,m.get(),b.get());
                    match next{
                        selection::Next::Go(phase)=>self.decision_phase=phase,
                        selection::Next::Refuse(reason)=>{self.reason=Some(reason);self.at=None;self.decision_phase=9},
                        selection::Next::Same=>{*self.output=Some(Puzzle3dDiff::default());self.noop=true;self.decision_phase=9},
                    }
                },
                68=>{
                    work+=1;
                    *self.output=Some(Puzzle3dDiff::default());
                    let s=self.sel.as_mut().ok_or_else(invalid)?;
                    let allocated=s.open_diff(self.output.as_mut().ok_or_else(invalid)?);
                    let Ok(capacity)=allocated else{return Err(ValueError::literal(ValueRefusalKind::AllocationFailed,"Puzzle3d selection row allocation refused").into())};
                    p.retained_capacity_bytes=capacity;
                    if !p.fits(g){return Err(ValueError::literal(ValueRefusalKind::AllocationFailed,"Puzzle3d selection row allocation exceeds the grant").with_retained_progress(p).into())}
                    s.done=0;
                    self.decision_phase=selection::CLONE;
                },
                71=>{
                    let (kind,at)=self.sel.as_ref().ok_or_else(invalid)?.diff_item();
                    let src=selection::id_source(b,kind,at);
                    let pp=&mut self.t[CSET];
                    let q=protocol::retained_routed!(self.flight,effect,recover,ADV,inner,child_max,None,work,|reply|
                        pp.advance_into(src,inner,child_max,&mut effect.nested(child(g,1)),reply),
                        pp.recover_advance_into(src,inner,child_max,&mut effect.nested(child(g,1)),reply)
                    ).map_err(RetirementPollExit::from)?.progress();
                    stalled(q,pp.value().is_some())?;
                    if pp.value().is_some(){self.decision_phase=selection::TAKE}
                    p=paid(q,1);work+=1;
                },
                72=>{
                    let l=Self::leaf(sp)?;
                    let (kind,_)=self.sel.as_ref().ok_or_else(invalid)?.diff_item();
                    let rb=selection::Sel::diff_row_bytes(kind);
                    let mut v=None;
                    let q=native_child(effect,&mut work,|e,r|self.t[CSET].take_into(&mut v,&mut e.nested(child(g,rb)),r))??.progress();
                    let s=self.sel.as_mut().ok_or_else(invalid)?;
                    s.put_diff(self.output.as_mut().ok_or_else(invalid)?,l,m.get(),b.get(),v.ok_or_else(invalid)?);
                    p=paid(q,rb);work+=1;
                    let all=s.done>=s.total();
                    if all{if self.finish(sp,m.get()){return Ok(RetainedCloneStep::Complete(p))}}else{self.decision_phase=selection::SETTLE}
                },
                73=>{
                    let step=field_close(&mut self.t[CSET],&mut self.flight,CT,None,body,effect,recover,&mut work)?;
                    p=step.progress();
                    if self.t[CSET].terminal_is_empty(){self.t[CSET]=Default::default();self.decision_phase=selection::CLONE}
                },
                20=>{
                    let at=self.at.ok_or_else(invalid)?;
                    let q=fm!(self,sp.dfills.get(self.k).ok_or_else(invalid)?;pp,st=>{
                        let src=(st.source)(m,b,at);
                        let q=protocol::retained_routed!(self.flight,effect,recover,ADV,inner,child_max,None,work,|reply|
                            pp.advance_into(src,inner,child_max,&mut effect.nested(child(g,1)),reply),
                            pp.recover_advance_into(src,inner,child_max,&mut effect.nested(child(g,1)),reply)
                        ).map_err(RetirementPollExit::from)?.progress();
                        stalled(q,pp.value().is_some())?;
                        if pp.value().is_some(){self.decision_phase=21}
                        q
                    });
                    p=paid(q,1);work+=1;
                },
                21=>{
                    let at=self.at.ok_or_else(invalid)?;
                    let q=fm!(self,sp.dfills.get(self.k).ok_or_else(invalid)?;pp,st=>{
                        let mut v=None;
                        let q=native_child(effect,&mut work,|e,r|pp.take_into(&mut v,&mut e.nested(child(g,sp.row_bytes)),r))??.progress();
                        (st.put)(self.output.as_mut().ok_or_else(invalid)?,m.get(),b.get(),at,v.ok_or_else(invalid)?);
                        q
                    });
                    p=paid(q,sp.row_bytes);work+=1;
                    self.k=Fill::skip(sp.dfills,self.k+1,m.get(),b.get(),at);
                    if self.k==sp.dfills.len(){if self.diff_finish(sp,m.get()){return Ok(RetainedCloneStep::Complete(p))}}else{self.decision_phase=20}
                },
                9=>{
                    work+=1;
                    let plan=self.plan_for(sp,m.get());
                    self.plan=plan;
                    let mut rows=Vec::new();
                    let reserved=rows.try_reserve_exact(plan.len());
                    p.retained_capacity_bytes=rows.capacity()*size_of::<MutationMessage>();
                    *self.messages=Some(rows);
                    if reserved.is_err()||!p.fits(g){return Err(ValueError::literal(ValueRefusalKind::AllocationFailed,"Puzzle3d message list allocation refused").with_retained_progress(p).into())}
                    self.begin_message(sp,m.get())?;
                },
                10=>{
                    work+=1;
                    let msg=self.row_msg(sp)?;
                    p=diag!(self,|d|d.start(msg.spec,g))?;
                    self.decision_phase=11;
                },
                14=>{
                    let kind=self.plan.current().ok_or_else(invalid)?;
                    let (skip,view)=self.list_view(sp,kind,m.get(),b.get())?;
                    if skip{work+=1;self.lscan+=1}
                    else{
                        let list=self.list.as_mut().ok_or_else(invalid)?;
                        let before=list.len();
                        let s=protocol::retained_routed!(self.flight,effect,recover,DIAG,body,max,None,work,|reply|
                            list.advance_into(view,body,max,effect,reply),
                            list.recover_advance_into(view,body,max,effect,reply)
                        ).map_err(RetirementPollExit::from)?;
                        p=s.progress();
                        if list.len()>before{self.lscan+=1}
                        if list.is_done(){self.decision_phase=15}
                    }
                },
                15=>{
                    work+=1;
                    let kind=self.plan.current().ok_or_else(invalid)?;
                    let (spec,total)=self.list_spec(sp,kind,m.get())?;
                    let list=self.list.as_mut().ok_or_else(invalid)?;
                    p=diag!(self,|d|d.start_list(spec,total,list,g))?;
                    self.decision_phase=11;
                },
                11=>{
                    let kind=self.plan.current().ok_or_else(invalid)?;
                    let ctx=self.ctx(sp,kind,m.get());
                    let s=diag!(self,|d|protocol::retained_routed!(self.flight,effect,recover,DIAG,body,max,None,work,|reply|
                        d.advance_targets_into(ctx.slots(m.get()),body,max,effect,reply),
                        d.recover_advance_targets_into(ctx.slots(m.get()),body,max,effect,reply)
                    ).map_err(RetirementPollExit::from)?);
                    p=s.progress();
                    if matches!(s,RetainedCloneStep::Complete(_)){self.decision_phase=12}
                },
                12=>{
                    let turn=diag!(self,|d|d.take_into(self.messages.as_mut().ok_or_else(invalid)?,g));
                    work+=turn.work;
                    p=turn.result.map_err(RetirementPollExit::from)?.ok_or_else(invalid)?;
                    self.dclosing=false;
                    self.decision_phase=13;
                },
                13=>{
                    if !self.dclosing{work+=1;diag!(self,|d|d.begin_close());self.dclosing=true}
                    else{
                        let s=diag!(self,|d|protocol::retained_routed!(self.flight,effect,recover,DIAG,body,max,None,work,|reply|
                            d.close_into(body,effect,reply),
                            d.recover_close_into(body,effect,reply)
                        ).map_err(RetirementPollExit::from)?);
                        p=s.progress();
                        if diag_ref!(self,|d|d.terminal_is_empty())&&self.end_message(sp,m.get())?{return Ok(RetainedCloneStep::Complete(p))}
                    }
                },
                _=>return Err(invalid().into()),
            }
            Ok(RetainedCloneStep::Progress(p))
        })();
        record_extent(effect,&result);
        conclude(effect,start,result,work,|step|step.progress(),reply)
    }
    fn take_decision(&mut self)->RetainedMutationDecision<Puzzle3dDiff>{
        let messages=self.messages.take().unwrap_or_default();
        match self.reason{
            Some(_)=>RetainedMutationDecision::Refused(messages),
            None=>RetainedMutationDecision::Admitted(self.output.take().expect("funded Puzzle3d decision"),messages),
        }
    }
    fn inverse_demand(&self,m:Ref<'_,Puzzle3dMutation>,b:Ref<'_,Puzzle3dSnapshot>,d:Ref<'_,Puzzle3dDiff>,body:usize,max:u64)->Result<RetirementDemand,ValueError>{
        if self.closing||self.inverse_done{return Err(invalid())}
        let sp=Self::spec(m.get())?;
        let inner=body.saturating_sub(1).max(CHILD_BODY_FLOOR);
        Ok(match self.inverse_phase{
            0=>RetirementDemand{capacity_bytes:if self.at.is_some()&&d.get()!=&Puzzle3dDiff::default(){(sp.ireserve+if sp.cascade.is_some(){self.n}else{0}+self.sel.as_ref().map_or(0,|s|s.irows))*size_of::<Puzzle3dMutation>()}else{0},..fixed(2*size_of::<Puzzle3dMutation>())},
            50=>fixed(2*size_of::<usize>()),
            80=>fixed(2*size_of::<usize>()),
            81=>{let (kind,at)=self.sel.as_ref().ok_or_else(invalid)?.item;nested(self.t[CSET].demand(selection::id_source(b,kind,at),inner,max.saturating_sub(1))?,1)?},
            82=>nested(self.t[CSET].exchange_demand()?,size_of::<Puzzle3dMutation>())?,
            83=>{let f=&self.t[CSET];if f.close_started(){f.close_demand(body)?}else{f.begin_close_demand()}},
            51=>{let cs=sp.cascade.ok_or_else(invalid)?;nested(self.ra[0].demand((cs.row)(b,self.cur),inner,max.saturating_sub(1))?,1)?},
            52=>nested(self.ra[0].exchange_demand()?,size_of::<Puzzle3dMutation>())?,
            53=>{let f=&self.ra[0];if f.close_started(){f.close_demand(body)?}else{f.begin_close_demand()}},
            20=>{let at=self.at.ok_or_else(invalid)?;nested(fr!(self,sp.ifills.get(self.k).ok_or_else(invalid)?;p,st=>p.demand((st.source)(m,b,at),inner,max.saturating_sub(1))?),1)?},
            21=>nested(fr!(self,sp.ifills.get(self.k).ok_or_else(invalid)?;p,st=>{let _=st;p.exchange_demand()?}),size_of::<Puzzle3dMutation>())?,
            _=>return Err(invalid()),
        })
    }
    fn inverse_work_demand(&self,m:Ref<'_,Puzzle3dMutation>,b:Ref<'_,Puzzle3dSnapshot>,diff:Ref<'_,Puzzle3dDiff>,body:usize,max:u64)->Result<u64,ValueError>{
        self.inverse_demand(m,b,diff,body,max)?;
        let sp=Self::spec(m.get())?;
        let inner=body.saturating_sub(1).max(CHILD_BODY_FLOOR);
        let work=match self.inverse_phase{
            20=>{let at=self.at.ok_or_else(invalid)?;fr!(self,sp.ifills.get(self.k).ok_or_else(invalid)?;p,st=>p.advance_work_demand((st.source)(m,b,at),inner,max.saturating_sub(1))?).checked_add(1)},
            21|52|82=>Some(2),
            83=>{let f=&self.t[CSET];Some(if f.close_started(){f.close_work_demand(body)?}else{f.begin_close_work_demand()})},
            81=>{let (kind,at)=self.sel.as_ref().ok_or_else(invalid)?.item;self.t[CSET].advance_work_demand(selection::id_source(b,kind,at),inner,max.saturating_sub(1))?.checked_add(1)},
            51=>{let cs=sp.cascade.ok_or_else(invalid)?;self.ra[0].advance_work_demand((cs.row)(b,self.cur),inner,max.saturating_sub(1))?.checked_add(1)},
            53=>{let f=&self.ra[0];Some(if f.close_started(){f.close_work_demand(body)?}else{f.begin_close_work_demand()})},
            _=>Some(1),
        }.ok_or_else(invalid)?;
        Ok(if work<=max{work}else{0})
    }
    fn inverse_reply<'r>(&mut self,m:Ref<'_,Puzzle3dMutation>,b:Ref<'_,Puzzle3dSnapshot>,diff:Ref<'_,Puzzle3dDiff>,body:usize,max:u64,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>,recover:bool)->Result<Done<'r>,ValueError>{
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
                    self.k=0;
                    let Some(at)=self.at.filter(|_|diff.get()!=&Puzzle3dDiff::default()) else{self.inverse_done=true;return Ok(RetainedCloneStep::Complete(p))};
                    let rows=self.rows.as_mut().ok_or_else(invalid)?;
                    let allocated=rows.try_reserve_exact(sp.ireserve+if sp.cascade.is_some(){self.n}else{0}+self.sel.as_ref().map_or(0,|s|s.irows));
                    p.retained_capacity_bytes=rows.capacity()*size_of::<Puzzle3dMutation>();
                    if allocated.is_err()||!p.fits(g){return Err(ValueError::literal(ValueRefusalKind::AllocationFailed,"Puzzle3d inverse row allocation refused").with_retained_progress(p).into())}
                    (sp.skeleton)(m.get(),b.get(),at,rows);
                    self.picked=0;
                    self.scan=b.get().attractions.len();
                    if let Some(s)=self.sel.as_mut(){s.begin_inverse();self.inverse_phase=if self.t[CSET].terminal_is_empty(){selection::IFIND}else{selection::ISETTLE}}
                    else if sp.cascade.is_some()&&self.n>0{self.inverse_phase=50}else if self.inverse_fills(sp,m.get(),b.get(),at){return Ok(RetainedCloneStep::Complete(p))}
                },
                50=>{
                    work+=1;
                    let at=self.at.ok_or_else(invalid)?;
                    let cs=sp.cascade.ok_or_else(invalid)?;
                    self.scan=self.scan.checked_sub(1).ok_or_else(invalid)?;
                    let a=b.get().attractions.get(self.scan).ok_or_else(invalid)?;
                    if (cs.touches)(m.get(),b.get(),at,a){self.cur=self.scan;self.inverse_phase=51}
                },
                51=>{
                    let cs=sp.cascade.ok_or_else(invalid)?;
                    let src=(cs.row)(b,self.cur);
                    let pp=&mut self.ra[0];
                    let q=protocol::retained_routed!(self.flight,effect,recover,ADV,inner,child_max,None,work,|reply|
                        pp.advance_into(src,inner,child_max,&mut effect.nested(child(g,1)),reply),
                        pp.recover_advance_into(src,inner,child_max,&mut effect.nested(child(g,1)),reply)
                    ).map_err(RetirementPollExit::from)?.progress();
                    stalled(q,pp.value().is_some())?;
                    if pp.value().is_some(){self.inverse_phase=52}
                    p=paid(q,1);work+=1;
                },
                52=>{
                    let at=self.at.ok_or_else(invalid)?;
                    let cs=sp.cascade.ok_or_else(invalid)?;
                    let mut v=None;
                    let q=native_child(effect,&mut work,|e,r|self.ra[0].take_into(&mut v,&mut e.nested(child(g,size_of::<Puzzle3dMutation>())),r))??.progress();
                    (cs.put_inverse)(self.rows.as_mut().ok_or_else(invalid)?,v.ok_or_else(invalid)?,self.cur);
                    p=paid(q,size_of::<Puzzle3dMutation>());work+=1;
                    self.picked+=1;
                    if self.picked>=self.n{if self.inverse_fills(sp,m.get(),b.get(),at){return Ok(RetainedCloneStep::Complete(p))}}else{self.inverse_phase=53}
                },
                53=>{
                    let step=field_close(&mut self.ra[0],&mut self.flight,CRA,None,body,effect,recover,&mut work)?;
                    p=step.progress();
                    if self.ra[0].terminal_is_empty(){self.ra[0]=Default::default();self.inverse_phase=50}
                },
                80=>{
                    work+=1;
                    let s=self.sel.as_mut().ok_or_else(invalid)?;
                    if s.ifind(b.get()).ok_or_else(invalid)?{self.inverse_phase=selection::ICLONE}
                },
                81=>{
                    let (kind,at)=self.sel.as_ref().ok_or_else(invalid)?.item;
                    let src=selection::id_source(b,kind,at);
                    let pp=&mut self.t[CSET];
                    let q=protocol::retained_routed!(self.flight,effect,recover,ADV,inner,child_max,None,work,|reply|
                        pp.advance_into(src,inner,child_max,&mut effect.nested(child(g,1)),reply),
                        pp.recover_advance_into(src,inner,child_max,&mut effect.nested(child(g,1)),reply)
                    ).map_err(RetirementPollExit::from)?.progress();
                    stalled(q,pp.value().is_some())?;
                    if pp.value().is_some(){self.inverse_phase=selection::ITAKE}
                    p=paid(q,1);work+=1;
                },
                82=>{
                    let l=Self::leaf(sp)?;
                    let mut v=None;
                    let q=native_child(effect,&mut work,|e,r|self.t[CSET].take_into(&mut v,&mut e.nested(child(g,size_of::<Puzzle3dMutation>())),r))??.progress();
                    let s=self.sel.as_mut().ok_or_else(invalid)?;
                    let last=s.put_inverse(self.rows.as_mut().ok_or_else(invalid)?,l,b.get(),v.ok_or_else(invalid)?);
                    p=paid(q,size_of::<Puzzle3dMutation>());work+=1;
                    if last{self.inverse_done=true;return Ok(RetainedCloneStep::Complete(p))}
                    self.inverse_phase=selection::ISETTLE;
                },
                83=>{
                    let step=field_close(&mut self.t[CSET],&mut self.flight,CT,None,body,effect,recover,&mut work)?;
                    p=step.progress();
                    if self.t[CSET].terminal_is_empty(){self.t[CSET]=Default::default();self.inverse_phase=selection::IFIND}
                },
                20=>{
                    let at=self.at.ok_or_else(invalid)?;
                    let q=fm!(self,sp.ifills.get(self.k).ok_or_else(invalid)?;pp,st=>{
                        let src=(st.source)(m,b,at);
                        let q=protocol::retained_routed!(self.flight,effect,recover,ADV,inner,child_max,None,work,|reply|
                            pp.advance_into(src,inner,child_max,&mut effect.nested(child(g,1)),reply),
                            pp.recover_advance_into(src,inner,child_max,&mut effect.nested(child(g,1)),reply)
                        ).map_err(RetirementPollExit::from)?.progress();
                        stalled(q,pp.value().is_some())?;
                        if pp.value().is_some(){self.inverse_phase=21}
                        q
                    });
                    p=paid(q,1);work+=1;
                },
                21=>{
                    let at=self.at.ok_or_else(invalid)?;
                    let q=fm!(self,sp.ifills.get(self.k).ok_or_else(invalid)?;pp,st=>{
                        let mut v=None;
                        let q=native_child(effect,&mut work,|e,r|pp.take_into(&mut v,&mut e.nested(child(g,size_of::<Puzzle3dMutation>())),r))??.progress();
                        (st.put)(self.rows.as_mut().ok_or_else(invalid)?,m.get(),b.get(),at,v.ok_or_else(invalid)?);
                        q
                    });
                    p=paid(q,size_of::<Puzzle3dMutation>());work+=1;
                    self.k=Fill::skip(sp.ifills,self.k+1,m.get(),b.get(),at);
                    if self.k==sp.ifills.len(){self.inverse_done=true;return Ok(RetainedCloneStep::Complete(p))}
                    self.inverse_phase=20;
                },
                _=>return Err(invalid().into()),
            }
            Ok(RetainedCloneStep::Progress(p))
        })();
        record_extent(effect,&result);
        conclude(effect,start,result,work,|step|step.progress(),reply)
    }
    fn take_inverse(&mut self)->Vec<Puzzle3dMutation>{self.rows.take().expect("funded Puzzle3d inverse")}
    fn begin_close(&mut self){self.closing=true;self.diagnostic.begin_close();self.d1.begin_close();self.d2.begin_close();if let Some(l)=self.list.as_mut(){l.begin_close()}}
    fn close_started(&self)->bool{self.closing}
    fn begin_close_demand(&self)->RetirementDemand{if self.closing{Default::default()}else{fixed(15*size_of::<bool>())}}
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
    fn close_demand(&self,c:RetainedMutationCloseContext<'_,Puzzle3dMutation>,body:usize)->Result<RetirementDemand,ValueError>{
        if let Some(k)=self.diag_active(){return match k{0=>self.diagnostic.close_demand(body),1=>self.d1.close_demand(body),2=>self.d2.close_demand(body),_=>self.list.as_ref().ok_or_else(invalid)?.close_demand(body)}}
        if let Some(l)=self.ledger.as_ref(){return semio_framework_value::ErasedSnapshotRetirement::next_demand(l,body)}
        if self.messages.is_some(){return Ok(fixed(size_of::<MutationMessageLedgerRetirement>()+2*size_of::<Vec<MutationMessage>>()))}
        macro_rules! slot{($a:expr,$r:expr)=>{if let Some(f)=$a.iter().find(|f|!f.terminal_is_empty()){return if f.close_started(){f.close_demand(body)}else{Ok(f.begin_close_demand())}}}}
        each_slot!(self,slot);
        if let Some(s)=self.sel.as_ref(){return Ok(RetirementDemand{release_bytes:s.held(),..fixed(size_of::<usize>())})}
        if !self.retirement.is_empty()||self.output.is_some(){return self.retirement.next_owner_demands::<Puzzle3dDiff>(self.output.is_some(),&None,body)}
        if let Some(r)=self.row_close.as_ref(){return if r.terminal_is_empty(){Ok(fixed(2*size_of::<Option<FactoryVectorRetirement<Puzzle3dMutation>>>()))}else{r.demands(c.mutations,body)}}
        if self.rows.is_some(){return Ok(FactoryVectorRetirement::<Puzzle3dMutation>::constructor_demand())}
        Ok(Default::default())
    }
    fn close_work_demand(&self,c:RetainedMutationCloseContext<'_,Puzzle3dMutation>,body:usize)->Result<u64,ValueError>{
        if let Some(k)=self.diag_active(){return match k{0=>self.diagnostic.close_work_demand(body),1=>self.d1.close_work_demand(body),2=>self.d2.close_work_demand(body),_=>self.list.as_ref().ok_or_else(invalid)?.close_work_demand(body)}}
        if let Some(ledger)=self.ledger.as_ref(){return semio_framework_value::ErasedSnapshotRetirement::next_computational_work(ledger,body)}
        if self.messages.is_some(){return Ok(1)}
        macro_rules! slot{($a:expr,$r:expr)=>{if let Some(f)=$a.iter().find(|f|!f.terminal_is_empty()){return if f.close_started(){f.close_work_demand(body)}else{Ok(f.begin_close_work_demand())}}}}
        each_slot!(self,slot);
        if self.sel.is_some(){return Ok(1)}
        if !self.retirement.is_empty()||self.output.is_some(){return self.retirement.next_owner_work::<Puzzle3dDiff>(self.output.is_some(),&None,body)}
        if let Some(rows)=self.row_close.as_ref(){return if rows.terminal_is_empty(){Ok(1)}else{rows.close_work_demand(c.mutations,body)}}
        Ok(u64::from(self.rows.is_some()))
    }
    fn requires_original_birth(&self)->bool{
        if !self.flight.idle(){return false}
        if let Some(k)=self.diag_active(){return match k{0=>self.diagnostic.requires_original_birth(),1=>self.d1.requires_original_birth(),2=>self.d2.requires_original_birth(),_=>self.list.as_ref().is_some_and(|l|l.requires_original_birth())}}
        if self.ledger.is_some()||self.messages.is_some(){return false}
        macro_rules! slot{($a:expr,$r:expr)=>{if let Some(f)=$a.iter().find(|f|!f.terminal_is_empty()){return f.close_started()&&f.requires_original_birth()}}}
        each_slot!(self,slot);
        if !self.retirement.is_empty(){return self.retirement.requires_original_birth()}
        self.output.is_none()&&self.row_close.as_ref().is_some_and(FactoryVectorRetirement::requires_original_birth)
    }
    fn requires_original_control(&self)->bool{
        if let Some(loaned)=self.flight.loaned(){return loaned}
        if let Some(k)=self.diag_active(){return match k{0=>self.diagnostic.requires_original_control(),1=>self.d1.requires_original_control(),2=>self.d2.requires_original_control(),_=>self.list.as_ref().is_some_and(|l|l.requires_original_control())}}
        if self.ledger.is_some()||self.messages.is_some(){return false}
        macro_rules! slot{($a:expr,$r:expr)=>{if let Some(f)=$a.iter().find(|f|!f.terminal_is_empty()){return f.close_started()&&f.requires_original_control()}}}
        each_slot!(self,slot);
        if !self.retirement.is_empty(){return self.retirement.requires_original_control()}
        self.output.is_none()&&self.row_close.as_ref().is_some_and(FactoryVectorRetirement::requires_original_control)
    }
    fn close_original_birth_step(&mut self,original:&mut OriginalRetirementCloseLoan<'_>,grant:RetainedCloneGrant)->OriginalRetirementPoll{
        if let Some(k)=self.diag_active(){return match k{0=>self.diagnostic.close_original_birth_step(original,grant),1=>self.d1.close_original_birth_step(original,grant),2=>self.d2.close_original_birth_step(original,grant),_=>self.list.as_mut().expect("diagnostic list").close_original_birth_step(original,grant)}}
        macro_rules! slot{($a:expr,$r:expr)=>{if let Some(f)=$a.iter_mut().find(|f|!f.terminal_is_empty()){return f.close_original_birth_step(original,grant)}}}
        each_slot!(self,slot);
        if !self.retirement.is_empty(){return self.retirement.step_original_birth(original,grant)}
        self.row_close.as_mut().expect("selected original Puzzle3d inverse rows").close_original_birth_step(original,grant)
    }
    fn close_reply<'r>(&mut self,c:RetainedMutationCloseContext<'_,Puzzle3dMutation>,mut original:Option<&mut OriginalRetirementCloseLoan<'_>>,body:usize,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>,recover:bool)->Result<Done<'r>,ValueError>{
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
            macro_rules! close_diag{($d:expr)=>{{

                if recover{if self.flight.resume(effect,body,0,original.as_deref_mut())?!=CDIAG{return Err(invalid().into())}}else{self.flight.start(effect,CDIAG,body,0,original.as_deref_mut())?;}
                let before=effect.performed_work();
                let mut stored=None;
                let reply=semio_framework_value::retained_clone::OriginalEffectReply::borrow(&mut stored)?;
                drop(match (recover,original){
                    (false,None)=>$d.close_into(body,effect,reply),
                    (true,None)=>$d.recover_close_into(body,effect,reply),
                    (false,Some(loan))=>$d.close_original_into(loan,body,effect,reply),
                    (true,Some(loan))=>$d.recover_close_original_into(loan,body,effect,reply),
                }?);
                work+=effect.performed_work().saturating_sub(before);
                self.flight.settle(&mut stored).ok_or(RetirementPollExit::Pending(0))?.map_err(RetirementPollExit::from)?
            }}}
            let step=if let Some(k)=self.diag_active(){
                match k{0=>close_diag!(self.diagnostic),1=>close_diag!(self.d1),2=>close_diag!(self.d2),_=>close_diag!(self.list.as_mut().ok_or_else(invalid)?)}
            }else if let Some(ledger)=self.ledger.as_mut(){
                let step=ledger.close_step(g)?;
                work+=u128::from(ledger.last_turn_work());
                if ledger.terminal_is_empty(){self.ledger.take();}
                step
            }else if let Some(rows)=self.messages.take(){
                *self.ledger=Some(MutationMessageLedgerRetirement::new(String::new(),rows));
                work+=1;
                RetainedCloneStep::Progress(progress(d))
            }else if let Some(f)=self.t.iter_mut().find(|f|!f.terminal_is_empty()){field_close(f,&mut self.flight,CT,original,body,effect,recover,&mut work)?
            }else if let Some(f)=self.o.iter_mut().find(|f|!f.terminal_is_empty()){field_close(f,&mut self.flight,CO,original,body,effect,recover,&mut work)?
            }else if let Some(f)=self.s.iter_mut().find(|f|!f.terminal_is_empty()){field_close(f,&mut self.flight,CS,original,body,effect,recover,&mut work)?
            }else if let Some(f)=self.c.iter_mut().find(|f|!f.terminal_is_empty()){field_close(f,&mut self.flight,CC,original,body,effect,recover,&mut work)?
            }else if let Some(f)=self.ob.iter_mut().find(|f|!f.terminal_is_empty()){field_close(f,&mut self.flight,COB,original,body,effect,recover,&mut work)?
            }else if let Some(f)=self.vo.iter_mut().find(|f|!f.terminal_is_empty()){field_close(f,&mut self.flight,CVO,original,body,effect,recover,&mut work)?
            }else if let Some(f)=self.rf.iter_mut().find(|f|!f.terminal_is_empty()){field_close(f,&mut self.flight,CRF,original,body,effect,recover,&mut work)?
            }else if let Some(f)=self.vx.iter_mut().find(|f|!f.terminal_is_empty()){field_close(f,&mut self.flight,CVX,original,body,effect,recover,&mut work)?
            }else if let Some(f)=self.ra.iter_mut().find(|f|!f.terminal_is_empty()){field_close(f,&mut self.flight,CRA,original,body,effect,recover,&mut work)?
            }else if let Some(s)=self.sel.take(){
                work+=1;
                let mut q=progress(d);
                q.released_bytes=s.held();
                drop(s);
                RetainedCloneStep::Progress(q)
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
        self.closing&&self.diagnostic.terminal_is_empty()&&self.d1.terminal_is_empty()&&self.d2.terminal_is_empty()&&self.list.as_ref().is_none_or(|l|l.terminal_is_empty())&&self.messages.is_none()&&self.ledger.is_none()&&self.t.iter().all(|f|f.terminal_is_empty())&&self.o.iter().all(|f|f.terminal_is_empty())&&self.s.iter().all(|f|f.terminal_is_empty())&&self.c.iter().all(|f|f.terminal_is_empty())&&self.ob.iter().all(|f|f.terminal_is_empty())&&self.vo.iter().all(|f|f.terminal_is_empty())&&self.rf.iter().all(|f|f.terminal_is_empty())&&self.vx.iter().all(|f|f.terminal_is_empty())&&self.ra.iter().all(|f|f.terminal_is_empty())&&self.sel.is_none()&&self.output.is_none()&&self.rows.is_none()&&self.row_close.is_none()&&self.retirement.is_empty()
    }
}

impl Drop for Puzzle3dMutationPreparation{fn drop(&mut self){assert!(std::thread::panicking()||self.terminal_is_empty(),"Puzzle3d retained mutation requires exact issuer closure");}}
