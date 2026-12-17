//! 🧳️ Funded retained decision and inverse of the Puzzle2d mutations: diff rows and inverse rows are built stepwise under the caller's grant.
use crate::standards::v1::subsets::any::schema::diff::Puzzle2dDiff;
use crate::standards::v1::subsets::any::schema::mutations::Puzzle2dMutation;
use crate::standards::v1::subsets::any::schema::records::{Puzzle2dEdge,Puzzle2dNode,Puzzle2dTargetRegion,Puzzle2dHandle,Puzzle2dKindCatalogs};
use crate::Puzzle2dSnapshot;
use semio_framework_value::paged::PagedUtf8;
use semio_framework_diagnostic::Severity;
use protocol::{RetainedMutation,RetainedMutationPreparation,RetainedMutationDecision,RetainedMutationCloseContext,RetainedDiagnosticPreparation,RetainedDiagnosticSpec,RetainedDiagnosticPart,RetainedDiagnosticTarget,RetainedDiagnosticList,RetainedFieldPreparation,MutationMessage,MutationMessageLedgerRetirement};
use semio_framework_value::{RetirementDemand,ValueError,ValueRefusalKind,retained_clone::{RetainedCloneRef,RetainedCloneGrant,RetainedCloneProgress,RetainedCloneStep,RetainedCloneClose,retained_clone_grant_admits}};
use semio_framework_value::factory::vector::FactoryVectorRetirement;
use semio_framework_value::{OriginalRetirementCloseLoan,OriginalRetirementPoll,RetainedAllocationEffect,RetainedWorkOutcome,RetirementPollExit};
use protocol::{RetainedDone as Done,RetainedFlight as Flight,RetainedReply as Reply,retained_conclude as conclude,retained_native_child as native_child};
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

pub(crate) type Text=PagedUtf8<{usize::MAX}>;
pub(crate) type OptText=Option<Text>;
pub(crate) type OptCat=Option<Puzzle2dKindCatalogs>;
pub(crate) type Ref<'a,T>=RetainedCloneRef<'a,T>;
pub(crate) type Inverse=Vec<Puzzle2dMutation>;

/// 🪆️ One cloned field of a leaf: the slot ordinal of its type, where it is read from the command and the base snapshot, and where its funded clone is written.
pub(crate) struct Step<T:'static,O:'static>{
    pub n:usize,
    pub source:for<'a> fn(Ref<'a,Puzzle2dMutation>,Ref<'a,Puzzle2dSnapshot>,usize)->Ref<'a,T>,
    pub put:fn(&mut O,&Puzzle2dMutation,&Puzzle2dSnapshot,usize,T),
    pub when:fn(&Puzzle2dMutation,&Puzzle2dSnapshot,usize)->bool,
}

/// 🧭️ The verdict on the found target: go on, nothing to change, or the nested target is missing.
#[derive(Clone,Copy,PartialEq,Eq)]
pub(crate) enum Verdict{Go,Same,Missing}

pub(crate) fn always(_:&Puzzle2dMutation,_:&Puzzle2dSnapshot,_:usize)->bool{true}

impl<O:'static> Fill<O>{
    fn when(&self)->fn(&Puzzle2dMutation,&Puzzle2dSnapshot,usize)->bool{match self{Fill::T(s)=>s.when,Fill::O(s)=>s.when,Fill::C(s)=>s.when,Fill::N(s)=>s.when,Fill::R(s)=>s.when,Fill::H(s)=>s.when}}
    fn skip(fills:&[Self],from:usize,m:&Puzzle2dMutation,b:&Puzzle2dSnapshot,at:usize)->usize{(from..fills.len()).find(|&i|(fills[i].when())(m,b,at)).unwrap_or(fills.len())}
}

/// 🪆️ The typed clone steps a leaf runs, each owning one field slot of its type.
pub(crate) enum Fill<O:'static>{
    T(Step<Text,O>),
    O(Step<OptText,O>),
    C(Step<OptCat,O>),
    N(Step<Puzzle2dNode,O>),
    R(Step<Puzzle2dTargetRegion,O>),
    H(Step<Puzzle2dHandle,O>),
}

