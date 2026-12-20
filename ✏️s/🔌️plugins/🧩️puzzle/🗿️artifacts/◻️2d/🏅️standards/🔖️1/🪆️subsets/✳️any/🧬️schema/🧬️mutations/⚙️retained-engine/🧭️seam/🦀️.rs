//! Draft neutral 2D leaf descriptions. Staged only; not mounted or typechecked.
use super::*;
/// 🪆️ One cloned field of a leaf: the slot ordinal of its type, where it is read from the command and the base snapshot, and where its funded clone is written.
pub struct Step<M: 'static,T:'static,O:'static>{
    pub n:usize,
    pub source:for<'a> fn(Ref<'a,M>,Ref<'a,Puzzle2dSnapshot>,usize)->Ref<'a,T>,
    pub put:fn(&mut O,&M,&Puzzle2dSnapshot,usize,T),
    pub when:fn(&M,&Puzzle2dSnapshot,usize)->bool,
}

/// 🧭️ The verdict on the found target: go on, nothing to change, or the nested target is missing.
#[derive(Clone,Copy,PartialEq,Eq)]
pub enum Verdict{Go,Same,Missing}

pub fn always<M>(_:&M,_:&Puzzle2dSnapshot,_:usize)->bool{true}

impl<M:'static,O:'static> Fill<M,O>{
    pub(super) fn when(&self)->fn(&M,&Puzzle2dSnapshot,usize)->bool{match self{Fill::T(s)=>s.when,Fill::O(s)=>s.when,Fill::C(s)=>s.when,Fill::N(s)=>s.when,Fill::R(s)=>s.when,Fill::H(s)=>s.when}}
    pub(super) fn skip(fills:&[Self],from:usize,m:&M,b:&Puzzle2dSnapshot,at:usize)->usize{(from..fills.len()).find(|&i|(fills[i].when())(m,b,at)).unwrap_or(fills.len())}
}

/// 🪆️ The typed clone steps a leaf runs, each owning one field slot of its type.
pub enum Fill<M: 'static,O:'static>{
    T(Step<M,Text,O>),
    O(Step<M,OptText,O>),
    C(Step<M,OptCat,O>),
    N(Step<M,Puzzle2dNode,O>),
    R(Step<M,Puzzle2dTargetRegion,O>),
    H(Step<M,Puzzle2dHandle,O>),
}

/// 🔎️ How the target of a leaf is found: an existing row, a fresh row that is a refusal or a no-op when present, or the document itself.
pub enum Mode<M:'static>{Target,Fresh{fatal:bool},Single,Selection(&'static selection::SelLeaf<M>)}
impl<M:'static> Copy for Mode<M>{}
impl<M:'static> Clone for Mode<M>{fn clone(&self)->Self{*self}}