/// 🔎️ How the target of a leaf is found: an existing row, a fresh row that is a refusal or a no-op when present, or the document itself.
#[derive(Clone,Copy)]
pub(crate) enum Mode{Target,Fresh{fatal:bool},Single,Selection(&'static selection::SelLeaf)}

/// 🧾️ The message of one refusal: a fixed text, or a text around the first target id.
#[derive(Clone,Copy)]
pub(crate) enum Msg{Fixed(&'static str),Quoted(&'static str,&'static str),Shaped(&'static str),Parts(&'static [RetainedDiagnosticPart])}

/// 🎯️ Which of the two leaf target ids a refusal names.
pub(crate) const NONE:u8=0;pub(crate) const A:u8=1;pub(crate) const B:u8=2;pub(crate) const D:u8=4;pub(crate) const N1:u8=8;pub(crate) const N2:u8=16;

/// 🎯️ The target ids named by each refusal kind of a leaf.
#[derive(Clone,Copy)]
pub(crate) struct Tg{pub invalid:u8,pub missing:u8,pub nested:u8,pub duplicate:u8,pub noop:u8}
pub(crate) const TG_A:Tg=Tg{invalid:A,missing:A,nested:A,duplicate:A,noop:A};
pub(crate) const TG_NONE:Tg=Tg{invalid:NONE,missing:NONE,nested:NONE,duplicate:NONE,noop:NONE};

/// 🧾️ The identity of one refusal: its level, code, message and targets; the single place that turns it into a diagnostic declaration.
#[derive(Clone,Copy)]
pub(crate) struct Reason{pub level:Severity,pub code:&'static str,pub msg:Msg,pub tg:u8}

/// 🔤️ Reads a target id of the command.
pub(crate) type Sel=for<'a> fn(&'a Puzzle2dMutation)->&'a Text;

fn refusal(reason:Option<Reason>,sp:&Spec)->Reason{reason.unwrap_or(Reason{level:Severity::Warning,code:"mutation.no-op",msg:sp.noop,tg:sp.tg.noop})}

fn refusal_spec(r:Reason)->RetainedDiagnosticSpec{
    match (r.msg,r.tg.count_ones()){
        (Msg::Fixed(t),0)=>RetainedDiagnosticSpec::fixed(r.level,r.code,t),
        (Msg::Fixed(t),_)=>RetainedDiagnosticSpec::with_parts(r.level,r.code,&[RetainedDiagnosticPart::Text(t)]),
        (Msg::Shaped(h),n)=>RetainedDiagnosticSpec::with_parts(r.level,r.code,&[RetainedDiagnosticPart::Text(h),RetainedDiagnosticPart::Detail(n as usize-1),RetainedDiagnosticPart::Text("\"")]),
        (Msg::Parts(p),_)=>RetainedDiagnosticSpec::with_parts(r.level,r.code,p),
        (Msg::Quoted(h,t),_)=>RetainedDiagnosticSpec::with_parts(r.level,r.code,&[RetainedDiagnosticPart::Text(h),RetainedDiagnosticPart::Target(0),RetainedDiagnosticPart::Text(t)]),
    }
}

/// 🌊️ The edges a removal severs: which ones touch the removed row, found one per turn.
pub(crate) struct Cascade{
    pub touches:fn(&Puzzle2dMutation,&Puzzle2dSnapshot,usize,&Puzzle2dEdge)->bool,
}

/// 🗺️ The field access of one leaf over the snapshot, the diff and the inverse rows.
pub(crate) struct Spec{
    pub mode:Mode,
    pub count:fn(&Puzzle2dSnapshot)->usize,
    pub is_at:fn(&Puzzle2dSnapshot,usize,&Puzzle2dMutation)->bool,
    pub place:fn(&Puzzle2dMutation,&Puzzle2dSnapshot)->usize,
    pub invalid:fn(&Puzzle2dMutation)->Option<&'static str>,
    pub missing:Msg,
    pub nested_missing:Msg,
    pub duplicate:Msg,
    pub noop:Msg,
    pub tg:Tg,
    pub ta:Option<Sel>,
    pub tb:Option<Sel>,
    pub shape:Option<Sel>,
    pub check:fn(&Puzzle2dMutation,&Puzzle2dSnapshot,usize)->Verdict,
    pub open:fn(&mut Puzzle2dDiff,&Puzzle2dMutation,&Puzzle2dSnapshot,usize)->Result<usize,std::collections::TryReserveError>,
    pub open_bytes:usize,
    pub row_bytes:usize,
    pub skeleton:fn(&Puzzle2dMutation,&Puzzle2dSnapshot,usize,&mut Inverse),
    pub ireserve:usize,
    pub cascade:Option<&'static Cascade>,
    pub dfills:&'static [Fill<Puzzle2dDiff>],
    pub ifills:&'static [Fill<Inverse>],
}

macro_rules! fm{($self:ident,$f:expr;$p:ident,$s:ident=>$body:expr)=>{match $f{
    Fill::T($s)=>{let $p=&mut$self.t[$s.n];$body},Fill::O($s)=>{let $p=&mut$self.o[$s.n];$body},Fill::C($s)=>{let $p=&mut$self.c[$s.n];$body},
    Fill::N($s)=>{let $p=&mut$self.nd[$s.n];$body},Fill::R($s)=>{let $p=&mut$self.rg[$s.n];$body},Fill::H($s)=>{let $p=&mut$self.hd[$s.n];$body},
}}}
macro_rules! fr{($self:ident,$f:expr;$p:ident,$s:ident=>$body:expr)=>{match $f{
    Fill::T($s)=>{let $p=&$self.t[$s.n];$body},Fill::O($s)=>{let $p=&$self.o[$s.n];$body},Fill::C($s)=>{let $p=&$self.c[$s.n];$body},
    Fill::N($s)=>{let $p=&$self.nd[$s.n];$body},Fill::R($s)=>{let $p=&$self.rg[$s.n];$body},Fill::H($s)=>{let $p=&$self.hd[$s.n];$body},
}}}

fn trivial(d:&Puzzle2dDiff)->bool{*d==Puzzle2dDiff::default()}
macro_rules! dg{($s:ident,$i:expr,$p:ident=>$e:expr)=>{match $i{0=>{let $p=&$s.diagnostic;$e},1=>{let $p=&$s.d1;$e},2=>{let $p=&$s.d2;$e},3=>{let $p=&$s.d3;$e},_=>{let $p=&$s.d4;$e}}}}
macro_rules! dgm{($s:ident,$i:expr,$p:ident=>$e:expr)=>{match $i{0=>{let $p=&mut $s.diagnostic;$e},1=>{let $p=&mut $s.d1;$e},2=>{let $p=&mut $s.d2;$e},3=>{let $p=&mut $s.d3;$e},_=>{let $p=&mut $s.d4;$e}}}}
macro_rules! tg_run{($s:ident,$m:ident,$sp:ident,[$($mutability:tt)*],$p:ident,$t:ident=>$e:expr)=>{{
    let tg=$s.dtg;
    let a:Option<Sel>=$sp.ta;let b:Option<Sel>=$sp.tb;let c:Option<Sel>=$sp.shape;
    let (dsrc,dnum,cat)=($s.dsrc,$s.dnum,$s.cat);
    let pick=|bit:u8|->Result<RetainedDiagnosticTarget<'_>,ValueError>{
        if dsrc{
            let Puzzle2dMutation::ConnectHandles(p)=$m.get() else{return Err(invalid())};
            return Ok(match bit{A=>diag_text(&p.source),B=>diag_text(&p.target),N1=>RetainedDiagnosticTarget::Number(dnum[0]),_=>RetainedDiagnosticTarget::Number(dnum[1])})
        }
        if bit==D{if let Some(at)=cat{return Ok(diag_text(catalog_text($m.get(),at).ok_or_else(invalid)?))}}
        let f=if bit==A{a}else if bit==B{b}else{c}.ok_or_else(invalid)?;
        Ok(diag_text(f($m.get())))
    };
    let mut bits=[A,B,D,N1,N2].into_iter().filter(|bit|(tg&*bit)!=0);
    match tg.count_ones(){
        0=>{let $p=&$($mutability)* $s.diagnostic;let $t=[];$e},
        1=>{let $t=[pick(bits.next().ok_or_else(invalid)?)?];let $p=&$($mutability)* $s.d1;$e},
        2=>{let $t=[pick(bits.next().ok_or_else(invalid)?)?,pick(bits.next().ok_or_else(invalid)?)?];let $p=&$($mutability)* $s.d2;$e},
        3=>{let $t=[pick(bits.next().ok_or_else(invalid)?)?,pick(bits.next().ok_or_else(invalid)?)?,pick(bits.next().ok_or_else(invalid)?)?];let $p=&$($mutability)* $s.d3;$e},
        _=>{let $t=[pick(bits.next().ok_or_else(invalid)?)?,pick(bits.next().ok_or_else(invalid)?)?,pick(bits.next().ok_or_else(invalid)?)?,pick(bits.next().ok_or_else(invalid)?)?];let $p=&$($mutability)* $s.d4;$e},
    }
}}}

/// 🔤️ A text read as one diagnostic target.
fn diag_text<'a>(t:&'a Text)->RetainedDiagnosticTarget<'a>{RetainedDiagnosticTarget::Text(protocol::TextReadView::from_chunks(t.retained_chunks(),t.len()))}

/// 📚️ The id of the catalog row a refused catalog invariant names.
fn catalog_text(m:&Puzzle2dMutation,(kind,ki,ti):(u8,usize,usize))->Option<&Text>{
    let Puzzle2dMutation::ReplaceKindCatalogs(p)=m else{return None};
    let c=p.new_catalogs.as_ref()?;
    match kind{0=>c.nodes.get(ki)?.handles.get(ti).map(|t|&t.id),1=>c.nodes.get(ki)?.authors.get(ti).map(|t|&t.id),_=>c.handles.get(ti).map(|t|&t.id)}
}

/// 🧲️ The warning texts of a recorded proximity that no longer holds.
const DRIFT_FAR_PARTS:&[RetainedDiagnosticPart]=&[RetainedDiagnosticPart::Text("handles \""),RetainedDiagnosticPart::Target(0),RetainedDiagnosticPart::Text("\" and \""),RetainedDiagnosticPart::Target(1),RetainedDiagnosticPart::Text("\" are "),RetainedDiagnosticPart::Detail(2),RetainedDiagnosticPart::Text(" apart, beyond the tolerance "),RetainedDiagnosticPart::Detail(3),RetainedDiagnosticPart::Text(" their connection was recorded under")];
const DRIFT_FAR:Msg=Msg::Parts(DRIFT_FAR_PARTS);
const _:RetainedDiagnosticSpec=RetainedDiagnosticSpec::with_parts(Severity::Warning,"mutation.precondition-drifted",DRIFT_FAR_PARTS);
const DRIFT_NEAR_PARTS:&[RetainedDiagnosticPart]=&[RetainedDiagnosticPart::Text("handles \""),RetainedDiagnosticPart::Target(0),RetainedDiagnosticPart::Text("\" and \""),RetainedDiagnosticPart::Target(1),RetainedDiagnosticPart::Text("\" are not both on a node, so the tolerance "),RetainedDiagnosticPart::Detail(2),RetainedDiagnosticPart::Text(" their connection was recorded under cannot hold")];
const DRIFT_NEAR:Msg=Msg::Parts(DRIFT_NEAR_PARTS);
const _:RetainedDiagnosticSpec=RetainedDiagnosticSpec::with_parts(Severity::Warning,"mutation.precondition-drifted",DRIFT_NEAR_PARTS);
const TEMPLATE_T_PARTS:&[RetainedDiagnosticPart]=&[RetainedDiagnosticPart::Text("template \""),RetainedDiagnosticPart::Detail(0),RetainedDiagnosticPart::Text("\" rim parameter t must lie within 0..=1")];
const TEMPLATE_T:Msg=Msg::Parts(TEMPLATE_T_PARTS);
const _:RetainedDiagnosticSpec=RetainedDiagnosticSpec::with_parts(Severity::Fatal,"mutation.invariant",TEMPLATE_T_PARTS);
const AUTHOR_RANK_PARTS:&[RetainedDiagnosticPart]=&[RetainedDiagnosticPart::Text("author \""),RetainedDiagnosticPart::Detail(0),RetainedDiagnosticPart::Text("\" rank must not be negative")];
const AUTHOR_RANK:Msg=Msg::Parts(AUTHOR_RANK_PARTS);
const _:RetainedDiagnosticSpec=RetainedDiagnosticSpec::with_parts(Severity::Fatal,"mutation.invariant",AUTHOR_RANK_PARTS);
const KIND_ORDER_PARTS:&[RetainedDiagnosticPart]=&[RetainedDiagnosticPart::Text("handle kind \""),RetainedDiagnosticPart::Detail(0),RetainedDiagnosticPart::Text("\" order must not be negative")];
const KIND_ORDER:Msg=Msg::Parts(KIND_ORDER_PARTS);
const _:RetainedDiagnosticSpec=RetainedDiagnosticSpec::with_parts(Severity::Fatal,"mutation.invariant",KIND_ORDER_PARTS);

fn invalid()->ValueError{ValueError::literal(ValueRefusalKind::InvariantViolated,"Puzzle2d retained mutation custody changed")}
fn unsupported()->ValueError{ValueError::literal(ValueRefusalKind::UnsupportedOwner,"Puzzle2d retained mutation leaf is not funded")}
fn progress(d:RetirementDemand)->RetainedCloneProgress{RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()}}
fn fixed(copy_bytes:usize)->RetirementDemand{RetirementDemand{copy_bytes,depth:1,..Default::default()}}
fn nested(mut d:RetirementDemand,head:usize)->Result<RetirementDemand,ValueError>{d.copy_bytes=d.copy_bytes.checked_add(head).ok_or_else(invalid)?;d.depth=d.depth.checked_add(1).ok_or_else(invalid)?;Ok(d)}
/// 📏️ Records the retained extent of the turn on its effect, as the child receipt requires whenever a step retains capacity.
fn record_extent(effect:&mut RetainedAllocationEffect<'_>,result:&Result<RetainedCloneStep,RetirementPollExit>){
    if let Ok(step)=result{let allocated=step.progress().retained_capacity_bytes;if allocated!=0&&effect.actual().is_none(){*effect.actual()=Some(allocated)}}
}

fn child(g:RetainedCloneGrant,head:usize)->RetainedCloneGrant{RetainedCloneGrant{maximum_copy_bytes:g.maximum_copy_bytes-head,maximum_depth:g.maximum_depth-1,..g}}
#[cfg(any(test,feature="testkit"))]
macro_rules! moved{($s:ident,$q:ident)=>{$s.moved+=$q.copied_bytes+$q.copied_items}}
#[cfg(not(any(test,feature="testkit")))]
macro_rules! moved{($s:ident,$q:ident)=>{}}
fn paid(mut p:RetainedCloneProgress,head:usize)->RetainedCloneProgress{p.copied_items=p.copied_items.max(1);p.copied_bytes+=head;p}
fn stalled(p:RetainedCloneProgress,ready:bool)->Result<(),ValueError>{if p==RetainedCloneProgress::default()&&!ready{Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"Puzzle2d retained child made no progress"))}else{Ok(())}}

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

/// 📏️ The smallest child body that copies an array element: an index and one float.
const CHILD_BODY_FLOOR:usize=size_of::<usize>()+size_of::<f64>();
const ADV:u8=1;const DIAG:u8=3;
const CT:u8=4;const CO:u8=5;const CC:u8=6;const CN:u8=7;const CR:u8=8;const CH:u8=9;
const CRA:u8=16;const CSET:usize=6;const CSETI:usize=5;
const CML:u8=17;const MK_NUM:u8=0;const MK_EMPTY:u8=1;const MK_DUP:u8=2;const MK_ERR:u8=3;const MK_NOOP:u8=7;
const CDIAG:u8=12;const COUT:u8=13;const CROWS:u8=14;const CADMIT:u8=15;

/// 🧳️ One preparation serves the decision and the inverse of a Puzzle2d command and closes every owned partial exactly.
pub struct Puzzle2dMutationPreparation{
    flight:Flight,
    diagnostic:RetainedDiagnosticPreparation<0>,
    d1:RetainedDiagnosticPreparation<1>,
    d2:RetainedDiagnosticPreparation<2>,
    d3:RetainedDiagnosticPreparation<3>,
    d4:RetainedDiagnosticPreparation<4>,
    warn:Option<Reason>,
    dnum:[f64;2],
    dpos:[(f64,f64);2],
    dh:(usize,usize),
    dstage:u8,
    #[cfg(any(test,feature="testkit"))]
    moved:usize,
    dsrc:bool,
    dsel:u8,
    cat:Option<(u8,usize,usize)>,
    cc:(u8,usize,usize),
    dtg:u8,
    dlive:u8,
    sel:Option<selection::Sel>,
    ck:u8,
    sk:u8,
    si:usize,
    sj:usize,
    hold:[Option<Text>;2],
    holdh:Option<Puzzle2dHandle>,
    mc:u8,
    mi:usize,
    mcur:usize,
    mchosen:bool,
    mref:Option<u8>,
    mtext:&'static str,
    dclosing:bool,
    lclosing:bool,
    mlist:RetainedDiagnosticList,
    messages:ManuallyDrop<Option<Vec<MutationMessage>>>,
    ledger:ManuallyDrop<Option<MutationMessageLedgerRetirement>>,
    output:ManuallyDrop<Option<Puzzle2dDiff>>,
    rows:ManuallyDrop<Option<Inverse>>,
    retirement:RetainedCloneClose,
    row_close:Option<FactoryVectorRetirement<Puzzle2dMutation>>,
    t:[RetainedFieldPreparation<Text>;7],
    o:[RetainedFieldPreparation<OptText>;4],
    c:[RetainedFieldPreparation<OptCat>;2],
    nd:[RetainedFieldPreparation<Puzzle2dNode>;1],
    rg:[RetainedFieldPreparation<Puzzle2dTargetRegion>;1],
    hd:[RetainedFieldPreparation<Puzzle2dHandle>;1],
    ra:[RetainedFieldPreparation<Puzzle2dEdge>;1],
    n:usize,
    nv:usize,
    nl:usize,
    scan:usize,
    picked:usize,
    cur:usize,
    sub:u8,
    reason:Option<Reason>,
    cursor:usize,
    k:usize,
    at:Option<usize>,
    decision_phase:u8,
    inverse_phase:u8,
    decision_done:bool,
    inverse_done:bool,
    closing:bool,
}