/// 🧾️ The message of one refusal: a fixed text, or a text around the first target id.
#[derive(Clone,Copy)]
pub enum Msg{Fixed(&'static str),Quoted(&'static str,&'static str),Shaped(&'static str),Parts(&'static [RetainedDiagnosticPart])}

/// 🎯️ Which of the two leaf target ids a refusal names.
pub const NONE:u8=0;pub const A:u8=1;pub const B:u8=2;pub const D:u8=4;pub const N1:u8=8;pub const N2:u8=16;

/// 🎯️ The target ids named by each refusal kind of a leaf.
#[derive(Clone,Copy)]
pub struct Tg{pub invalid:u8,pub missing:u8,pub nested:u8,pub duplicate:u8,pub noop:u8}
pub const TG_A:Tg=Tg{invalid:A,missing:A,nested:A,duplicate:A,noop:A};
pub const TG_NONE:Tg=Tg{invalid:NONE,missing:NONE,nested:NONE,duplicate:NONE,noop:NONE};

/// 🧾️ The identity of one refusal: its level, code, message and targets; the single place that turns it into a diagnostic declaration.
#[derive(Clone,Copy)]
pub struct Reason{pub level:Severity,pub code:&'static str,pub msg:Msg,pub tg:u8}

/// 🔤️ Reads a target id of the command.
pub type Sel<M>=for<'a> fn(&'a M)->&'a Text;

pub(super) fn refusal<M: 'static>(reason:Option<Reason>,sp:&Spec<M>)->Reason{reason.unwrap_or(Reason{level:Severity::Warning,code:"mutation.no-op",msg:sp.noop,tg:sp.tg.noop})}

pub(super) fn refusal_spec(r:Reason)->RetainedDiagnosticSpec{
    match (r.msg,r.tg.count_ones()){
        (Msg::Fixed(t),0)=>RetainedDiagnosticSpec::fixed(r.level,r.code,t),
        (Msg::Fixed(t),_)=>RetainedDiagnosticSpec::with_parts(r.level,r.code,&[RetainedDiagnosticPart::Text(t)]),
        (Msg::Shaped(h),n)=>RetainedDiagnosticSpec::with_parts(r.level,r.code,&[RetainedDiagnosticPart::Text(h),RetainedDiagnosticPart::Detail(n as usize-1),RetainedDiagnosticPart::Text("\"")]),
        (Msg::Parts(p),_)=>RetainedDiagnosticSpec::with_parts(r.level,r.code,p),
        (Msg::Quoted(h,t),_)=>RetainedDiagnosticSpec::with_parts(r.level,r.code,&[RetainedDiagnosticPart::Text(h),RetainedDiagnosticPart::Target(0),RetainedDiagnosticPart::Text(t)]),
    }
}

/// 🌊️ The edges a removal severs: which ones touch the removed row, found one per turn.
pub struct Cascade<M:'static>{
    pub touches:fn(&M,&Puzzle2dSnapshot,usize,&Puzzle2dEdge)->bool,
}

/// 🗺️ The field access of one leaf over the snapshot, the diff and the inverse rows.
pub struct Spec<M:'static>{
    pub mode:Mode<M>,
    pub count:fn(&Puzzle2dSnapshot)->usize,
    pub is_at:fn(&Puzzle2dSnapshot,usize,&M)->bool,
    pub place:fn(&M,&Puzzle2dSnapshot)->usize,
    pub invalid:fn(&M)->Option<&'static str>,
    pub missing:Msg,
    pub nested_missing:Msg,
    pub duplicate:Msg,
    pub noop:Msg,
    pub tg:Tg,
    pub ta:Option<Sel<M>>,
    pub tb:Option<Sel<M>>,
    pub shape:Option<Sel<M>>,
    pub check:fn(&M,&Puzzle2dSnapshot,usize)->Verdict,
    pub open:fn(&mut Puzzle2dDiff,&M,&Puzzle2dSnapshot,usize)->Result<usize,std::collections::TryReserveError>,
    pub open_bytes:usize,
    pub row_bytes:usize,
    pub skeleton:fn(&M,&Puzzle2dSnapshot,usize,&mut Inverse<M>),
    pub ireserve:usize,
    pub cascade:Option<&'static Cascade<M>>,
    pub dfills:&'static [Fill<M,Puzzle2dDiff>],
    pub ifills:&'static [Fill<M,Inverse<M>>],
}


/// Draft 2D selection inverse boundary: each constructor retains its original owned fields.
pub trait Selecting: Sized {
    fn move_node(id: Text, node: &Puzzle2dNode) -> Self;
    fn move_region(id: Text, region: &Puzzle2dTargetRegion) -> Self;
    fn resize_region(id: Text, region: &Puzzle2dTargetRegion) -> Self;
    fn replace_handle(node_id: Text, handle_id: Text, handle: Puzzle2dHandle) -> Self;
}

/// Draft variant-dependent observations; a source reference is borrowed in place.
pub trait Puzzle2dRetained: Selecting + protocol::Mutation<Puzzle2dSnapshot, Diff=Puzzle2dDiff> + semio_framework_value::RetireOwned + Send + Sync + 'static {
    fn leaf(mutation: &Self) -> Option<&'static Spec<Self>>;
    fn connection(mutation: &Self) -> Option<(&Text, &Text, Option<f64>)>;
    fn catalogs(mutation: &Self) -> Option<&Puzzle2dKindCatalogs>;
    fn restore_edge_flag(sub: u8, edge: &Puzzle2dEdge, id: Text) -> Self;
    fn reconnect_edge(edge: Puzzle2dEdge, at: usize) -> Self;
}