impl Puzzle2dMutationPreparation{
    /// 🔬️ The turn cursor of the preparation, printed when a law finds a turn that makes no progress.
    #[cfg(any(test,feature="testkit"))]
    pub fn turn_state(&self)->String{format!("decision_phase={} inverse_phase={} k={} cursor={} scan={} cur={} picked={} n={} sub={} ck={} sk={} mc={} mi={} cc={:?} dh={:?} moved={}",self.decision_phase,self.inverse_phase,self.k,self.cursor,self.scan,self.cur,self.picked,self.n,self.sub,self.ck,self.sk,self.mc,self.mi,self.cc,self.dh,self.moved)}
    /// 🔬️ The bytes and items the inner clones have reported so far.
    #[cfg(any(test,feature="testkit"))]
    pub fn moved(&self)->usize{self.moved}
    fn extra(&self,sp:&Spec)->usize{if sp.cascade.is_some(){self.n*rows::edges::rem_bytes()}else{0}}
    fn crows(&self,sp:&Spec)->usize{(if sp.cascade.is_some(){self.n+self.nv+self.nl}else{0})+self.sel.as_ref().map_or(0,|s|s.irows)}
    fn diff_finish(&mut self,sp:&Spec,m:&Puzzle2dMutation)->bool{
        if sp.cascade.is_some()&&self.n>0{self.scan=0;self.picked=0;self.decision_phase=40;false}
        else if matches!(m,Puzzle2dMutation::ConnectHandles(p) if p.tolerance.is_some()){self.decision_phase=90;false}
        else{self.decision_done=true;true}
    }
    fn inverse_fills(&mut self,sp:&Spec,m:&Puzzle2dMutation,b:&Puzzle2dSnapshot,at:usize)->bool{
        self.k=Fill::skip(sp.ifills,0,m,b,at);
        if self.k==sp.ifills.len(){self.inverse_done=true;true}else{self.inverse_phase=20;false}
    }
    fn first_sub(e:&Puzzle2dEdge)->u8{if e.locked.is_some(){0}else if e.visible.is_some(){1}else{2}}
    fn dgi(&self)->Option<u32>{if !self.diagnostic.terminal_is_empty(){Some(0)}else if !self.d1.terminal_is_empty(){Some(1)}else if !self.d2.terminal_is_empty(){Some(2)}else if !self.d3.terminal_is_empty(){Some(3)}else if !self.d4.terminal_is_empty(){Some(4)}else{None}}
    fn msg_exists(&self,k:u8)->bool{
        if let Some(r)=self.mref{return k==r}
        let Some(s)=self.sel.as_ref() else{return false};
        match k{4..=6=>s.counts[(k-4) as usize]>0,MK_NOOP=>!s.changed(),_=>false}
    }
    fn msg_expected(&self,k:u8,total:usize)->usize{
        match k{MK_EMPTY=>0,4..=6=>self.sel.as_ref().map_or(0,|s|s.counts[(k-4) as usize]),_=>total}
    }
    fn dup_text<'a>(&self,m:&'a Puzzle2dMutation,sp:&Spec)->Result<&'a Text,ValueError>{let l=Self::sel_leaf(sp)?;let at=self.sel.as_ref().and_then(|s|s.dup).ok_or_else(invalid)?;(l.targets)(m).get(at).ok_or_else(invalid)}
    fn msg_count(&self)->usize{(0..=MK_NOOP).filter(|k|self.msg_exists(*k)).count()}
    fn msg_matches(&self,k:u8,at:usize)->bool{match k{4..=6=>self.sel.as_ref().is_some_and(|s|s.class(at)==k-4),_=>true}}
    fn msg_spec(&self,k:u8)->RetainedDiagnosticSpec{
        use RetainedDiagnosticPart::*;
        match k{
            MK_NUM|MK_EMPTY=>RetainedDiagnosticSpec::fixed(Severity::Fatal,"mutation.invariant",self.mtext),
            MK_DUP=>RetainedDiagnosticSpec::with_parts(Severity::Fatal,"mutation.invariant",&[Text("targets must not repeat \""),Detail(0),Text("\"")]),
            MK_ERR=>RetainedDiagnosticSpec::with_parts(Severity::Error,"mutation.target-missing",&[Text("none of the "),TotalCount,Text(" target(s) is an unlocked node or target region this transform applies to")]),
            4=>RetainedDiagnosticSpec::with_parts(Severity::Warning,"mutation.partial",&[ListCount,Text(" of "),TotalCount,Text(" target(s) skipped (not on this board): "),ListJoined]),
            5=>RetainedDiagnosticSpec::with_parts(Severity::Warning,"mutation.partial",&[ListCount,Text(" of "),TotalCount,Text(" target(s) skipped (locked): "),ListJoined]),
            6=>RetainedDiagnosticSpec::with_parts(Severity::Warning,"mutation.partial",&[ListCount,Text(" of "),TotalCount,Text(" target(s) skipped (axis-aligned target regions do not rotate): "),ListJoined]),
            _=>RetainedDiagnosticSpec::fixed(Severity::Warning,"mutation.no-op","no changes to apply"),
        }
    }
    fn diag_close(&mut self,body:usize,effect:&mut RetainedAllocationEffect<'_>,recover:bool,work:&mut u128)->Result<RetainedCloneStep,RetirementPollExit>{
        if recover{if self.flight.resume(effect,body,0,None)?!=CDIAG{return Err(invalid().into())}}else{self.flight.start(effect,CDIAG,body,0,None)?;}
        let before=effect.performed_work();
        let mut stored=None;
        let reply=semio_framework_value::retained_clone::OriginalEffectReply::borrow(&mut stored)?;
        let k=u32::from(self.dsel);drop(if recover{dgm!(self,k,q=>q.recover_close_into(body,effect,reply))}else{dgm!(self,k,q=>q.close_into(body,effect,reply))}?);
        *work+=effect.performed_work().saturating_sub(before);
        self.flight.settle(&mut stored).ok_or(RetirementPollExit::Pending(0))?.map_err(RetirementPollExit::from)
    }
    fn list_close(&mut self,body:usize,effect:&mut RetainedAllocationEffect<'_>,recover:bool,work:&mut u128)->Result<RetainedCloneStep,RetirementPollExit>{
        if recover{if self.flight.resume(effect,body,0,None)?!=CML{return Err(invalid().into())}}else{self.flight.start(effect,CML,body,0,None)?;}
        let before=effect.performed_work();
        let mut stored=None;
        let reply=semio_framework_value::retained_clone::OriginalEffectReply::borrow(&mut stored)?;
        drop(if recover{self.mlist.recover_close_into(body,effect,reply)}else{self.mlist.close_into(body,effect,reply)}?);
        *work+=effect.performed_work().saturating_sub(before);
        self.flight.settle(&mut stored).ok_or(RetirementPollExit::Pending(0))?.map_err(RetirementPollExit::from)
    }
    fn sel_leaf(sp:&Spec)->Result<&'static selection::SelLeaf,ValueError>{match sp.mode{Mode::Selection(l)=>Ok(l),_=>Err(invalid())}}
    fn skip_d(&self,sp:&Spec,m:Ref<'_,Puzzle2dMutation>,b:Ref<'_,Puzzle2dSnapshot>)->bool{match (self.sel.as_ref(),Self::sel_leaf(sp)){(Some(s),Ok(l))=>s.diff_item(l,m.get(),b.get())==selection::Item::Skip,_=>false}}
    fn skip_i(&self,sp:&Spec,m:Ref<'_,Puzzle2dMutation>,b:Ref<'_,Puzzle2dSnapshot>)->bool{match (self.sel.as_ref(),Self::sel_leaf(sp)){(Some(s),Ok(l))=>s.inverse_item(l,m.get(),b.get())==selection::Item::Skip,_=>false}}
    fn spec(m:&Puzzle2dMutation)->Result<&'static Spec,ValueError>{rows::spec(m).or_else(||inserts::spec(m)).or_else(||removes::spec(m)).or_else(||nested_rows::spec(m)).or_else(||cascades::spec(m)).or_else(||selection::spec(m)).ok_or_else(unsupported)}
}

impl RetainedMutation<Puzzle2dSnapshot> for Puzzle2dMutation{type Preparation=Puzzle2dMutationPreparation;}

macro_rules! each_slot{($self:ident,$m:ident)=>{$m!($self.t,CT);$m!($self.o,CO);$m!($self.c,CC);$m!($self.nd,CN);$m!($self.rg,CR);$m!($self.hd,CH);$m!($self.ra,CRA);}}

impl RetainedMutationPreparation<Puzzle2dSnapshot,Puzzle2dMutation> for Puzzle2dMutationPreparation{
    fn new()->Self{Self{flight:Default::default(),diagnostic:Default::default(),d1:Default::default(),d2:Default::default(),d3:Default::default(),d4:Default::default(),warn:None,dnum:[0.0;2],dpos:[(0.0,0.0);2],dh:(0,0),dstage:0,#[cfg(any(test,feature="testkit"))]moved:0,dsrc:false,dsel:0,cat:None,cc:(0,0,0),dtg:0,dlive:0,sel:None,ck:0,sk:0,si:0,sj:0,hold:[None,None],holdh:None,mc:0,mi:0,mcur:0,mchosen:false,mref:None,mtext:"",dclosing:false,lclosing:false,mlist:RetainedDiagnosticList::new(0),messages:ManuallyDrop::new(None),ledger:ManuallyDrop::new(None),output:ManuallyDrop::new(None),rows:ManuallyDrop::new(None),retirement:Default::default(),row_close:None,t:Default::default(),o:Default::default(),c:Default::default(),nd:Default::default(),rg:Default::default(),hd:Default::default(),ra:Default::default(),n:0,nv:0,nl:0,scan:0,picked:0,cur:0,sub:0,reason:None,cursor:0,k:0,at:None,decision_phase:0,inverse_phase:0,decision_done:false,inverse_done:false,closing:false}}
    fn birth_work()->Result<u64,ValueError>{
        let owners=[
            RetainedFieldPreparation::<Text>::embedded_birth_work()?.checked_mul(7).ok_or_else(invalid)?,
            RetainedFieldPreparation::<OptText>::embedded_birth_work()?.checked_mul(4).ok_or_else(invalid)?,
            RetainedFieldPreparation::<OptCat>::embedded_birth_work()?.checked_mul(2).ok_or_else(invalid)?,
            RetainedFieldPreparation::<Puzzle2dNode>::embedded_birth_work()?,
            RetainedFieldPreparation::<Puzzle2dTargetRegion>::embedded_birth_work()?,
            RetainedFieldPreparation::<Puzzle2dHandle>::embedded_birth_work()?,
            RetainedFieldPreparation::<Puzzle2dEdge>::embedded_birth_work()?,
        ];
        owners.into_iter().try_fold(1u64,|work,owner|work.checked_add(owner).ok_or_else(invalid))
    }
    fn decision_demand(&self,m:Ref<'_,Puzzle2dMutation>,b:Ref<'_,Puzzle2dSnapshot>,body:usize,max:u64)->Result<RetirementDemand,ValueError>{
        if self.closing||self.decision_done{return Err(invalid())}
        let sp=Self::spec(m.get())?;
        let inner=body.saturating_sub(1).max(CHILD_BODY_FLOOR);
        Ok(match self.decision_phase{
            0|2=>fixed(2*size_of::<bool>()),
            1=>fixed(2*size_of::<usize>()),
            3=>RetirementDemand{capacity_bytes:sp.open_bytes+self.extra(sp),..fixed(size_of::<Puzzle2dDiff>()+sp.row_bytes)},
            20=>{let at=self.at.ok_or_else(invalid)?;nested(fr!(self,sp.dfills.get(self.k).ok_or_else(invalid)?;p,st=>p.demand((st.source)(m,b,at),inner,max.saturating_sub(1))?),1)?},
            21=>nested(fr!(self,sp.dfills.get(self.k).ok_or_else(invalid)?;p,st=>{let _=st;p.exchange_demand()?}),sp.row_bytes)?,
            30|40=>fixed(2*size_of::<usize>()),
            41=>nested(self.t[CSET].demand(cascades::edge_id(b,self.cur),inner,max.saturating_sub(1))?,1)?,
            42=>nested(self.t[CSET].exchange_demand()?,rows::edges::rem_bytes())?,
            43=>{let f=&self.t[CSET];if f.close_started(){f.close_demand(body)?}else{f.begin_close_demand()}},
            61=>fixed(2*size_of::<bool>()),
            60|62|64|65|68|69=>fixed(2*size_of::<usize>()),
            63=>{let l=Self::sel_leaf(sp)?;RetirementDemand{capacity_bytes:selection::Sel::bytes((l.targets)(m.get()).len(),b.get().nodes.len(),b.get().target_regions.len()),..fixed(size_of::<usize>())}},
            66=>RetirementDemand{capacity_bytes:self.msg_count()*size_of::<MutationMessage>(),..fixed(size_of::<Vec<MutationMessage>>())},
            67=>RetirementDemand{capacity_bytes:self.sel.as_ref().ok_or_else(invalid)?.diff_open_bytes(),..fixed(size_of::<Puzzle2dDiff>())},
            70 if self.skip_d(sp,m,b)=>fixed(2*size_of::<usize>()),
            70=>{let s=self.sel.as_ref().ok_or_else(invalid)?;let l=Self::sel_leaf(sp)?;nested(self.t[CSET].demand(selection::diff_src(b,s.diff_item(l,m.get(),b.get())),inner,max.saturating_sub(1))?,1)?},
            71=>{let s=self.sel.as_ref().ok_or_else(invalid)?;let l=Self::sel_leaf(sp)?;let item=s.diff_item(l,m.get(),b.get());RetirementDemand{capacity_bytes:s.diff_extra_bytes(item),..nested(self.t[CSET].exchange_demand()?,selection::Sel::diff_row_bytes(item))?}},
            72=>{let f=&self.t[CSET];if f.close_started(){f.close_demand(body)?}else{f.begin_close_demand()}},
            80=>fixed(2*size_of::<usize>()),
            81=>{
                let l=Self::sel_leaf(sp)?;
                let skip=self.mlist.needs_source()&&!self.mchosen;
                if skip||self.mlist.is_done(){fixed(2*size_of::<usize>())}
                else{
                    let src=if self.mlist.needs_source(){let id=(l.targets)(m.get()).get(self.mcur).ok_or_else(invalid)?;Some(protocol::TextReadView::from_chunks(id.retained_chunks(),id.len()))}else{None};
                    self.mlist.demand(src,body,max)?
                }
            },
            82=>if self.mc==MK_DUP{RetainedDiagnosticPreparation::<1>::start_list_demand()}else{RetainedDiagnosticPreparation::<0>::start_list_demand()},
            83=>if self.dsel==1{let l=Self::sel_leaf(sp)?;let t=self.dup_text(m.get(),sp)?;let _=l;self.d1.target_demand([RetainedDiagnosticTarget::Text(protocol::TextReadView::from_chunks(t.retained_chunks(),t.len()))],body,max)?}else{self.diagnostic.demand([],body,max)?},
            84=>if self.dsel==1{RetainedDiagnosticPreparation::<1>::take_into_demand()}else{RetainedDiagnosticPreparation::<0>::take_into_demand()},
            85=>if self.dclosing{dg!(self,u32::from(self.dsel),q=>q.close_demand(body)?)}else{fixed(15*size_of::<bool>())},
            86=>if self.mlist.terminal_is_empty(){fixed(2*size_of::<usize>())}else if self.lclosing{self.mlist.close_demand(body)?}else{fixed(15*size_of::<bool>())},
            90|91=>fixed(2*size_of::<usize>()),
            95=>fixed(2*size_of::<usize>()),
            10=>RetainedDiagnosticPreparation::<0>::start_demand(),
            11=>tg_run!(self,m,sp,[],p,t=>p.target_demand(t,body,max)?),
            12=>fixed(3*size_of::<Vec<MutationMessage>>()+size_of::<bool>()),
            _=>return Err(invalid()),
        })
    }
    fn decision_work_demand(&self,m:Ref<'_,Puzzle2dMutation>,b:Ref<'_,Puzzle2dSnapshot>,body:usize,max:u64)->Result<u64,ValueError>{
        self.decision_demand(m,b,body,max)?;
        let sp=Self::spec(m.get())?;
        let inner=body.saturating_sub(1).max(CHILD_BODY_FLOOR);
        let child_max=max.saturating_sub(1);
        let work=match self.decision_phase{
            20=>{let at=self.at.ok_or_else(invalid)?;fr!(self,sp.dfills.get(self.k).ok_or_else(invalid)?;p,st=>p.advance_work_demand((st.source)(m,b,at),inner,child_max)?).checked_add(1)},
            21|42=>Some(2),
            41=>self.t[CSET].advance_work_demand(cascades::edge_id(b,self.cur),inner,child_max)?.checked_add(1),
            43=>{let f=&self.t[CSET];Some(if f.close_started(){f.close_work_demand(body)?}else{f.begin_close_work_demand()})},
            70 if self.skip_d(sp,m,b)=>Some(1),
            70=>{let s=self.sel.as_ref().ok_or_else(invalid)?;let l=Self::sel_leaf(sp)?;self.t[CSET].advance_work_demand(selection::diff_src(b,s.diff_item(l,m.get(),b.get())),inner,child_max)?.checked_add(1)},
            71=>Some(2),
            72=>{let f=&self.t[CSET];Some(if f.close_started(){f.close_work_demand(body)?}else{f.begin_close_work_demand()})},
            81=>{
                let l=Self::sel_leaf(sp)?;
                if (self.mlist.needs_source()&&!self.mchosen)||self.mlist.is_done(){Some(1)}
                else{
                    let src=if self.mlist.needs_source(){let id=(l.targets)(m.get()).get(self.mcur).ok_or_else(invalid)?;Some(protocol::TextReadView::from_chunks(id.retained_chunks(),id.len()))}else{None};
                    Some(self.mlist.work_demand(src,body,max)?)
                }
            },
            83=>Some(if self.dsel==1{let t=self.dup_text(m.get(),sp)?;self.d1.advance_targets_work_demand([RetainedDiagnosticTarget::Text(protocol::TextReadView::from_chunks(t.retained_chunks(),t.len()))],body,max)?}else{self.diagnostic.advance_work_demand([],body,max)?}),
            84=>Some(dg!(self,u32::from(self.dsel),q=>q.take_work_demand()?)),
            85=>Some(if self.dclosing{dg!(self,u32::from(self.dsel),q=>q.close_work_demand(body)?)}else{1}),
            86=>Some(if self.mlist.terminal_is_empty()||!self.lclosing{1}else{self.mlist.close_work_demand(body)?}),
            11=>Some(tg_run!(self,m,sp,[],p,t=>p.advance_targets_work_demand(t,body,max)?)),
            12=>Some(dg!(self,self.dtg.count_ones(),p=>p.take_work_demand()?)),
            _=>Some(1),
        };
        let work=work.ok_or_else(invalid)?;
        Ok(if work>0&&work<=max{work}else{0})
    }
    fn decide_reply<'r>(&mut self,m:Ref<'_,Puzzle2dMutation>,b:Ref<'_,Puzzle2dSnapshot>,body:usize,max:u64,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>,recover:bool)->Result<Done<'r>,ValueError>{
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
                    if matches!(sp.mode,Mode::Selection(_)){self.at=Some(0);self.decision_phase=61}
                    else if let Some(text)=(sp.invalid)(m.get()){let shaped=text.ends_with("not \"");self.reason=Some(Reason{level:Severity::Fatal,code:"mutation.invariant",msg:if shaped{Msg::Shaped(text)}else{Msg::Fixed(text)},tg:if shaped{sp.tg.invalid|D}else{sp.tg.invalid}});self.decision_phase=10}
                    else if matches!(m.get(),Puzzle2dMutation::ReplaceKindCatalogs(p) if p.new_catalogs.is_some()){self.cc=(0,0,0);self.decision_phase=95}
                    else if matches!(sp.mode,Mode::Single){self.at=Some(0);self.decision_phase=2}
                    else{self.decision_phase=1}
                },
                1=>{
                    work+=1;
                    let found=self.cursor<(sp.count)(b.get())&&(sp.is_at)(b.get(),self.cursor,m.get());
                    match sp.mode{
                        Mode::Target=>{
                            if self.cursor>=(sp.count)(b.get()){self.reason=Some(Reason{level:Severity::Error,code:"mutation.target-missing",msg:sp.missing,tg:sp.tg.missing});self.decision_phase=10}
                            else if found{self.at=Some(self.cursor);self.decision_phase=2}
                            else{self.cursor+=1}
                        },
                        Mode::Fresh{fatal}=>{
                            if found{
                                self.at=Some((sp.place)(m.get(),b.get()));
                                if fatal{self.reason=Some(Reason{level:Severity::Fatal,code:"mutation.duplicate-id",msg:sp.duplicate,tg:sp.tg.duplicate});self.at=None}else{*self.output=Some(Puzzle2dDiff::default())}
                                self.decision_phase=10;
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
                        Verdict::Same=>{*self.output=Some(Puzzle2dDiff::default());self.decision_phase=10},
                        Verdict::Missing=>{self.reason=Some(Reason{level:Severity::Error,code:"mutation.target-missing",msg:sp.nested_missing,tg:sp.tg.nested});self.at=None;self.decision_phase=10},
                        Verdict::Go=>{self.scan=0;self.decision_phase=if sp.cascade.is_some(){30}else{3}},
                    }
                },
                3=>{
                    work+=1;
                    let at=self.at.ok_or_else(invalid)?;
                    *self.output=Some(Puzzle2dDiff::default());
                    let allocated=(sp.open)(self.output.as_mut().ok_or_else(invalid)?,m.get(),b.get(),at);
                    let Ok(capacity)=allocated else{return Err(ValueError::literal(ValueRefusalKind::AllocationFailed,"Puzzle2d diff row allocation refused").into())};
                    let extra=match sp.cascade.filter(|_|self.n>0){
                        Some(_)=>match rows::edges::open_rem_n(self.output.as_mut().ok_or_else(invalid)?,self.n){Ok(bytes)=>bytes,Err(_)=>return Err(ValueError::literal(ValueRefusalKind::AllocationFailed,"Puzzle2d cascade row allocation refused").into())},
                        None=>0,
                    };
                    p.retained_capacity_bytes=capacity+extra;
                    if !p.fits(g){return Err(ValueError::literal(ValueRefusalKind::AllocationFailed,"Puzzle2d diff row allocation exceeds the grant").with_retained_progress(p).into())}
                    self.k=Fill::skip(sp.dfills,0,m.get(),b.get(),at);
                    if self.k==sp.dfills.len(){if self.diff_finish(sp,m.get()){return Ok(RetainedCloneStep::Complete(p))}}else{self.decision_phase=20}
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
                    moved!(self,q);p=paid(q,1);work+=1;
                },
                21=>{
                    let at=self.at.ok_or_else(invalid)?;
                    let q=fm!(self,sp.dfills.get(self.k).ok_or_else(invalid)?;pp,st=>{
                        let mut v=None;
                        let q=native_child(effect,&mut work,|e,r|pp.take_into(&mut v,&mut e.nested(child(g,sp.row_bytes)),r))??.progress();
                        (st.put)(self.output.as_mut().ok_or_else(invalid)?,m.get(),b.get(),at,v.ok_or_else(invalid)?);
                        q
                    });
                    moved!(self,q);p=paid(q,sp.row_bytes);work+=1;
                    self.k=Fill::skip(sp.dfills,self.k+1,m.get(),b.get(),at);
                    if self.k==sp.dfills.len(){if self.diff_finish(sp,m.get()){return Ok(RetainedCloneStep::Complete(p))}}else{self.decision_phase=20}
                },
                30=>{
                    work+=1;
                    if let Some(a)=b.get().edges.get(self.scan){
                        if (sp.cascade.ok_or_else(invalid)?.touches)(m.get(),b.get(),self.at.ok_or_else(invalid)?,a){self.n+=1;self.nv+=usize::from(a.visible.is_some());self.nl+=usize::from(a.locked.is_some())}
                        self.scan+=1;
                    }
                    if self.scan>=b.get().edges.len(){self.decision_phase=3}
                },
                40=>{
                    work+=1;
                    let a=b.get().edges.get(self.scan).ok_or_else(invalid)?;
                    if (sp.cascade.ok_or_else(invalid)?.touches)(m.get(),b.get(),self.at.ok_or_else(invalid)?,a){self.cur=self.scan;self.decision_phase=41}
                    self.scan+=1;
                },
                41=>{
                    let src=cascades::edge_id(b,self.cur);
                    let pp=&mut self.t[CSET];
                    let q=protocol::retained_routed!(self.flight,effect,recover,ADV,inner,child_max,None,work,|reply|
                        pp.advance_into(src,inner,child_max,&mut effect.nested(child(g,1)),reply),
                        pp.recover_advance_into(src,inner,child_max,&mut effect.nested(child(g,1)),reply)
                    ).map_err(RetirementPollExit::from)?.progress();
                    stalled(q,pp.value().is_some())?;
                    if pp.value().is_some(){self.decision_phase=42}
                    moved!(self,q);p=paid(q,1);work+=1;
                },
                42=>{
                    let mut v=None;
                    let q=native_child(effect,&mut work,|e,r|self.t[CSET].take_into(&mut v,&mut e.nested(child(g,rows::edges::rem_bytes())),r))??.progress();
                    rows::edges::put_rem(self.output.as_mut().ok_or_else(invalid)?,self.cur,v.ok_or_else(invalid)?);
                    moved!(self,q);p=paid(q,rows::edges::rem_bytes());work+=1;
                    self.picked+=1;
                    if self.picked>=self.n{self.decision_done=true;return Ok(RetainedCloneStep::Complete(p))}
                    self.decision_phase=43;
                },
                43=>{
                    let step=field_close(&mut self.t[CSET],&mut self.flight,CT,None,body,effect,recover,&mut work)?;
                    p=step.progress();
                    if self.t[CSET].terminal_is_empty(){self.t[CSET]=Default::default();self.decision_phase=40}
                },
                61=>{
                    work+=1;
                    let l=Self::sel_leaf(sp)?;
                    if let Some(text)=(l.invalid)(m.get()){self.mref=Some(MK_NUM);self.mtext=text;self.decision_phase=66}
                    else if (l.targets)(m.get()).is_empty(){self.mref=Some(MK_EMPTY);self.mtext="targets must name at least one id";self.decision_phase=66}
                    else{self.decision_phase=63}
                },
                63=>{
                    work+=1;
                    let l=Self::sel_leaf(sp)?;
                    let mut scratch=selection::Sel::default();
                    let allocated=scratch.alloc((l.targets)(m.get()).len(),b.get().nodes.len(),b.get().target_regions.len());
                    p.retained_capacity_bytes=scratch.held();
                    scratch.begin();
                    self.sel=Some(scratch);
                    if allocated.is_err()||!p.fits(g){return Err(ValueError::literal(ValueRefusalKind::AllocationFailed,"Puzzle2d selection scratch allocation refused").with_retained_progress(p).into())}
                    self.decision_phase=64;
                },
                64=>{
                    work+=1;
                    let l=Self::sel_leaf(sp)?;
                    let s=self.sel.as_mut().ok_or_else(invalid)?;
                    if s.init((l.targets)(m.get()).len(),b.get().nodes.len()+b.get().target_regions.len()){s.begin();self.decision_phase=62}
                },
                62=>{
                    work+=1;
                    let l=Self::sel_leaf(sp)?;
                    let s=self.sel.as_mut().ok_or_else(invalid)?;
                    if s.sort((l.targets)(m.get())){s.begin();self.decision_phase=68}
                },
                68=>{
                    work+=1;
                    let l=Self::sel_leaf(sp)?;
                    let s=self.sel.as_mut().ok_or_else(invalid)?;
                    if s.dups((l.targets)(m.get())){
                        if s.dup.is_some(){self.mref=Some(MK_DUP);self.decision_phase=66}
                        else{s.begin();self.decision_phase=69}
                    }
                },
                69=>{
                    work+=1;
                    let l=Self::sel_leaf(sp)?;
                    let s=self.sel.as_mut().ok_or_else(invalid)?;
                    if s.classify(l,m.get(),b.get()){s.begin();self.decision_phase=60}
                },
                60=>{
                    work+=1;
                    let s=self.sel.as_mut().ok_or_else(invalid)?;
                    if s.finish(){s.begin();self.decision_phase=65}
                },
                65=>{
                    work+=1;
                    let l=Self::sel_leaf(sp)?;
                    let s=self.sel.as_mut().ok_or_else(invalid)?;
                    if s.mods(l,m.get(),b.get()){
                        if s.counts[selection::NODE as usize]+s.counts[selection::REGION as usize]==0{self.mref=Some(MK_ERR);self.mtext=""}
                        self.decision_phase=66;
                    }
                },
                66=>{
                    work+=1;
                    let count=self.msg_count();
                    let mut v=Vec::new();
                    let allocated=v.try_reserve_exact(count);
                    p.retained_capacity_bytes=v.capacity()*size_of::<MutationMessage>();
                    *self.messages=Some(v);
                    if allocated.is_err()||!p.fits(g){return Err(ValueError::literal(ValueRefusalKind::AllocationFailed,"Puzzle2d selection message allocation refused").with_retained_progress(p).into())}
                    self.mc=0;
                    if let Some(k)=self.mref{
                        self.reason=Some(Reason{level:if k==MK_ERR{Severity::Error}else{Severity::Fatal},code:if k==MK_ERR{"mutation.target-missing"}else{"mutation.invariant"},msg:Msg::Fixed(""),tg:0});
                        self.at=None;
                        self.decision_phase=80;
                    }else if self.sel.as_ref().ok_or_else(invalid)?.changed(){self.decision_phase=67}
                    else{*self.output=Some(Puzzle2dDiff::default());self.decision_phase=80}
                },
                67=>{
                    work+=1;
                    *self.output=Some(Puzzle2dDiff::default());
                    let s=self.sel.as_mut().ok_or_else(invalid)?;
                    let allocated=s.open_diff(self.output.as_mut().ok_or_else(invalid)?);
                    let Ok(capacity)=allocated else{return Err(ValueError::literal(ValueRefusalKind::AllocationFailed,"Puzzle2d selection row allocation refused").into())};
                    p.retained_capacity_bytes=capacity;
                    if !p.fits(g){return Err(ValueError::literal(ValueRefusalKind::AllocationFailed,"Puzzle2d selection row allocation exceeds the grant").with_retained_progress(p).into())}
                    s.done=0;
                    self.decision_phase=70;
                },
                70 if self.skip_d(sp,m,b)=>{work+=1;self.sel.as_mut().ok_or_else(invalid)?.diff_skip()},
                70=>{
                    let l=Self::sel_leaf(sp)?;
                    let s=self.sel.as_ref().ok_or_else(invalid)?;
                    let src=selection::diff_src(b,s.diff_item(l,m.get(),b.get()));
                    let pp=&mut self.t[CSET];
                    let q=protocol::retained_routed!(self.flight,effect,recover,ADV,inner,child_max,None,work,|reply|
                        pp.advance_into(src,inner,child_max,&mut effect.nested(child(g,1)),reply),
                        pp.recover_advance_into(src,inner,child_max,&mut effect.nested(child(g,1)),reply)
                    ).map_err(RetirementPollExit::from)?.progress();
                    stalled(q,pp.value().is_some())?;
                    if pp.value().is_some(){self.decision_phase=71}
                    moved!(self,q);p=paid(q,1);work+=1;
                },
                71=>{
                    let l=Self::sel_leaf(sp)?;
                    let item=self.sel.as_ref().ok_or_else(invalid)?.diff_item(l,m.get(),b.get());
                    let rb=selection::Sel::diff_row_bytes(item);
                    let mut v=None;
                    let q=native_child(effect,&mut work,|e,r|self.t[CSET].take_into(&mut v,&mut e.nested(child(g,rb)),r))??.progress();
                    let s=self.sel.as_mut().ok_or_else(invalid)?;
                    let extra=s.put_diff(self.output.as_mut().ok_or_else(invalid)?,l,m.get(),b.get(),item,v.ok_or_else(invalid)?).map_err(|_|ValueError::literal(ValueRefusalKind::AllocationFailed,"Puzzle2d selection handle row allocation refused"))?;
                    moved!(self,q);p=paid(q,rb);work+=1;
                    p.retained_capacity_bytes=extra;
                    if s.done>=s.rows{self.decision_phase=80}else{self.decision_phase=72}
                },
                72=>{
                    let step=field_close(&mut self.t[CSET],&mut self.flight,CT,None,body,effect,recover,&mut work)?;
                    p=step.progress();
                    if self.t[CSET].terminal_is_empty(){self.t[CSET]=Default::default();self.decision_phase=70}
                },
                80=>{
                    work+=1;
                    if self.mc>MK_NOOP{self.decision_done=true;return Ok(RetainedCloneStep::Complete(p))}
                    if self.msg_exists(self.mc){
                        let l=Self::sel_leaf(sp)?;
                        let total=(l.targets)(m.get()).len();
                        self.mlist=RetainedDiagnosticList::new(self.msg_expected(self.mc,total));
                        self.mi=0;self.mchosen=false;
                        self.decision_phase=81;
                    }else{self.mc+=1}
                },
                81=>{
                    let l=Self::sel_leaf(sp)?;
                    let targets=(l.targets)(m.get());
                    if self.mlist.is_done(){work+=1;self.decision_phase=82}
                    else if self.mlist.needs_source()&&!self.mchosen{
                        work+=1;
                        if self.mi>=targets.len(){return Err(invalid().into())}
                        if self.msg_matches(self.mc,self.mi){self.mcur=self.mi;self.mchosen=true}
                        self.mi+=1;
                    }else{
                        let had=self.mlist.needs_source();
                        let id=targets.get(self.mcur);
                        let s=protocol::retained_routed!(self.flight,effect,recover,CML,body,max,None,work,|reply|
                            self.mlist.advance_into(if had{id.map(|id|protocol::TextReadView::from_chunks(id.retained_chunks(),id.len()))}else{None},body,max,effect,reply),
                            self.mlist.recover_advance_into(if had{id.map(|id|protocol::TextReadView::from_chunks(id.retained_chunks(),id.len()))}else{None},body,max,effect,reply)
                        ).map_err(RetirementPollExit::from)?;
                        p=s.progress();
                        if !had{self.mchosen=false}
                    }
                },
                82=>{
                    work+=1;
                    let l=Self::sel_leaf(sp)?;
                    let total=(l.targets)(m.get()).len();
                    let spec=self.msg_spec(self.mc);
                    p=if self.mc==MK_DUP{self.dsel=1;self.d1.start_list(spec,total,&mut self.mlist,g)?}else{self.dsel=0;self.diagnostic.start_list(spec,total,&mut self.mlist,g)?};
                    self.dlive=1;
                    self.decision_phase=83;
                },
                83=>{
                    let s=if self.dsel==1{
                        let t=self.dup_text(m.get(),sp)?;
                        protocol::retained_routed!(self.flight,effect,recover,DIAG,body,max,None,work,|reply|
                            self.d1.advance_targets_into([diag_text(t)],body,max,effect,reply),
                            self.d1.recover_advance_targets_into([diag_text(t)],body,max,effect,reply)
                        ).map_err(RetirementPollExit::from)?
                    }else{
                        protocol::retained_routed!(self.flight,effect,recover,DIAG,body,max,None,work,|reply|
                            self.diagnostic.advance_targets_into([],body,max,effect,reply),
                            self.diagnostic.recover_advance_targets_into([],body,max,effect,reply)
                        ).map_err(RetirementPollExit::from)?
                    };
                    p=s.progress();
                    if matches!(s,RetainedCloneStep::Complete(_)){self.decision_phase=84}
                },
                84=>{
                    let turn=dgm!(self,u32::from(self.dsel),q=>q.take_into(self.messages.as_mut().ok_or_else(invalid)?,g));
                    work+=turn.work;
                    p=turn.result.map_err(RetirementPollExit::from)?.ok_or_else(invalid)?;
                    self.dclosing=false;
                    self.decision_phase=85;
                },
                85=>{
                    if !self.dclosing{work+=1;dgm!(self,u32::from(self.dsel),q=>q.begin_close());self.dclosing=true}
                    else{
                        let step=self.diag_close(body,effect,recover,&mut work)?;
                        p=step.progress();
                        if dg!(self,u32::from(self.dsel),q=>q.terminal_is_empty()){dgm!(self,u32::from(self.dsel),q=>*q=Default::default());self.dlive=0;self.lclosing=false;self.decision_phase=86}
                    }
                },
                86=>{
                    if self.mlist.terminal_is_empty(){work+=1;self.mlist=RetainedDiagnosticList::new(0);self.mc+=1;self.decision_phase=80}
                    else if !self.lclosing{work+=1;self.mlist.begin_close();self.lclosing=true}
                    else{
                        let step=self.list_close(body,effect,recover,&mut work)?;
                        p=step.progress();
                    }
                },
                90=>{
                    work+=1;
                    self.dh=(0,0);self.dstage=0;
                    self.decision_phase=91;
                },
                91=>{
                    work+=1;
                    let Puzzle2dMutation::ConnectHandles(pl)=m.get() else{return Err(invalid().into())};
                    let tol=pl.tolerance.ok_or_else(invalid)?;
                    let want=if self.dstage==0{&pl.source}else{&pl.target};
                    let (ni,hi)=self.dh;
                    match b.get().nodes.get(ni){
                        None=>{self.dnum=[tol,0.0];self.warn=Some(Reason{level:Severity::Warning,code:"mutation.precondition-drifted",msg:DRIFT_NEAR,tg:A|B|N1});self.dsrc=true;self.decision_phase=10},
                        Some(node)=>match node.handles.get(hi){
                            None=>self.dh=(ni+1,0),
                            Some(h) if h.id==*want=>{
                                self.dpos[usize::from(self.dstage)]=crate::standards::v1::subsets::any::schema::puzzle2d_handle_rim(node,h);
                                if self.dstage==0{self.dstage=1;self.dh=(0,0)}
                                else{
                                    let d=crate::standards::v1::subsets::any::schema::puzzle2d_points_distance(self.dpos[0],self.dpos[1]);
                                    if d<=tol{self.decision_done=true;return Ok(RetainedCloneStep::Complete(p))}
                                    self.dnum=[d,tol];self.warn=Some(Reason{level:Severity::Warning,code:"mutation.precondition-drifted",msg:DRIFT_FAR,tg:A|B|N1|N2});self.dsrc=true;self.decision_phase=10;
                                }
                            },
                            Some(_)=>self.dh=(ni,hi+1),
                        },
                    }
                },
                95=>{
                    work+=1;
                    let Puzzle2dMutation::ReplaceKindCatalogs(pl)=m.get() else{return Err(invalid().into())};
                    let c=pl.new_catalogs.as_ref().ok_or_else(invalid)?;
                    let (stage,ki,ti)=self.cc;
                    let mut bad:Option<(Msg,Option<u8>)>=None;
                    match stage{
                        0=>match c.nodes.get(ki){
                            None=>self.cc=(2,0,0),
                            Some(kind)=>match kind.handles.get(ti){
                                None=>self.cc=(1,ki,0),
                                Some(t)=>{
                                    if !t.angle.is_finite(){bad=Some((Msg::Fixed("template angle must be a finite number"),None))}
                                    else if t.radius.is_some_and(|v|!(v.is_finite()&&v>0.0)){bad=Some((Msg::Fixed("template radius must be a finite number greater than 0"),None))}
                                    else if t.t.is_some_and(|v|!(0.0..=1.0).contains(&v)){bad=Some((TEMPLATE_T,Some(0)))}
                                    else{self.cc=(0,ki,ti+1)}
                                }
                            }
                        },
                        1=>match c.nodes.get(ki){
                            None=>self.cc=(2,0,0),
                            Some(kind)=>match kind.authors.get(ti){
                                None=>self.cc=(0,ki+1,0),
                                Some(a)=>if a.rank.is_some_and(|r|r<0){bad=Some((AUTHOR_RANK,Some(1)))}else{self.cc=(1,ki,ti+1)}
                            }
                        },
                        _=>match c.handles.get(ti){
                            None=>{self.at=Some(0);self.decision_phase=2},
                            Some(k)=>if k.order.is_some_and(|o|o<0){bad=Some((KIND_ORDER,Some(2)))}else{self.cc=(2,0,ti+1)}
                        },
                    }
                    if let Some((msg,kind))=bad{
                        self.cat=kind.map(|k|(k,ki,ti));
                        self.reason=Some(Reason{level:Severity::Fatal,code:"mutation.invariant",msg,tg:if kind.is_some(){D}else{NONE}});
                        self.decision_phase=10;
                    }
                },
                10=>{
                    work+=1;
                    let r=refusal(self.reason.or(self.warn),sp);
                    self.dtg=r.tg;
                    self.dlive=r.tg.count_ones() as u8+1;
                    let spec=refusal_spec(r);
                    p=dgm!(self,r.tg.count_ones(),q=>q.start(spec,g)?);
                    self.decision_phase=11;
                },
                11=>{
                    let s=tg_run!(self,m,sp,[mut],q,t=>protocol::retained_routed!(self.flight,effect,recover,DIAG,body,max,None,work,|reply|
                        q.advance_targets_into(t,body,max,effect,reply),
                        q.recover_advance_targets_into(t,body,max,effect,reply)
                    ).map_err(RetirementPollExit::from)?);
                    p=s.progress();
                    if matches!(s,RetainedCloneStep::Complete(_)){self.decision_phase=12}
                },
                12=>{
                    let turn=dgm!(self,self.dtg.count_ones(),q=>q.take(g));
                    work+=turn.work;
                    let (rows,q)=turn.result.map_err(RetirementPollExit::from)?.ok_or_else(invalid)?;
                    *self.messages=Some(rows);
                    self.decision_done=true;
                    p=q;p.copied_bytes=d.copy_bytes;
                    return Ok(RetainedCloneStep::Complete(p))
                },
                _=>return Err(invalid().into()),
            }
            Ok(RetainedCloneStep::Progress(p))
        })();
        record_extent(effect,&result);
        conclude(effect,start,result,work,|step|step.progress(),reply)
    }
    fn take_decision(&mut self)->RetainedMutationDecision<Puzzle2dDiff>{
        let messages=self.messages.take().unwrap_or_default();
        match self.reason{
            Some(_)=>RetainedMutationDecision::Refused(messages),
            None=>RetainedMutationDecision::Admitted(self.output.take().expect("funded Puzzle2d decision"),messages),
        }
    }
    fn inverse_demand(&self,m:Ref<'_,Puzzle2dMutation>,b:Ref<'_,Puzzle2dSnapshot>,d:Ref<'_,Puzzle2dDiff>,body:usize,max:u64)->Result<RetirementDemand,ValueError>{
        if self.closing||self.inverse_done{return Err(invalid())}
        let sp=Self::spec(m.get())?;
        let inner=body.saturating_sub(1).max(CHILD_BODY_FLOOR);
        Ok(match self.inverse_phase{
            0=>RetirementDemand{capacity_bytes:if self.at.is_some()&&!trivial(d.get()){(sp.ireserve+self.crows(sp))*size_of::<Puzzle2dMutation>()}else{0},..fixed(2*size_of::<Puzzle2dMutation>())},
            101 if self.ck==0&&self.skip_i(sp,m,b)=>fixed(2*size_of::<usize>()),
            101=>{let s=self.sel.as_ref().ok_or_else(invalid)?;let l=Self::sel_leaf(sp)?;let item=s.inverse_item(l,m.get(),b.get());
                if self.ck<2{nested(self.t[5-usize::from(self.ck)].demand(selection::inverse_src(b,item,self.ck),inner,max.saturating_sub(1))?,1)?}
                else{let selection::Item::ReplaceHandle(n,h)=item else{return Err(invalid())};nested(self.hd[0].demand(selection::handle_src(b,n,h),inner,max.saturating_sub(1))?,1)?}},
            102=>if self.ck<2{nested(self.t[5-usize::from(self.ck)].exchange_demand()?,size_of::<Puzzle2dMutation>())?}else{nested(self.hd[0].exchange_demand()?,size_of::<Puzzle2dMutation>())?},
            103=>if self.sk<2{let f=&self.t[5-usize::from(self.sk)];if f.close_started(){f.close_demand(body)?}else{f.begin_close_demand()}}else{let f=&self.hd[0];if f.close_started(){f.close_demand(body)?}else{f.begin_close_demand()}},
            50=>fixed(2*size_of::<usize>()),
            51=>if self.sub<2{nested(self.t[CSETI].demand(cascades::edge_id(b,self.cur),inner,max.saturating_sub(1))?,1)?}else{nested(self.ra[0].demand(cascades::edge_row(b,self.cur),inner,max.saturating_sub(1))?,1)?},
            52=>if self.sub<2{nested(self.t[CSETI].exchange_demand()?,size_of::<Puzzle2dMutation>())?}else{nested(self.ra[0].exchange_demand()?,size_of::<Puzzle2dMutation>())?},
            53=>if self.sub<2{let f=&self.t[CSETI];if f.close_started(){f.close_demand(body)?}else{f.begin_close_demand()}}else{let f=&self.ra[0];if f.close_started(){f.close_demand(body)?}else{f.begin_close_demand()}},
            20=>{let at=self.at.ok_or_else(invalid)?;nested(fr!(self,sp.ifills.get(self.k).ok_or_else(invalid)?;p,st=>p.demand((st.source)(m,b,at),inner,max.saturating_sub(1))?),1)?},
            21=>nested(fr!(self,sp.ifills.get(self.k).ok_or_else(invalid)?;p,st=>{let _=st;p.exchange_demand()?}),size_of::<Puzzle2dMutation>())?,
            _=>return Err(invalid()),
        })
    }
    fn inverse_work_demand(&self,m:Ref<'_,Puzzle2dMutation>,b:Ref<'_,Puzzle2dSnapshot>,diff:Ref<'_,Puzzle2dDiff>,body:usize,max:u64)->Result<u64,ValueError>{
        self.inverse_demand(m,b,diff,body,max)?;
        let sp=Self::spec(m.get())?;
        let inner=body.saturating_sub(1).max(CHILD_BODY_FLOOR);
        let work=match self.inverse_phase{
            20=>{let at=self.at.ok_or_else(invalid)?;fr!(self,sp.ifills.get(self.k).ok_or_else(invalid)?;p,st=>p.advance_work_demand((st.source)(m,b,at),inner,max.saturating_sub(1))?).checked_add(1)},
            21|52|102=>Some(2),
            101 if self.ck==0&&self.skip_i(sp,m,b)=>Some(1),
            101=>{let s=self.sel.as_ref().ok_or_else(invalid)?;let l=Self::sel_leaf(sp)?;let item=s.inverse_item(l,m.get(),b.get());
                (if self.ck<2{self.t[5-usize::from(self.ck)].advance_work_demand(selection::inverse_src(b,item,self.ck),inner,max.saturating_sub(1))?}
                else{let selection::Item::ReplaceHandle(n,h)=item else{return Err(invalid())};self.hd[0].advance_work_demand(selection::handle_src(b,n,h),inner,max.saturating_sub(1))?}).checked_add(1)},
            103=>Some(if self.sk<2{let f=&self.t[5-usize::from(self.sk)];if f.close_started(){f.close_work_demand(body)?}else{f.begin_close_work_demand()}}else{let f=&self.hd[0];if f.close_started(){f.close_work_demand(body)?}else{f.begin_close_work_demand()}}),
            51=>(if self.sub<2{self.t[CSETI].advance_work_demand(cascades::edge_id(b,self.cur),inner,max.saturating_sub(1))?}else{self.ra[0].advance_work_demand(cascades::edge_row(b,self.cur),inner,max.saturating_sub(1))?}).checked_add(1),
            53=>Some(if self.sub<2{let f=&self.t[CSETI];if f.close_started(){f.close_work_demand(body)?}else{f.begin_close_work_demand()}}else{let f=&self.ra[0];if f.close_started(){f.close_work_demand(body)?}else{f.begin_close_work_demand()}}),
            _=>Some(1),
        }.ok_or_else(invalid)?;
        Ok(if work<=max{work}else{0})
    }
    fn inverse_reply<'r>(&mut self,m:Ref<'_,Puzzle2dMutation>,b:Ref<'_,Puzzle2dSnapshot>,diff:Ref<'_,Puzzle2dDiff>,body:usize,max:u64,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>,recover:bool)->Result<Done<'r>,ValueError>{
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
                    let Some(at)=self.at.filter(|_|!trivial(diff.get())) else{self.inverse_done=true;return Ok(RetainedCloneStep::Complete(p))};
                    let reserve=sp.ireserve+self.crows(sp);
                    let rows=self.rows.as_mut().ok_or_else(invalid)?;
                    let allocated=rows.try_reserve_exact(reserve);
                    p.retained_capacity_bytes=rows.capacity()*size_of::<Puzzle2dMutation>();
                    if allocated.is_err()||!p.fits(g){return Err(ValueError::literal(ValueRefusalKind::AllocationFailed,"Puzzle2d inverse row allocation refused").with_retained_progress(p).into())}
                    (sp.skeleton)(m.get(),b.get(),at,rows);
                    self.picked=0;
                    self.scan=b.get().edges.len();
                    if let Some(s)=self.sel.as_mut().filter(|s|s.irows>0){s.begin_inverse();self.ck=0;self.inverse_phase=101}
                    else if sp.cascade.is_some()&&self.n>0{self.inverse_phase=50}else if self.inverse_fills(sp,m.get(),b.get(),at){return Ok(RetainedCloneStep::Complete(p))}
                },
                101 if self.ck==0&&self.skip_i(sp,m,b)=>{work+=1;self.sel.as_mut().ok_or_else(invalid)?.inverse_skip()},
                101=>{
                    let l=Self::sel_leaf(sp)?;
                    let item=self.sel.as_ref().ok_or_else(invalid)?.inverse_item(l,m.get(),b.get());
                    let q=if self.ck<2{
                        let src=selection::inverse_src(b,item,self.ck);
                        let pp=&mut self.t[5-usize::from(self.ck)];
                        let q=protocol::retained_routed!(self.flight,effect,recover,ADV,inner,child_max,None,work,|reply|
                            pp.advance_into(src,inner,child_max,&mut effect.nested(child(g,1)),reply),
                            pp.recover_advance_into(src,inner,child_max,&mut effect.nested(child(g,1)),reply)
                        ).map_err(RetirementPollExit::from)?.progress();
                        stalled(q,pp.value().is_some())?;
                        if pp.value().is_some(){self.inverse_phase=102}
                        q
                    }else{
                        let selection::Item::ReplaceHandle(n,h)=item else{return Err(invalid().into())};
                        let src=selection::handle_src(b,n,h);
                        let pp=&mut self.hd[0];
                        let q=protocol::retained_routed!(self.flight,effect,recover,ADV,inner,child_max,None,work,|reply|
                            pp.advance_into(src,inner,child_max,&mut effect.nested(child(g,1)),reply),
                            pp.recover_advance_into(src,inner,child_max,&mut effect.nested(child(g,1)),reply)
                        ).map_err(RetirementPollExit::from)?.progress();
                        stalled(q,pp.value().is_some())?;
                        if pp.value().is_some(){self.inverse_phase=102}
                        q
                    };
                    moved!(self,q);p=paid(q,1);work+=1;
                },
                102=>{
                    let l=Self::sel_leaf(sp)?;
                    let item=self.sel.as_ref().ok_or_else(invalid)?.inverse_item(l,m.get(),b.get());
                    let q=if self.ck<2{
                        let mut v=None;
                        let slot=5-usize::from(self.ck);
                        let q=native_child(effect,&mut work,|e,r|self.t[slot].take_into(&mut v,&mut e.nested(child(g,size_of::<Puzzle2dMutation>())),r))??.progress();
                        self.hold[usize::from(self.ck)]=Some(v.ok_or_else(invalid)?);
                        q
                    }else{
                        let mut v=None;
                        let q=native_child(effect,&mut work,|e,r|self.hd[0].take_into(&mut v,&mut e.nested(child(g,size_of::<Puzzle2dMutation>())),r))??.progress();
                        self.holdh=Some(v.ok_or_else(invalid)?);
                        q
                    };
                    moved!(self,q);p=paid(q,size_of::<Puzzle2dMutation>());work+=1;
                    self.sk=self.ck;
                    self.ck+=1;
                    if self.ck>=selection::Sel::clones(item){
                        let first=self.hold[0].take();let second=self.hold[1].take();let handle=self.holdh.take();
                        let s=self.sel.as_mut().ok_or_else(invalid)?;
                        s.put_inverse(self.rows.as_mut().ok_or_else(invalid)?,l,m.get(),b.get(),item,first,second,handle);
                        self.ck=0;
                        if s.done>=s.irows{self.inverse_done=true;return Ok(RetainedCloneStep::Complete(p))}
                        self.inverse_phase=103;
                    }else{self.inverse_phase=103}
                },
                103=>{
                    let which=usize::from(self.sk);
                    let step=if which<2{field_close(&mut self.t[5-which],&mut self.flight,CT,None,body,effect,recover,&mut work)?}else{field_close(&mut self.hd[0],&mut self.flight,CH,None,body,effect,recover,&mut work)?};
                    p=step.progress();
                    let empty=if which<2{self.t[5-which].terminal_is_empty()}else{self.hd[0].terminal_is_empty()};
                    if empty{if which<2{self.t[5-which]=Default::default()}else{self.hd[0]=Default::default()}self.inverse_phase=101}
                },
                50=>{
                    work+=1;
                    let at=self.at.ok_or_else(invalid)?;
                    self.scan=self.scan.checked_sub(1).ok_or_else(invalid)?;
                    let a=b.get().edges.get(self.scan).ok_or_else(invalid)?;
                    if (sp.cascade.ok_or_else(invalid)?.touches)(m.get(),b.get(),at,a){self.cur=self.scan;self.sub=Self::first_sub(a);self.inverse_phase=51}
                },
                51=>{
                    let q=if self.sub<2{
                        let src=cascades::edge_id(b,self.cur);
                        let pp=&mut self.t[CSETI];
                        let q=protocol::retained_routed!(self.flight,effect,recover,ADV,inner,child_max,None,work,|reply|
                            pp.advance_into(src,inner,child_max,&mut effect.nested(child(g,1)),reply),
                            pp.recover_advance_into(src,inner,child_max,&mut effect.nested(child(g,1)),reply)
                        ).map_err(RetirementPollExit::from)?.progress();
                        stalled(q,pp.value().is_some())?;
                        if pp.value().is_some(){self.inverse_phase=52}
                        q
                    }else{
                        let src=cascades::edge_row(b,self.cur);
                        let pp=&mut self.ra[0];
                        let q=protocol::retained_routed!(self.flight,effect,recover,ADV,inner,child_max,None,work,|reply|
                            pp.advance_into(src,inner,child_max,&mut effect.nested(child(g,1)),reply),
                            pp.recover_advance_into(src,inner,child_max,&mut effect.nested(child(g,1)),reply)
                        ).map_err(RetirementPollExit::from)?.progress();
                        stalled(q,pp.value().is_some())?;
                        if pp.value().is_some(){self.inverse_phase=52}
                        q
                    };
                    moved!(self,q);p=paid(q,1);work+=1;
                },
                52=>{
                    let a=b.get().edges.get(self.cur).ok_or_else(invalid)?;
                    let q=if self.sub<2{
                        let mut v=None;
                        let q=native_child(effect,&mut work,|e,r|self.t[CSETI].take_into(&mut v,&mut e.nested(child(g,size_of::<Puzzle2dMutation>())),r))??.progress();
                        cascades::put_flag(self.rows.as_mut().ok_or_else(invalid)?,self.sub,a,v.ok_or_else(invalid)?);
                        q
                    }else{
                        let mut v=None;
                        let q=native_child(effect,&mut work,|e,r|self.ra[0].take_into(&mut v,&mut e.nested(child(g,size_of::<Puzzle2dMutation>())),r))??.progress();
                        cascades::put_connect(self.rows.as_mut().ok_or_else(invalid)?,v.ok_or_else(invalid)?,self.cur);
                        q
                    };
                    moved!(self,q);p=paid(q,size_of::<Puzzle2dMutation>());work+=1;
                    self.inverse_phase=53;
                },
                53=>{
                    let step=if self.sub<2{field_close(&mut self.t[CSETI],&mut self.flight,CT,None,body,effect,recover,&mut work)?}else{field_close(&mut self.ra[0],&mut self.flight,CRA,None,body,effect,recover,&mut work)?};
                    p=step.progress();
                    let empty=if self.sub<2{self.t[CSETI].terminal_is_empty()}else{self.ra[0].terminal_is_empty()};
                    if empty{
                        let at=self.at.ok_or_else(invalid)?;
                        let a=b.get().edges.get(self.cur).ok_or_else(invalid)?;
                        if self.sub<2{self.t[CSETI]=Default::default()}else{self.ra[0]=Default::default()}
                        if self.sub==2{
                            self.picked+=1;
                            if self.picked>=self.n{if self.inverse_fills(sp,m.get(),b.get(),at){return Ok(RetainedCloneStep::Complete(p))}}else{self.inverse_phase=50}
                        }else{
                            self.sub=if self.sub==0&&a.visible.is_some(){1}else{2};
                            self.inverse_phase=51;
                        }
                    }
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
                    moved!(self,q);p=paid(q,1);work+=1;
                },
                21=>{
                    let at=self.at.ok_or_else(invalid)?;
                    let q=fm!(self,sp.ifills.get(self.k).ok_or_else(invalid)?;pp,st=>{
                        let mut v=None;
                        let q=native_child(effect,&mut work,|e,r|pp.take_into(&mut v,&mut e.nested(child(g,size_of::<Puzzle2dMutation>())),r))??.progress();
                        (st.put)(self.rows.as_mut().ok_or_else(invalid)?,m.get(),b.get(),at,v.ok_or_else(invalid)?);
                        q
                    });
                    moved!(self,q);p=paid(q,size_of::<Puzzle2dMutation>());work+=1;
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
    fn take_inverse(&mut self)->Vec<Puzzle2dMutation>{self.rows.take().expect("funded Puzzle2d inverse")}
    fn begin_close(&mut self){self.closing=true;self.mlist.begin_close();self.diagnostic.begin_close();self.d1.begin_close();self.d2.begin_close();self.d3.begin_close();self.d4.begin_close();self.dlive=0}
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
    fn close_demand(&self,c:RetainedMutationCloseContext<'_,Puzzle2dMutation>,body:usize)->Result<RetirementDemand,ValueError>{
        if let Some(i)=self.dgi(){return dg!(self,i,q=>q.close_demand(body))}
        if !self.mlist.terminal_is_empty(){return Ok(self.mlist.close_demand(body)?)}
        if let Some(l)=self.ledger.as_ref(){return semio_framework_value::ErasedSnapshotRetirement::next_demand(l,body)}
        if self.messages.is_some(){return Ok(fixed(size_of::<MutationMessageLedgerRetirement>()+2*size_of::<Vec<MutationMessage>>()))}
        macro_rules! slot{($a:expr,$r:expr)=>{if let Some(f)=$a.iter().find(|f|!f.terminal_is_empty()){return if f.close_started(){f.close_demand(body)}else{Ok(f.begin_close_demand())}}}}
        each_slot!(self,slot);
        if let Some(s)=self.sel.as_ref(){return Ok(RetirementDemand{release_bytes:s.held(),..fixed(size_of::<usize>())})}
        if !self.retirement.is_empty()||self.output.is_some(){return self.retirement.next_owner_demands::<Puzzle2dDiff>(self.output.is_some(),&None,body)}
        if let Some(r)=self.row_close.as_ref(){return if r.terminal_is_empty(){Ok(fixed(2*size_of::<Option<FactoryVectorRetirement<Puzzle2dMutation>>>()))}else{r.demands(c.mutations,body)}}
        if self.rows.is_some(){return Ok(FactoryVectorRetirement::<Puzzle2dMutation>::constructor_demand())}
        Ok(Default::default())
    }
    fn close_work_demand(&self,c:RetainedMutationCloseContext<'_,Puzzle2dMutation>,body:usize)->Result<u64,ValueError>{
        if let Some(i)=self.dgi(){return dg!(self,i,q=>q.close_work_demand(body))}
        if !self.mlist.terminal_is_empty(){return Ok(self.mlist.close_work_demand(body)?)}
        if let Some(ledger)=self.ledger.as_ref(){return semio_framework_value::ErasedSnapshotRetirement::next_computational_work(ledger,body)}
        if self.messages.is_some(){return Ok(1)}
        macro_rules! slot{($a:expr,$r:expr)=>{if let Some(f)=$a.iter().find(|f|!f.terminal_is_empty()){return if f.close_started(){f.close_work_demand(body)}else{Ok(f.begin_close_work_demand())}}}}
        each_slot!(self,slot);
        if self.sel.is_some(){return Ok(1)}
        if !self.retirement.is_empty()||self.output.is_some(){return self.retirement.next_owner_work::<Puzzle2dDiff>(self.output.is_some(),&None,body)}
        if let Some(rows)=self.row_close.as_ref(){return if rows.terminal_is_empty(){Ok(1)}else{rows.close_work_demand(c.mutations,body)}}
        Ok(u64::from(self.rows.is_some()))
    }
    fn requires_original_birth(&self)->bool{
        if !self.flight.idle(){return false}
        if let Some(i)=self.dgi(){return dg!(self,i,q=>q.requires_original_birth())}
        if !self.mlist.terminal_is_empty(){return self.mlist.requires_original_birth()}
        if self.ledger.is_some()||self.messages.is_some(){return false}
        macro_rules! slot{($a:expr,$r:expr)=>{if let Some(f)=$a.iter().find(|f|!f.terminal_is_empty()){return f.close_started()&&f.requires_original_birth()}}}
        each_slot!(self,slot);
        if !self.retirement.is_empty(){return self.retirement.requires_original_birth()}
        self.output.is_none()&&self.row_close.as_ref().is_some_and(FactoryVectorRetirement::requires_original_birth)
    }
    fn requires_original_control(&self)->bool{
        if let Some(loaned)=self.flight.loaned(){return loaned}
        if let Some(i)=self.dgi(){return dg!(self,i,q=>q.requires_original_control())}
        if !self.mlist.terminal_is_empty(){return self.mlist.requires_original_control()}
        if self.ledger.is_some()||self.messages.is_some(){return false}
        macro_rules! slot{($a:expr,$r:expr)=>{if let Some(f)=$a.iter().find(|f|!f.terminal_is_empty()){return f.close_started()&&f.requires_original_control()}}}
        each_slot!(self,slot);
        if !self.retirement.is_empty(){return self.retirement.requires_original_control()}
        self.output.is_none()&&self.row_close.as_ref().is_some_and(FactoryVectorRetirement::requires_original_control)
    }
    fn close_original_birth_step(&mut self,original:&mut OriginalRetirementCloseLoan<'_>,grant:RetainedCloneGrant)->OriginalRetirementPoll{
        if let Some(i)=self.dgi(){return dgm!(self,i,q=>q.close_original_birth_step(original,grant))}
        if !self.mlist.terminal_is_empty(){return self.mlist.close_original_birth_step(original,grant)}
        macro_rules! slot{($a:expr,$r:expr)=>{if let Some(f)=$a.iter_mut().find(|f|!f.terminal_is_empty()){return f.close_original_birth_step(original,grant)}}}
        each_slot!(self,slot);
        if !self.retirement.is_empty(){return self.retirement.step_original_birth(original,grant)}
        self.row_close.as_mut().expect("selected original Puzzle2d inverse rows").close_original_birth_step(original,grant)
    }
    fn close_reply<'r>(&mut self,c:RetainedMutationCloseContext<'_,Puzzle2dMutation>,mut original:Option<&mut OriginalRetirementCloseLoan<'_>>,body:usize,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>,recover:bool)->Result<Done<'r>,ValueError>{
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
            let step=if let Some(i)=self.dgi(){
                if recover{if self.flight.resume(effect,body,0,original.as_deref_mut())?!=CDIAG{return Err(invalid().into())}}else{self.flight.start(effect,CDIAG,body,0,original.as_deref_mut())?;}
                let before=effect.performed_work();
                let mut stored=None;
                let reply=semio_framework_value::retained_clone::OriginalEffectReply::borrow(&mut stored)?;
                drop(match (recover,original){
                    (false,None)=>dgm!(self,i,q=>q.close_into(body,effect,reply)),
                    (true,None)=>dgm!(self,i,q=>q.recover_close_into(body,effect,reply)),
                    (false,Some(loan))=>dgm!(self,i,q=>q.close_original_into(loan,body,effect,reply)),
                    (true,Some(loan))=>dgm!(self,i,q=>q.recover_close_original_into(loan,body,effect,reply)),
                }?);
                work+=effect.performed_work().saturating_sub(before);
                self.flight.settle(&mut stored).ok_or(RetirementPollExit::Pending(0))?.map_err(RetirementPollExit::from)?
            }else if !self.mlist.terminal_is_empty(){
                self.list_close(body,effect,recover,&mut work)?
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
            }else if let Some(f)=self.c.iter_mut().find(|f|!f.terminal_is_empty()){field_close(f,&mut self.flight,CC,original,body,effect,recover,&mut work)?
            }else if let Some(f)=self.nd.iter_mut().find(|f|!f.terminal_is_empty()){field_close(f,&mut self.flight,CN,original,body,effect,recover,&mut work)?
            }else if let Some(f)=self.rg.iter_mut().find(|f|!f.terminal_is_empty()){field_close(f,&mut self.flight,CR,original,body,effect,recover,&mut work)?
            }else if let Some(f)=self.hd.iter_mut().find(|f|!f.terminal_is_empty()){field_close(f,&mut self.flight,CH,original,body,effect,recover,&mut work)?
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
        self.closing&&self.dgi().is_none()&&self.messages.is_none()&&self.ledger.is_none()&&self.t.iter().all(|f|f.terminal_is_empty())&&self.o.iter().all(|f|f.terminal_is_empty())&&self.c.iter().all(|f|f.terminal_is_empty())&&self.nd.iter().all(|f|f.terminal_is_empty())&&self.rg.iter().all(|f|f.terminal_is_empty())&&self.hd.iter().all(|f|f.terminal_is_empty())&&self.ra.iter().all(|f|f.terminal_is_empty())&&self.sel.is_none()&&self.mlist.terminal_is_empty()&&self.output.is_none()&&self.rows.is_none()&&self.row_close.is_none()&&self.retirement.is_empty()
    }
}

impl Drop for Puzzle2dMutationPreparation{fn drop(&mut self){assert!(std::thread::panicking()||self.terminal_is_empty(),"Puzzle2d retained mutation requires exact issuer closure");}}
