//! 🪜️ Funded Puzzle5d leaves whose diff or inverse grows with the document: the nested grip edits (`AddPartGrip`, `ReplacePartGrip`), the cascading removals (`RemovePartGrip`, `DeletePart`) and `ReplaceKindCatalogs`.
//!
//! Descendant of the retained engine: it adds phases 40 and up to the decision and inverse state machines and works on the engine's own fields. Diagnostics with ids use `RetainedDiagnosticSpec::with_parts`; the severed fasteners grow through two `RetainedFieldList`s filled one fastener per turn.
use super::*;
use crate::standards::v1::subsets::any::schema::diff::{Puzzle5dFastenerRemoval,Puzzle5dGripInsertion,Puzzle5dGripModification,Puzzle5dGripPatch,Puzzle5dGripRemoval,Puzzle5dGripsDelta,Puzzle5dPartRemoval,Puzzle5dGrip2dPatch,Puzzle5dGrip3dPatch};
use crate::standards::v1::subsets::any::schema::document_records::{Puzzle5dFastener,Puzzle5dGrip,Puzzle5dKindCatalogs};
use crate::standards::v1::subsets::any::schema::kind_catalogs::{kind_catalogs_of,split_and_seed_kind_catalogs};
use crate::standards::v1::subsets::any::schema::mutations as mu;
use protocol::{RetainedFieldList,RetainedDiagnosticPart as Part};
use semio_framework_diagnostic::Severity;
macro_rules! xd{($s:ident,$d:ident,$e:expr)=>{match $s.x.dk{0=>{let $d=&mut $s.diagnostic;$e},1=>{let $d=&mut $s.x.d1;$e},_=>{let $d=&mut $s.x.d2;$e}}}}
macro_rules! xdr{($s:ident,$d:ident,$e:expr)=>{match $s.x.dk{0=>{let $d=&$s.diagnostic;$e},1=>{let $d=&$s.x.d1;$e},_=>{let $d=&$s.x.d2;$e}}}}
#[path="🔀️spliced/🦀️.rs"]
mod spliced;

const SCAN_PART:u8=40;const SCAN_GRIP:u8=41;const PROBE:u8=42;const SKEL:u8=43;const COUNT:u8=44;
const ID_A:u8=45;const ID_T:u8=46;const GID_A:u8=47;const GID_T:u8=48;const GRIP_A:u8=49;const GRIP_T:u8=50;
const KIND_A:u8=51;const KIND_T:u8=52;const K2D_A:u8=53;const K2D_T:u8=54;const LAB_A:u8=55;const LAB_T:u8=56;
const L_SCAN:u8=57;const L_ADV:u8=58;const L_DRAIN:u8=59;const CAT_A:u8=61;const CAT_T:u8=62;
const D1_START:u8=70;const D1_ADV:u8=71;const D1_TAKE:u8=72;const D2_START:u8=73;const D2_ADV:u8=74;const D2_TAKE:u8=75;const D0_START:u8=76;const DCLOSE:u8=96;const DRES0:u8=97;const DRES1:u8=98;const DRES2:u8=99;
const I_SKEL:u8=80;const II_A:u8=81;const II_T:u8=82;const IB_A:u8=83;const IB_T:u8=84;const IG_A:u8=85;const IG_T:u8=86;const IR_A:u8=87;const IR_T:u8=88;
const IL_INIT:u8=89;const IL_SCAN:u8=90;const IL_ADV:u8=91;const IL_DRAIN:u8=92;const IL_TAIL:u8=94;const I_CAT:u8=95;
const XG:u8=24;const XC:u8=25;const XO2:u8=26;const XO3:u8=27;const XRL:u8=28;const XCL:u8=29;const XD1:u8=30;const XD2:u8=31;
const CXG:u8=32;const CXC:u8=33;const CXO2:u8=34;const CXO3:u8=35;const CXRL:u8=36;const CXCL:u8=37;const CXD1:u8=38;const CXD2:u8=39;

/// 🧭️ The leaves the listed phases serve.
#[derive(Clone,Copy,PartialEq,Eq)]
pub(super) enum Leaf{Add,Replace,Remove,Delete,Catalogs,Splice,Batch}

/// 🚫️ The refusal or no-op a listed leaf reports, with the ids its message names.
#[derive(Clone,Copy,PartialEq,Eq)]
enum Why{Invariant,PartMissing,GripMissing,GripExists,Unchanged,CatalogsUnchanged}

impl Why{
    fn code(self)->&'static str{match self{Self::Invariant=>"mutation.invariant",Self::PartMissing|Self::GripMissing=>"mutation.target-missing",_=>"mutation.no-op"}}
    fn refuses(self)->bool{matches!(self,Self::Invariant|Self::PartMissing|Self::GripMissing)}
    fn spec(self,leaf:Leaf)->RetainedDiagnosticSpec{
        match self{
            Self::Invariant=>RetainedDiagnosticSpec::fixed(Severity::Fatal,"mutation.invariant","a replacement grip keeps the addressed grip's id"),
            Self::PartMissing=>if leaf==Leaf::Delete{RetainedDiagnosticSpec::with_parts(Severity::Error,"mutation.target-missing",&[Part::Text("part \""),Part::Target(0),Part::Text("\" not found")])}else{RetainedDiagnosticSpec::with_parts(Severity::Error,"mutation.target-missing",&[Part::Text("part-grip \""),Part::Target(0),Part::Text("\" not found")])},
            Self::GripMissing=>RetainedDiagnosticSpec::with_parts(Severity::Error,"mutation.target-missing",&[Part::Text("Grip \""),Part::Target(0),Part::Text("\" not found on part \""),Part::Target(1),Part::Text("\".")]),
            Self::GripExists=>RetainedDiagnosticSpec::with_parts(Severity::Warning,"mutation.no-op",&[Part::Text("Grip \""),Part::Target(0),Part::Text("\" already exists on part \""),Part::Target(1),Part::Text("\".")]),
            Self::Unchanged=>RetainedDiagnosticSpec::fixed(Severity::Warning,"mutation.no-op","no changes to apply"),
            Self::CatalogsUnchanged=>RetainedDiagnosticSpec::fixed(Severity::Warning,"mutation.no-op","Kind catalogs are unchanged."),
        }
    }
    fn arity(self)->u8{match self{Self::PartMissing=>1,Self::GripMissing|Self::GripExists=>2,_=>0}}
    fn start(self)->u8{match self.arity(){1=>D1_START,2=>D2_START,_=>D0_START}}
}

impl Leaf{
    pub(super) fn of(m:&M)->Option<Self>{match m{M::AddPartGrip(_)=>Some(Self::Add),M::ReplacePartGrip(_)=>Some(Self::Replace),M::RemovePartGrip(_)=>Some(Self::Remove),M::DeletePart(_)=>Some(Self::Delete),M::ReplaceKindCatalogs(_)=>Some(Self::Catalogs),M::SpliceSceneRows(_)=>Some(Self::Splice),M::SpliceSceneRowBatch(_)=>Some(Self::Batch),_=>None}}
    pub(super) fn splices(self)->bool{matches!(self,Self::Splice|Self::Batch)}
    fn cascades(self)->bool{matches!(self,Self::Remove|Self::Delete)}
    fn part_head(self)->usize{if self==Self::Delete{size_of::<Puzzle5dPartRemoval>()}else{size_of::<Puzzle5dPartModification>()}}
    fn grip_head(self)->usize{match self{Self::Replace=>size_of::<Puzzle5dGripModification>(),Self::Remove=>size_of::<Puzzle5dGripRemoval>(),_=>size_of::<Puzzle5dGripInsertion>()}}
    fn capacity(self)->usize{match self{Self::Add=>size_of::<Puzzle5dPartModification>()+size_of::<Puzzle5dGripInsertion>(),Self::Replace=>size_of::<Puzzle5dPartModification>()+size_of::<Puzzle5dGripModification>(),Self::Remove=>size_of::<Puzzle5dPartModification>()+size_of::<Puzzle5dGripRemoval>(),Self::Delete=>size_of::<Puzzle5dPartRemoval>(),_=>0}}
}

fn part_id<'a>(m:Ref<'a,M>)->Ref<'a,Text>{match m.get(){M::AddPartGrip(_)=>m.project(410,|m|match m{M::AddPartGrip(p)=>&p.part_id,_=>unreachable!("admitted leaf")}),M::ReplacePartGrip(_)=>m.project(411,|m|match m{M::ReplacePartGrip(p)=>&p.part_id,_=>unreachable!("admitted leaf")}),M::RemovePartGrip(_)=>m.project(412,|m|match m{M::RemovePartGrip(p)=>&p.part_id,_=>unreachable!("admitted leaf")}),_=>m.project(413,|m|match m{M::DeletePart(p)=>&p.id,_=>unreachable!("admitted leaf")})}}
fn grip_id<'a>(m:Ref<'a,M>)->Ref<'a,Text>{match m.get(){M::AddPartGrip(_)=>m.project(420,|m|match m{M::AddPartGrip(p)=>&p.grip.id,_=>unreachable!("admitted leaf")}),M::ReplacePartGrip(_)=>m.project(421,|m|match m{M::ReplacePartGrip(p)=>&p.grip_id,_=>unreachable!("admitted leaf")}),_=>m.project(422,|m|match m{M::RemovePartGrip(p)=>&p.grip_id,_=>unreachable!("admitted leaf")})}}
fn grip_row<'a>(m:Ref<'a,M>)->Ref<'a,Puzzle5dGrip>{match m.get(){M::AddPartGrip(_)=>m.project(430,|m|match m{M::AddPartGrip(p)=>&p.grip,_=>unreachable!("admitted leaf")}),_=>m.project(431,|m|match m{M::ReplacePartGrip(p)=>&p.new_grip,_=>unreachable!("admitted leaf")})}}
fn new_kind<'a>(m:Ref<'a,M>)->Ref<'a,OptText>{m.project(440,|m|match m{M::ReplacePartGrip(p)=>&p.new_grip.grip_kind,_=>unreachable!("admitted leaf")})}
fn new_2d_kind<'a>(m:Ref<'a,M>)->Ref<'a,OptText>{m.project(441,|m|match m{M::ReplacePartGrip(p)=>&p.new_grip.grip_2d.grip_kind,_=>unreachable!("admitted leaf")})}
fn new_label<'a>(m:Ref<'a,M>)->Ref<'a,OptText>{m.project(442,|m|match m{M::ReplacePartGrip(p)=>&p.new_grip.grip_3d.label,_=>unreachable!("admitted leaf")})}
fn new_catalogs<'a>(m:Ref<'a,M>)->Ref<'a,Option<Puzzle5dKindCatalogs>>{m.project(450,|m|match m{M::ReplaceKindCatalogs(p)=>&p.new_catalogs,_=>unreachable!("admitted leaf")})}
fn base_grip<'a>(b:Ref<'a,S>,at:usize,gat:usize)->Ref<'a,Puzzle5dGrip>{b.project(301,|s|&s.parts).project(1000+at,move|v|v.get(at).expect("admitted original row")).project(3000+gat,move|p|p.grips.get(gat).expect("admitted original grip"))}
fn base_part<'a>(b:Ref<'a,S>,at:usize)->Ref<'a,Puzzle5dPart>{b.project(301,|s|&s.parts).project(1000+at,move|v|v.get(at).expect("admitted original row"))}
fn fastener_id<'a>(b:Ref<'a,S>,at:usize)->Ref<'a,Text>{b.project(303,|s|&s.fasteners).project(1000+at,move|v|v.get(at).expect("admitted original row")).project(4000,|f|&f.id)}
fn fastener_row<'a>(b:Ref<'a,S>,at:usize)->Ref<'a,Puzzle5dFastener>{b.project(303,|s|&s.fasteners).project(1000+at,move|v|v.get(at).expect("admitted original row"))}

fn one<T>(row:T)->Result<(Vec<T>,usize),()>{let mut rows=Vec::new();rows.try_reserve_exact(1).map_err(|_|())?;rows.push(row);let bytes=rows.capacity()*size_of::<T>();Ok((rows,bytes))}
fn is_full(joined:&str,part:&str,grip:&str)->bool{joined.len()==part.len()+1+grip.len()&&joined.starts_with(part)&&joined.as_bytes()[part.len()]==b':'&&joined.ends_with(grip)}
fn conn(f:Puzzle5dFastener,tag:usize)->M{M::ConnectGrips(mu::connect_grips::ConnectGrips{id:f.id,source:f.source,target:f.target,fastener_kind:f.fastener_kind,gap:f.gap,shift:f.shift,rise:f.rise,rotation:f.rotation,turn:f.turn,tilt:f.tilt,x:f.x,y:f.y,index:Some(tag)})}
fn removal(id:Text,tag:usize)->Puzzle5dFastenerRemoval{Puzzle5dFastenerRemoval{id,index:tag}}
fn empty_grip()->Puzzle5dGrip{Puzzle5dGrip{id:Text::new(),grip_kind:None,grip_2d:Default::default(),grip_3d:Default::default()}}

/// 🩹️ The scalar grip patch of a replacement and which of its texts changed (bit 1 grip kind, bit 2 board kind, bit 4 label).
fn grip_patch(next:&Puzzle5dGrip,grip:&Puzzle5dGrip)->(Puzzle5dGripPatch,u8){
    let flags=u8::from(next.grip_kind!=grip.grip_kind)|u8::from(next.grip_2d.grip_kind!=grip.grip_2d.grip_kind)<<1|u8::from(next.grip_3d.label!=grip.grip_3d.label)<<2;
    let patch=Puzzle5dGripPatch{
        grip_kind:None,
        grip_2d:Some(Puzzle5dGrip2dPatch{angle:(next.grip_2d.angle!=grip.grip_2d.angle).then_some(next.grip_2d.angle),grip_kind:None,radius:(next.grip_2d.radius!=grip.grip_2d.radius).then_some(next.grip_2d.radius)}).filter(|nested|!nested.is_empty()),
        grip_3d:Some(Puzzle5dGrip3dPatch{position:(next.grip_3d.position!=grip.grip_3d.position).then_some(next.grip_3d.position),direction:(next.grip_3d.direction!=grip.grip_3d.direction).then_some(next.grip_3d.direction),radius:(next.grip_3d.radius!=grip.grip_3d.radius).then_some(next.grip_3d.radius),label:None}).filter(|nested|!nested.is_empty()),
    };
    (patch,flags)
}

fn grips_of(d:&mut Puzzle5dDiff)->Option<&mut Puzzle5dGripsDelta>{d.parts.as_mut()?.modified.first_mut()?.patch.grips.as_mut()}
fn grip_patch_of(d:&mut Puzzle5dDiff)->Option<&mut Puzzle5dGripPatch>{grips_of(d)?.modified.first_mut().map(|r|&mut r.patch)}
fn put_part_id(leaf:Leaf,d:&mut Puzzle5dDiff,v:Text)->bool{
    let Some(parts)=d.parts.as_mut()else{return false};
    if leaf==Leaf::Delete{parts.removed.first_mut().map(|r|r.id=v).is_some()}else{parts.modified.first_mut().map(|r|r.id=v).is_some()}
}
fn put_grip_id(leaf:Leaf,d:&mut Puzzle5dDiff,v:Text)->bool{
    let Some(grips)=grips_of(d)else{return false};
    if leaf==Leaf::Remove{grips.removed.first_mut().map(|r|r.id=v).is_some()}else{grips.modified.first_mut().map(|r|r.id=v).is_some()}
}
fn put_grip(d:&mut Puzzle5dDiff,v:Puzzle5dGrip)->bool{grips_of(d).and_then(|g|g.inserted.first_mut()).map(|r|r.row=v).is_some()}
fn put_kind(d:&mut Puzzle5dDiff,v:OptText)->bool{grip_patch_of(d).map(|p|p.grip_kind=Some(v)).is_some()}
fn put_2d_kind(d:&mut Puzzle5dDiff,v:OptText)->bool{grip_patch_of(d).map(|p|p.grip_2d.get_or_insert_with(Default::default).grip_kind=Some(v)).is_some()}
fn put_label(d:&mut Puzzle5dDiff,v:OptText)->bool{grip_patch_of(d).map(|p|p.grip_3d.get_or_insert_with(Default::default).label=Some(v)).is_some()}

/// 🪜️ The state of the listed phases: the extra field slots, the two growing lists and the scan counters.
pub(super) struct Slots{
    grip:RetainedFieldPreparation<Puzzle5dGrip>,
    cats:RetainedFieldPreparation<Option<Puzzle5dKindCatalogs>>,
    o2:RetainedFieldPreparation<OptText>,
    o3:RetainedFieldPreparation<OptText>,
    rems:Option<RetainedFieldList<Text,Puzzle5dFastenerRemoval>>,
    conns:Option<RetainedFieldList<Puzzle5dFastener,M>>,
    d1:RetainedDiagnosticPreparation<1>,
    d2:RetainedDiagnosticPreparation<2>,
    gat:Option<usize>,
    count:usize,
    next:Option<usize>,
    flags:u8,
    why:Option<Why>,
    dk:u8,
    dclosing:bool,
    begun:bool,
    s:spliced::SSlots,
}

impl Default for Slots{
    fn default()->Self{Self{grip:Default::default(),cats:Default::default(),o2:Default::default(),o3:Default::default(),rems:None,conns:None,d1:Default::default(),d2:Default::default(),gat:None,count:0,next:None,flags:0,why:None,dk:0,dclosing:false,begun:false,s:Default::default()}}
}

/// 🪢️ Settles one growing list of the close ladder under the issuer's grant.
fn list_close<T:semio_framework_value::retained_clone::RetainedClone,R:semio_framework_value::RetireOwned>(list:&mut RetainedFieldList<T,R>,flight:&mut Flight,route:u8,mut original:Option<&mut OriginalRetirementCloseLoan<'_>>,body:usize,effect:&mut RetainedAllocationEffect<'_>,recover:bool,work:&mut u128)->Result<RetainedCloneStep,RetirementPollExit>{
    if recover{if flight.resume(effect,body,0,original.as_deref_mut())?!=route{return Err(invalid().into())}}else{flight.start(effect,route,body,0,original.as_deref_mut())?;}
    let before=effect.performed_work();
    let mut stored=None;
    let slot=semio_framework_value::retained_clone::OriginalEffectReply::borrow(&mut stored)?;
    drop(list.close_reply(original,body,effect,slot,recover)?);
    *work+=effect.performed_work().saturating_sub(before);
    flight.settle(&mut stored).ok_or(RetirementPollExit::Pending(0))?.map_err(Into::into)
}

impl Puzzle5dMutationPreparation{
    fn x_touches(leaf:Leaf,m:&M,b:&S,at:usize,gat:Option<usize>,index:usize)->bool{
        let Some(f)=b.fasteners.get(index)else{return false};
        match (leaf,m){
            (Leaf::Remove,M::RemovePartGrip(p))=>is_full(&f.source,&p.part_id,&p.grip_id)||is_full(&f.target,&p.part_id,&p.grip_id),
            (Leaf::Delete,M::DeletePart(p))=>b.parts.get(at).is_some_and(|part|part.grips.iter().any(|g|is_full(&f.source,&p.id,&g.id)||is_full(&f.target,&p.id,&g.id))),
            _=>{let _=gat;false}
        }
    }
    fn x_leaf(m:&M)->Result<Leaf,ValueError>{Leaf::of(m).ok_or_else(unsupported)}
    fn x_chain(leaf:Leaf,flags:u8,done:u8)->Option<u8>{
        let order:&[u8]=match leaf{Leaf::Add=>&[ID_A,GRIP_A],Leaf::Replace=>&[ID_A,GID_A,KIND_A,K2D_A,LAB_A],Leaf::Remove=>&[ID_A,GID_A],Leaf::Delete=>&[ID_A],_=>&[]};
        let enabled=|phase:u8|match phase{KIND_A=>flags&1!=0,K2D_A=>flags&2!=0,LAB_A=>flags&4!=0,_=>true};
        order.iter().position(|&x|x==done).and_then(|k|order[k+1..].iter().copied().find(|&x|enabled(x)))
    }
    fn x_first(leaf:Leaf)->u8{match leaf{Leaf::Catalogs=>CAT_A,_=>ID_A}}
    fn x_next(&self,leaf:Leaf,done:u8)->Option<u8>{Self::x_chain(leaf,self.x.flags,done).or_else(||(leaf.cascades()&&self.x.count>0).then_some(L_SCAN))}
    fn x_refuse(&mut self,why:Why)->u8{self.x.why=Some(why);if why.refuses(){self.reason=Some(why.code())}else{*self.output=Some(Puzzle5dDiff::default())}why.start()}
    fn x_inverts(&self,leaf:Leaf)->bool{match leaf{Leaf::Add|Leaf::Catalogs=>true,Leaf::Replace|Leaf::Remove=>self.x.gat.is_some(),Leaf::Delete=>self.at.is_some(),Leaf::Splice|Leaf::Batch=>true}}

    /// 🎟️ The quote of one listed decision turn.
    pub(super) fn x_decision_demand(&self,m:Ref<'_,M>,b:Ref<'_,S>,body:usize,max:u64)->Result<RetirementDemand,ValueError>{
        if Leaf::of(m.get()).is_some_and(Leaf::splices){return self.s_decision_quote(m,b,body,max).map(|(d,_)|d)}
        let leaf=Self::x_leaf(m.get())?;
        let inner=body.saturating_sub(1).max(CHILD_BODY_FLOOR);
        let child_max=max.saturating_sub(1);
        let scan=||fixed(2*size_of::<usize>());
        let at=self.at.unwrap_or(0);
        let src=|phase:u8|->Result<RetirementDemand,ValueError>{Ok(match phase{
            ID_A=>nested(self.did.demand(part_id(m),inner,child_max)?,1)?,
            GID_A=>nested(self.da.demand(grip_id(m),inner,child_max)?,1)?,
            GRIP_A=>nested(self.x.grip.demand(grip_row(m),inner,child_max)?,1)?,
            KIND_A=>nested(self.dval.demand(new_kind(m),inner,child_max)?,1)?,
            K2D_A=>nested(self.x.o2.demand(new_2d_kind(m),inner,child_max)?,1)?,
            LAB_A=>nested(self.x.o3.demand(new_label(m),inner,child_max)?,1)?,
            CAT_A=>nested(self.x.cats.demand(new_catalogs(m),inner,child_max)?,1)?,
            _=>return Err(invalid()),
        })};
        Ok(match self.decision_phase{
            0|PROBE=>fixed(2*size_of::<bool>()),
            SCAN_PART|SCAN_GRIP|COUNT|L_SCAN=>scan(),
            SKEL=>RetirementDemand{capacity_bytes:leaf.capacity(),..fixed(size_of::<Puzzle5dDiff>()+leaf.part_head())},
            ID_A|GID_A|GRIP_A|KIND_A|K2D_A|LAB_A|CAT_A=>src(self.decision_phase)?,
            ID_T=>nested(self.did.exchange_demand()?,leaf.part_head())?,
            GID_T=>nested(self.da.exchange_demand()?,leaf.grip_head())?,
            GRIP_T=>nested(self.x.grip.exchange_demand()?,leaf.grip_head())?,
            KIND_T=>nested(self.dval.exchange_demand()?,leaf.grip_head())?,
            K2D_T=>nested(self.x.o2.exchange_demand()?,leaf.grip_head())?,
            LAB_T=>nested(self.x.o3.exchange_demand()?,leaf.grip_head())?,
            CAT_T=>nested(self.x.cats.exchange_demand()?,size_of::<Puzzle5dDiff>())?,
            L_ADV=>{let list=self.x.rems.as_ref().ok_or_else(invalid)?;let s=if list.needs_source(){Some(fastener_id(b,self.x.next.ok_or_else(invalid)?))}else{None};nested(list.demand(s,inner,child_max)?,1)?},
            L_DRAIN=>fixed(size_of::<Puzzle5dFastenersDelta>()),
            D1_START|D2_START=>RetainedDiagnosticPreparation::<0>::start_demand(),
            D0_START=>RetainedDiagnosticPreparation::<0>::start_demand(),
            D1_ADV=>self.x.d1.demand([part_id(m)],body,max)?,
            D2_ADV=>self.x.d2.demand([grip_id(m),part_id(m)],body,max)?,
            D1_TAKE|D2_TAKE=>RetainedDiagnosticPreparation::<0>::take_into_demand(),
            DCLOSE=>if self.x.dclosing{xdr!(self,d,d.close_demand(body)?)}else{fixed(15*size_of::<bool>())},
            DRES0|DRES1|DRES2=>RetirementDemand{capacity_bytes:size_of::<MutationMessage>(),..fixed(size_of::<Vec<MutationMessage>>())},
            11=>self.diagnostic.demand([],body,max)?,
            12=>RetainedDiagnosticPreparation::<0>::take_into_demand(),
            _=>return Err(invalid()),
        })
    }
    /// ⏱️ The work of one listed decision turn.
    pub(super) fn x_decision_work_demand(&self,m:Ref<'_,M>,b:Ref<'_,S>,body:usize,max:u64)->Result<u64,ValueError>{
        if Leaf::of(m.get()).is_some_and(Leaf::splices){let (_,w)=self.s_decision_quote(m,b,body,max)?;return Ok(if w>0&&w<=max{w}else{0})}
        self.x_decision_demand(m,b,body,max)?;
        let inner=body.saturating_sub(1).max(CHILD_BODY_FLOOR);
        let child_max=max.saturating_sub(1);
        let work=match self.decision_phase{
            ID_A=>self.did.advance_work_demand(part_id(m),inner,child_max)?.checked_add(1),
            GID_A=>self.da.advance_work_demand(grip_id(m),inner,child_max)?.checked_add(1),
            GRIP_A=>self.x.grip.advance_work_demand(grip_row(m),inner,child_max)?.checked_add(1),
            KIND_A=>self.dval.advance_work_demand(new_kind(m),inner,child_max)?.checked_add(1),
            K2D_A=>self.x.o2.advance_work_demand(new_2d_kind(m),inner,child_max)?.checked_add(1),
            LAB_A=>self.x.o3.advance_work_demand(new_label(m),inner,child_max)?.checked_add(1),
            CAT_A=>self.x.cats.advance_work_demand(new_catalogs(m),inner,child_max)?.checked_add(1),
            ID_T|GID_T|GRIP_T|KIND_T|K2D_T|LAB_T|CAT_T=>Some(2),
            L_ADV=>{let list=self.x.rems.as_ref().ok_or_else(invalid)?;let s=if list.needs_source(){Some(fastener_id(b,self.x.next.ok_or_else(invalid)?))}else{None};list.work_demand(s,inner,child_max)?.checked_add(1)},
            D1_ADV=>Some(self.x.d1.advance_work_demand([part_id(m)],body,max)?),
            D2_ADV=>Some(self.x.d2.advance_work_demand([grip_id(m),part_id(m)],body,max)?),
            D1_TAKE=>Some(self.x.d1.take_work_demand()?),
            D2_TAKE=>Some(self.x.d2.take_work_demand()?),
            11=>Some(self.diagnostic.advance_work_demand([],body,max)?),
            12=>Some(self.diagnostic.take_work_demand()?),
            DCLOSE=>if self.x.dclosing{Some(xdr!(self,d,d.close_work_demand(body)?))}else{Some(1)},
            _=>Some(1),
        }.ok_or_else(invalid)?;
        Ok(if work>0&&work<=max{work}else{0})
    }

    /// 🪜️ One listed decision turn.
    pub(super) fn x_decide_reply<'r>(&mut self,m:Ref<'_,M>,b:Ref<'_,S>,body:usize,max:u64,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>,recover:bool)->Result<Done<'r>,ValueError>{
        if Leaf::of(m.get()).is_some_and(Leaf::splices){return self.s_decision_reply(m,b,body,max,effect,reply,recover)}
        let start=effect.performed_work();
        let g=effect.grant();
        let mut work=0;
        let result=(||->Result<RetainedCloneStep,RetirementPollExit>{
            let d=if recover{Default::default()}else{
                let d=self.x_decision_demand(m,b,body,max)?;
                if !retained_clone_grant_admits(g,d)||self.x_decision_work_demand(m,b,body,max)?==0{return Ok(RetainedCloneStep::Progress(Default::default()))}
                d
            };
            let leaf=Self::x_leaf(m.get())?;
            let inner=body.saturating_sub(1).max(CHILD_BODY_FLOOR);
            let child_max=max.saturating_sub(1);
            let mut p=progress(d);
            macro_rules! advance{($slot:expr,$route:ident,$src:expr,$next:expr)=>{{
                let q=protocol::retained_routed!(self.flight,effect,recover,$route,inner,child_max,None,work,|reply|
                    $slot.advance_into($src,inner,child_max,&mut effect.nested(child(g,1)),reply),
                    $slot.recover_advance_into($src,inner,child_max,&mut effect.nested(child(g,1)),reply)
                ).map_err(RetirementPollExit::from)?.progress();
                stalled(q,$slot.value().is_some())?;p=paid(q,1);work+=1;
                if $slot.value().is_some(){self.decision_phase=$next}
            }}}
            macro_rules! take{($slot:expr,$put:expr,$head:expr,$done:expr)=>{{
                let mut v=None;
                let head=$head;
                let q=native_child(effect,&mut work,|e,r|$slot.take_into(&mut v,&mut e.nested(child(g,head)),r))??.progress();
                if !($put)(self.diff()?,v.ok_or_else(invalid)?){return Err(invalid().into())}
                p=paid(q,head);work+=1;
                match self.x_next(leaf,$done){Some(next)=>{self.cursor=0;self.decision_phase=next},None=>{self.decision_done=true;return Ok(RetainedCloneStep::Complete(p))}}
            }}}
            macro_rules! diagnose{($prep:expr,$route:ident,$take:ident,$targets:expr,$next:expr)=>{{
                let s=protocol::retained_routed!(self.flight,effect,recover,$route,body,max,None,work,|reply|
                    $prep.advance_into($targets,body,max,effect,reply),
                    $prep.recover_advance_into($targets,body,max,effect,reply)
                ).map_err(RetirementPollExit::from)?;
                p=s.progress();
                if matches!(s,RetainedCloneStep::Complete(_)){self.decision_phase=$next}
            }}}
            macro_rules! taken{($prep:expr,$k:expr)=>{{
                let turn=$prep.take_into(self.messages.as_mut().ok_or_else(invalid)?,g);
                work+=turn.work;
                p=turn.result.map_err(RetirementPollExit::from)?.ok_or_else(invalid)?;
                self.x.dk=$k;self.x.dclosing=false;
                self.decision_phase=DCLOSE;
            }}}
            let why=self.x.why;
            match self.decision_phase{
                0=>{
                    work+=1;
                    self.decision_phase=match m.get(){M::ReplacePartGrip(r) if r.new_grip.id!=r.grip_id=>self.x_refuse(Why::Invariant),_=>Self::x_first_scan(leaf)};
                },
                SCAN_PART=>{
                    work+=1;
                    let key=match m.get(){M::AddPartGrip(r)=>&r.part_id,M::ReplacePartGrip(r)=>&r.part_id,M::RemovePartGrip(r)=>&r.part_id,M::DeletePart(r)=>&r.id,_=>return Err(unsupported().into())};
                    match b.get().parts.get(self.cursor){
                        None=>self.decision_phase=self.x_refuse(Why::PartMissing),
                        Some(row)=>if &row.id==key{self.at=Some(self.cursor);self.cursor=0;self.x.count=0;self.decision_phase=if leaf==Leaf::Delete{COUNT}else{SCAN_GRIP}}else{self.cursor+=1},
                    }
                },
                SCAN_GRIP=>{
                    work+=1;
                    let key=match m.get(){M::AddPartGrip(r)=>&r.grip.id,M::ReplacePartGrip(r)=>&r.grip_id,M::RemovePartGrip(r)=>&r.grip_id,_=>return Err(unsupported().into())};
                    let part=b.get().parts.get(self.at.ok_or_else(invalid)?).ok_or_else(invalid)?;
                    match part.grips.get(self.cursor){
                        None=>self.decision_phase=if leaf==Leaf::Add{self.cursor=0;SKEL}else{self.x_refuse(Why::GripMissing)},
                        Some(grip)=>if &grip.id==key{
                            match leaf{
                                Leaf::Add=>self.decision_phase=self.x_refuse(Why::GripExists),
                                Leaf::Replace=>{self.x.gat=Some(self.cursor);self.decision_phase=PROBE},
                                _=>{self.x.gat=Some(self.cursor);self.cursor=0;self.decision_phase=COUNT},
                            }
                        }else{self.cursor+=1},
                    }
                },
                PROBE=>{
                    work+=1;
                    let (M::ReplacePartGrip(r),Some(at),Some(gat))=(m.get(),self.at,self.x.gat)else{return Err(invalid().into())};
                    let grip=b.get().parts.get(at).and_then(|part|part.grips.get(gat)).ok_or_else(invalid)?;
                    let (patch,flags)=grip_patch(&r.new_grip,grip);
                    self.x.flags=flags;
                    self.decision_phase=if flags==0&&patch.is_empty(){self.x_refuse(Why::Unchanged)}else{SKEL};
                },
                COUNT=>{
                    work+=1;
                    if self.cursor>=b.get().fasteners.len(){self.cursor=0;self.decision_phase=SKEL}
                    else{if Self::x_touches(leaf,m.get(),b.get(),self.at.ok_or_else(invalid)?,self.x.gat,self.cursor){self.x.count+=1}self.cursor+=1}
                },
                SKEL=>{
                    work+=1;
                    let at=self.at.ok_or_else(invalid)?;
                    let allocated=Self::x_skeleton(leaf,m.get(),b.get(),at,self.x.gat);
                    let Ok((diff,bytes))=allocated else{return Err(ValueError::literal(ValueRefusalKind::AllocationFailed,"Puzzle5d diff row allocation refused").with_retained_progress(p).into())};
                    p.retained_capacity_bytes=bytes;
                    *self.output=Some(diff);
                    if !p.fits(g){return Err(ValueError::literal(ValueRefusalKind::AllocationFailed,"Puzzle5d diff row allocation refused").with_retained_progress(p).into())}
                    if leaf.cascades()&&self.x.count>0{self.x.rems=Some(RetainedFieldList::new(self.x.count))}
                    self.cursor=0;
                    self.decision_phase=Self::x_first(leaf);
                },
                ID_A=>advance!(self.did,DID,part_id(m),ID_T),
                ID_T=>take!(self.did,|d:&mut Puzzle5dDiff,v|put_part_id(leaf,d,v),leaf.part_head(),ID_A),
                GID_A=>advance!(self.da,DA,grip_id(m),GID_T),
                GID_T=>take!(self.da,|d:&mut Puzzle5dDiff,v|put_grip_id(leaf,d,v),leaf.grip_head(),GID_A),
                GRIP_A=>advance!(self.x.grip,XG,grip_row(m),GRIP_T),
                GRIP_T=>take!(self.x.grip,put_grip,leaf.grip_head(),GRIP_A),
                KIND_A=>advance!(self.dval,DVAL,new_kind(m),KIND_T),
                KIND_T=>take!(self.dval,put_kind,leaf.grip_head(),KIND_A),
                K2D_A=>advance!(self.x.o2,XO2,new_2d_kind(m),K2D_T),
                K2D_T=>take!(self.x.o2,put_2d_kind,leaf.grip_head(),K2D_A),
                LAB_A=>advance!(self.x.o3,XO3,new_label(m),LAB_T),
                LAB_T=>take!(self.x.o3,put_label,leaf.grip_head(),LAB_A),
                L_SCAN=>{
                    work+=1;
                    if self.cursor>=b.get().fasteners.len(){return Err(invalid().into())}
                    if Self::x_touches(leaf,m.get(),b.get(),self.at.ok_or_else(invalid)?,self.x.gat,self.cursor){self.x.next=Some(self.cursor);self.decision_phase=L_ADV}
                    self.cursor+=1;
                },
                L_ADV=>{
                    let list=self.x.rems.as_mut().ok_or_else(invalid)?;
                    let source=if list.needs_source(){Some(fastener_id(b,self.x.next.ok_or_else(invalid)?))}else{None};let had=source.is_some();let tag=self.x.next.ok_or_else(invalid)?;
                    let q=protocol::retained_routed!(self.flight,effect,recover,XRL,inner,child_max,None,work,|reply|
                        list.advance_reply(source,tag,inner,child_max,&mut effect.nested(child(g,1)),reply,false,None,removal),
                        list.advance_reply(source,tag,inner,child_max,&mut effect.nested(child(g,1)),reply,true,None,removal)
                    ).map_err(RetirementPollExit::from)?.progress();
                    work+=1;p=paid(q,1);
                    if had{self.x.begun=true}
                    if self.x.begun&&!list.tag_held(){self.x.next=None;self.x.begun=false}
                    self.decision_phase=if list.is_done(){L_DRAIN}else if self.x.next.is_none(){L_SCAN}else{L_ADV};
                },
                L_DRAIN=>{
                    work+=1;
                    let rows=self.x.rems.as_mut().ok_or_else(invalid)?.take_rows().ok_or_else(invalid)?;
                    self.x.rems=None;
                    self.diff()?.fasteners=Some(Puzzle5dFastenersDelta{removed:rows,..Default::default()});
                    self.decision_done=true;return Ok(RetainedCloneStep::Complete(p))
                },
                CAT_A=>advance!(self.x.cats,XC,new_catalogs(m),CAT_T),
                CAT_T=>{
                    let mut v=None;
                    let q=native_child(effect,&mut work,|e,r|self.x.cats.take_into(&mut v,&mut e.nested(child(g,size_of::<Puzzle5dDiff>())),r))??.progress();
                    let (handle,extra)=split_and_seed_kind_catalogs(v.ok_or_else(invalid)?);
                    p=paid(q,size_of::<Puzzle5dDiff>());work+=1;
                    let base=b.get();
                    if handle.as_ref().map(|h|&h.child_id)==base.kind_catalogs.as_ref().map(|h|&h.child_id)&&extra==base.kind_catalogs_extra{
                        self.decision_phase=self.x_refuse(Why::CatalogsUnchanged);
                    }else{
                        *self.output=Some(Puzzle5dDiff{kind_catalogs:Some(handle),kind_catalogs_extra:Some(extra),..Default::default()});
                        self.decision_done=true;
                        return Ok(RetainedCloneStep::Complete(p))
                    }
                },
                D0_START=>{work+=1;p=self.diagnostic.start(why.ok_or_else(invalid)?.spec(leaf),g)?;self.decision_phase=11},
                D1_START=>{work+=1;p=self.x.d1.start(why.ok_or_else(invalid)?.spec(leaf),g)?;self.decision_phase=D1_ADV},
                D2_START=>{work+=1;p=self.x.d2.start(why.ok_or_else(invalid)?.spec(leaf),g)?;self.decision_phase=D2_ADV},
                11=>diagnose!(self.diagnostic,DDIAG,take,[],DRES0),
                D1_ADV=>diagnose!(self.x.d1,XD1,take,[part_id(m)],DRES1),
                D2_ADV=>diagnose!(self.x.d2,XD2,take,[grip_id(m),part_id(m)],DRES2),
                DRES0=>{work+=1;
                    let mut rows=Vec::new();
                    let reserved=rows.try_reserve_exact(1);
                    p.retained_capacity_bytes=rows.capacity()*size_of::<MutationMessage>();
                    *self.messages=Some(rows);
                    if reserved.is_err()||!p.fits(g){return Err(ValueError::literal(ValueRefusalKind::AllocationFailed,"Puzzle5d message list allocation refused").with_retained_progress(p).into())}
                    self.decision_phase=12},
                DRES1=>{work+=1;
                    let mut rows=Vec::new();
                    let reserved=rows.try_reserve_exact(1);
                    p.retained_capacity_bytes=rows.capacity()*size_of::<MutationMessage>();
                    *self.messages=Some(rows);
                    if reserved.is_err()||!p.fits(g){return Err(ValueError::literal(ValueRefusalKind::AllocationFailed,"Puzzle5d message list allocation refused").with_retained_progress(p).into())}
                    self.decision_phase=D1_TAKE},
                DRES2=>{work+=1;
                    let mut rows=Vec::new();
                    let reserved=rows.try_reserve_exact(1);
                    p.retained_capacity_bytes=rows.capacity()*size_of::<MutationMessage>();
                    *self.messages=Some(rows);
                    if reserved.is_err()||!p.fits(g){return Err(ValueError::literal(ValueRefusalKind::AllocationFailed,"Puzzle5d message list allocation refused").with_retained_progress(p).into())}
                    self.decision_phase=D2_TAKE},
                12=>taken!(self.diagnostic,0),
                D1_TAKE=>taken!(self.x.d1,1),
                D2_TAKE=>taken!(self.x.d2,2),
                DCLOSE=>{
                    if !self.x.dclosing{work+=1;xd!(self,d,d.begin_close());self.x.dclosing=true}
                    else{
                        let route=match self.x.dk{0=>DDIAG,1=>XD1,_=>XD2};
                        let s=xd!(self,d,protocol::retained_routed!(self.flight,effect,recover,route,body,max,None,work,|reply|
                            d.close_into(body,effect,reply),
                            d.recover_close_into(body,effect,reply)
                        ).map_err(RetirementPollExit::from)?);
                        p=s.progress();
                        if xdr!(self,d,d.terminal_is_empty()){
                            xd!(self,d,*d=Default::default());
                            self.x.dclosing=false;self.decision_done=true;
                            return Ok(RetainedCloneStep::Complete(p))
                        }
                    }
                },
                _=>return Err(invalid().into()),
            }
            Ok(RetainedCloneStep::Progress(p))
        })();
        conclude(effect,start,result,work,|step|step.progress(),reply)
    }
    fn x_first_scan(leaf:Leaf)->u8{if leaf==Leaf::Catalogs{CAT_A}else{SCAN_PART}}
    fn x_skeleton(leaf:Leaf,m:&M,b:&S,at:usize,gat:Option<usize>)->Result<(Puzzle5dDiff,usize),()>{
        let part=b.parts.get(at).ok_or(())?;
        let wrap=|patch:Puzzle5dPartPatch|one(Puzzle5dPartModification{id:Text::new(),patch});
        let modified=|rows:Vec<Puzzle5dPartModification>|Puzzle5dDiff{parts:Some(Puzzle5dPartsDelta{modified:rows,..Default::default()}),..Default::default()};
        match (leaf,m){
            (Leaf::Add,M::AddPartGrip(p))=>{
                let (inserted,inner)=one(Puzzle5dGripInsertion{index:p.index.map_or(part.grips.len(),|i|i.min(part.grips.len())),row:empty_grip()})?;
                let (rows,outer)=wrap(Puzzle5dPartPatch{grips:Some(Puzzle5dGripsDelta{inserted,..Default::default()}),..Default::default()})?;
                Ok((modified(rows),inner+outer))
            },
            (Leaf::Replace,M::ReplacePartGrip(p))=>{
                let grip=part.grips.get(gat.ok_or(())?).ok_or(())?;
                let (patch,_)=grip_patch(&p.new_grip,grip);
                let (changed,inner)=one(Puzzle5dGripModification{id:Text::new(),patch})?;
                let (rows,outer)=wrap(Puzzle5dPartPatch{grips:Some(Puzzle5dGripsDelta{modified:changed,..Default::default()}),..Default::default()})?;
                Ok((modified(rows),inner+outer))
            },
            (Leaf::Remove,M::RemovePartGrip(_))=>{
                let (removed,inner)=one(Puzzle5dGripRemoval{id:Text::new(),index:gat.ok_or(())?})?;
                let (rows,outer)=wrap(Puzzle5dPartPatch{grips:Some(Puzzle5dGripsDelta{removed,..Default::default()}),..Default::default()})?;
                Ok((modified(rows),inner+outer))
            },
            (Leaf::Delete,M::DeletePart(_))=>{
                let (removed,bytes)=one(Puzzle5dPartRemoval{id:Text::new(),index:at})?;
                Ok((Puzzle5dDiff{parts:Some(Puzzle5dPartsDelta{removed,..Default::default()}),..Default::default()},bytes))
            },
            _=>Err(()),
        }
    }
}

fn put_tail_part_id(row:&mut M,v:Text)->bool{match row{M::RemovePartGrip(p)=>{p.part_id=v;true},M::ReplacePartGrip(p)=>{p.part_id=v;true},M::AddPartGrip(p)=>{p.part_id=v;true},_=>false}}
fn put_tail_grip_id(row:&mut M,v:Text)->bool{match row{M::RemovePartGrip(p)=>{p.grip_id=v;true},M::ReplacePartGrip(p)=>{p.grip_id=v;true},_=>false}}
fn put_tail_grip(row:&mut M,v:Puzzle5dGrip)->bool{match row{M::ReplacePartGrip(p)=>{p.new_grip=v;true},M::AddPartGrip(p)=>{p.grip=v;true},_=>false}}
fn put_tail_part(row:&mut M,v:Puzzle5dPart)->bool{if let M::CreatePart(p)=row{p.part=v;true}else{false}}

/// 🪢️ Settles one diagnostic preparation of the close ladder under the issuer's grant.
fn diagnostic_close<const N:usize>(d:&mut RetainedDiagnosticPreparation<N>,flight:&mut Flight,route:u8,mut original:Option<&mut OriginalRetirementCloseLoan<'_>>,body:usize,effect:&mut RetainedAllocationEffect<'_>,recover:bool,work:&mut u128)->Result<RetainedCloneStep,RetirementPollExit>{
    if recover{if flight.resume(effect,body,0,original.as_deref_mut())?!=route{return Err(invalid().into())}}else{flight.start(effect,route,body,0,original.as_deref_mut())?;}
    let before=effect.performed_work();
    let mut stored=None;
    let reply=semio_framework_value::retained_clone::OriginalEffectReply::borrow(&mut stored)?;
    drop(match (recover,original){
        (false,None)=>d.close_into(body,effect,reply),
        (true,None)=>d.recover_close_into(body,effect,reply),
        (false,Some(loan))=>d.close_original_into(loan,body,effect,reply),
        (true,Some(loan))=>d.recover_close_original_into(loan,body,effect,reply),
    }?);
    *work+=effect.performed_work().saturating_sub(before);
    flight.settle(&mut stored).ok_or(RetirementPollExit::Pending(0))?.map_err(Into::into)
}

impl Puzzle5dMutationPreparation{
    fn x_inv_next(leaf:Leaf,done:u8)->Option<u8>{
        let order:&[u8]=match leaf{Leaf::Add=>&[II_A,IB_A],Leaf::Replace=>&[II_A,IB_A,IG_A],Leaf::Remove=>&[II_A,IG_A],Leaf::Delete=>&[IR_A],_=>&[]};
        order.iter().position(|&x|x==done).and_then(|k|order.get(k+1).copied())
    }
    fn x_tail(leaf:Leaf,at:Option<usize>,gat:Option<usize>)->M{
        match leaf{
            Leaf::Add=>M::RemovePartGrip(mu::remove_part_grip::RemovePartGrip{part_id:Text::new(),grip_id:Text::new()}),
            Leaf::Replace=>M::ReplacePartGrip(mu::replace_part_grip::ReplacePartGrip{part_id:Text::new(),grip_id:Text::new(),new_grip:empty_grip()}),
            Leaf::Remove=>M::AddPartGrip(mu::add_part_grip::AddPartGrip{part_id:Text::new(),grip:empty_grip(),index:gat}),
            Leaf::Delete=>M::CreatePart(mu::create_part::CreatePart{part:Puzzle5dPart::default(),index:at}),
            Leaf::Catalogs|Leaf::Splice|Leaf::Batch=>M::ReplaceKindCatalogs(mu::replace_kind_catalogs::ReplaceKindCatalogs{new_catalogs:None}),
        }
    }
    fn x_tail_row(&mut self)->Result<&mut M,ValueError>{self.rows.as_mut().and_then(|r|r.last_mut()).ok_or_else(invalid)}

    /// 🎟️ The quote of one listed inverse turn.
    pub(super) fn x_inverse_demand(&self,m:Ref<'_,M>,b:Ref<'_,S>,d:Ref<'_,Puzzle5dDiff>,body:usize,max:u64)->Result<RetirementDemand,ValueError>{
        if Leaf::of(m.get()).is_some_and(Leaf::splices){return self.s_inverse_quote(m,b,d,body,max).map(|(q,_)|q)}
        let leaf=Self::x_leaf(m.get())?;
        let inner=body.saturating_sub(1).max(CHILD_BODY_FLOOR);
        let child_max=max.saturating_sub(1);
        let (at,gat)=(self.at.unwrap_or(0),self.x.gat.unwrap_or(0));
        Ok(match self.inverse_phase{
            0=>fixed(2*mutation_head()),
            I_SKEL=>RetirementDemand{capacity_bytes:size_of::<M>(),..fixed(2*mutation_head())},
            IL_TAIL=>{let (len,cap)=self.rows.as_ref().map_or((0,0),|r|(r.len(),r.capacity()));if cap>len{fixed(2*mutation_head())}else{RetirementDemand{capacity_bytes:(cap+1)*size_of::<M>(),release_bytes:cap*size_of::<M>(),..fixed(2*mutation_head())}}},
            II_A=>nested(self.iid.demand(part_id(m),inner,child_max)?,1)?,
            II_T=>nested(self.iid.exchange_demand()?,mutation_head())?,
            IB_A=>nested(self.ib.demand(grip_id(m),inner,child_max)?,1)?,
            IB_T=>nested(self.ib.exchange_demand()?,mutation_head())?,
            IG_A=>nested(self.x.grip.demand(if leaf==Leaf::Replace||leaf==Leaf::Remove{base_grip(b,at,gat)}else{return Err(invalid())},inner,child_max)?,1)?,
            IG_T=>nested(self.x.grip.exchange_demand()?,mutation_head())?,
            IR_A=>nested(self.rpart.demand(base_part(b,at),inner,child_max)?,1)?,
            IR_T=>nested(self.rpart.exchange_demand()?,mutation_head())?,
            IL_INIT|IL_SCAN=>fixed(2*size_of::<usize>()),
            IL_ADV=>{let list=self.x.conns.as_ref().ok_or_else(invalid)?;let s=if list.needs_source(){Some(fastener_row(b,self.x.next.ok_or_else(invalid)?))}else{None};nested(list.demand(s,inner,child_max)?,1)?},
            IL_DRAIN=>fixed(size_of::<Vec<M>>()),
            I_CAT=>RetirementDemand{capacity_bytes:size_of::<M>(),..fixed(2*mutation_head())},
            _=>return Err(invalid()),
        })
    }
    /// ⏱️ The work of one listed inverse turn.
    pub(super) fn x_inverse_work_demand(&self,m:Ref<'_,M>,b:Ref<'_,S>,d:Ref<'_,Puzzle5dDiff>,body:usize,max:u64)->Result<u64,ValueError>{
        if Leaf::of(m.get()).is_some_and(Leaf::splices){let (_,w)=self.s_inverse_quote(m,b,d,body,max)?;return Ok(if w>0&&w<=max{w}else{0})}
        self.x_inverse_demand(m,b,d,body,max)?;
        let leaf=Self::x_leaf(m.get())?;
        let inner=body.saturating_sub(1).max(CHILD_BODY_FLOOR);
        let child_max=max.saturating_sub(1);
        let (at,gat)=(self.at.unwrap_or(0),self.x.gat.unwrap_or(0));
        let work=match self.inverse_phase{
            II_A=>self.iid.advance_work_demand(part_id(m),inner,child_max)?.checked_add(1),
            IB_A=>self.ib.advance_work_demand(grip_id(m),inner,child_max)?.checked_add(1),
            IG_A=>self.x.grip.advance_work_demand(if leaf==Leaf::Replace||leaf==Leaf::Remove{base_grip(b,at,gat)}else{return Err(invalid())},inner,child_max)?.checked_add(1),
            IR_A=>self.rpart.advance_work_demand(base_part(b,at),inner,child_max)?.checked_add(1),
            II_T|IB_T|IG_T|IR_T=>Some(2),
            IL_ADV=>{let list=self.x.conns.as_ref().ok_or_else(invalid)?;let s=if list.needs_source(){Some(fastener_row(b,self.x.next.ok_or_else(invalid)?))}else{None};list.work_demand(s,inner,child_max)?.checked_add(1)},
            _=>Some(1),
        }.ok_or_else(invalid)?;
        Ok(if work<=max{work}else{0})
    }
    /// 🔁️ One listed inverse turn.
    pub(super) fn x_inverse_reply<'r>(&mut self,m:Ref<'_,M>,b:Ref<'_,S>,diff:Ref<'_,Puzzle5dDiff>,body:usize,max:u64,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>,recover:bool)->Result<Done<'r>,ValueError>{
        if Leaf::of(m.get()).is_some_and(Leaf::splices){return self.s_inverse_reply(m,b,diff,body,max,effect,reply,recover)}
        let start=effect.performed_work();
        let g=effect.grant();
        let mut work=0;
        let result=(||->Result<RetainedCloneStep,RetirementPollExit>{
            let d=if recover{Default::default()}else{
                let d=self.x_inverse_demand(m,b,diff,body,max)?;
                if !retained_clone_grant_admits(g,d)||self.x_inverse_work_demand(m,b,diff,body,max)?==0{return Ok(RetainedCloneStep::Progress(Default::default()))}
                d
            };
            let leaf=Self::x_leaf(m.get())?;
            let inner=body.saturating_sub(1).max(CHILD_BODY_FLOOR);
            let child_max=max.saturating_sub(1);
            let (at,gat)=(self.at.unwrap_or(0),self.x.gat.unwrap_or(0));
            let mut p=progress(d);
            macro_rules! advance{($slot:expr,$route:ident,$src:expr,$next:expr)=>{{
                let q=protocol::retained_routed!(self.flight,effect,recover,$route,inner,child_max,None,work,|reply|
                    $slot.advance_into($src,inner,child_max,&mut effect.nested(child(g,1)),reply),
                    $slot.recover_advance_into($src,inner,child_max,&mut effect.nested(child(g,1)),reply)
                ).map_err(RetirementPollExit::from)?.progress();
                stalled(q,$slot.value().is_some())?;p=paid(q,1);work+=1;
                if $slot.value().is_some(){self.inverse_phase=$next}
            }}}
            macro_rules! take{($slot:expr,$put:expr,$done:expr)=>{{
                let mut v=None;
                let q=native_child(effect,&mut work,|e,r|$slot.take_into(&mut v,&mut e.nested(child(g,mutation_head())),r))??.progress();
                if !($put)(self.x_tail_row()?,v.ok_or_else(invalid)?){return Err(invalid().into())}
                p=paid(q,mutation_head());work+=1;
                match Self::x_inv_next(leaf,$done){Some(next)=>self.inverse_phase=next,None=>{self.inverse_done=true;return Ok(RetainedCloneStep::Complete(p))}}
            }}}
            match self.inverse_phase{
                0=>{
                    work+=1;
                    if !leaf.cascades(){*self.rows=Some(Vec::new())}
                    if !self.x_inverts(leaf)||diff.get()==&Puzzle5dDiff::default(){*self.rows=Some(Vec::new());self.inverse_done=true;return Ok(RetainedCloneStep::Complete(p))}
                    self.inverse_phase=match leaf{Leaf::Catalogs=>I_CAT,Leaf::Add|Leaf::Replace=>I_SKEL,_=>if self.x.count>0{IL_INIT}else{IL_TAIL}};
                },
                I_SKEL|IL_TAIL=>{
                    work+=1;
                    let rows=self.rows.get_or_insert_with(Vec::new);
                    let old=rows.capacity()*size_of::<M>();
                    let allocated=rows.try_reserve_exact(1);
                    let new=rows.capacity()*size_of::<M>();
                    if new!=old{p.retained_capacity_bytes=new;p.released_bytes=old}
                    if allocated.is_err()||!p.fits(g){return Err(ValueError::literal(ValueRefusalKind::AllocationFailed,"Puzzle5d inverse row allocation refused").with_retained_progress(p).into())}
                    rows.push(Self::x_tail(leaf,self.at,self.x.gat));
                    self.inverse_phase=if leaf==Leaf::Delete{IR_A}else{II_A};
                },
                II_A=>advance!(self.iid,IID,part_id(m),II_T),
                II_T=>take!(self.iid,put_tail_part_id,II_A),
                IB_A=>advance!(self.ib,IB,grip_id(m),IB_T),
                IB_T=>take!(self.ib,put_tail_grip_id,IB_A),
                IG_A=>advance!(self.x.grip,XG,base_grip(b,at,gat),IG_T),
                IG_T=>take!(self.x.grip,put_tail_grip,IG_A),
                IR_A=>advance!(self.rpart,DRP,base_part(b,at),IR_T),
                IR_T=>take!(self.rpart,put_tail_part,IR_A),
                IL_INIT=>{
                    work+=1;
                    self.x.conns=Some(RetainedFieldList::new(self.x.count));
                    self.cursor=b.get().fasteners.len();self.x.next=None;
                    self.inverse_phase=IL_SCAN;
                },
                IL_SCAN=>{
                    work+=1;
                    if self.cursor==0{return Err(invalid().into())}
                    self.cursor-=1;
                    if Self::x_touches(leaf,m.get(),b.get(),at,self.x.gat,self.cursor){self.x.next=Some(self.cursor);self.inverse_phase=IL_ADV}
                },
                IL_ADV=>{
                    let list=self.x.conns.as_mut().ok_or_else(invalid)?;
                    let source=if list.needs_source(){Some(fastener_row(b,self.x.next.ok_or_else(invalid)?))}else{None};let had=source.is_some();let tag=self.x.next.ok_or_else(invalid)?;
                    let q=protocol::retained_routed!(self.flight,effect,recover,XCL,inner,child_max,None,work,|reply|
                        list.advance_reply(source,tag,inner,child_max,&mut effect.nested(child(g,1)),reply,false,None,conn),
                        list.advance_reply(source,tag,inner,child_max,&mut effect.nested(child(g,1)),reply,true,None,conn)
                    ).map_err(RetirementPollExit::from)?.progress();
                    work+=1;p=paid(q,1);
                    if had{self.x.begun=true}
                    if self.x.begun&&!list.tag_held(){self.x.next=None;self.x.begun=false}
                    self.inverse_phase=if list.is_done(){IL_DRAIN}else if self.x.next.is_none(){IL_SCAN}else{IL_ADV};
                },
                IL_DRAIN=>{
                    work+=1;
                    let rows=self.x.conns.as_mut().ok_or_else(invalid)?.take_rows().ok_or_else(invalid)?;
                    self.x.conns=None;
                    *self.rows=Some(rows);
                    self.inverse_phase=IL_TAIL;
                },
                I_CAT=>{
                    work+=1;
                    let rows=self.rows.get_or_insert_with(Vec::new);
                    let allocated=rows.try_reserve_exact(1);
                    p.retained_capacity_bytes=size_of::<M>();
                    if allocated.is_err()||!p.fits(g){return Err(ValueError::literal(ValueRefusalKind::AllocationFailed,"Puzzle5d inverse row allocation refused").with_retained_progress(p).into())}
                    rows.push(M::ReplaceKindCatalogs(mu::replace_kind_catalogs::ReplaceKindCatalogs{new_catalogs:kind_catalogs_of(&b.get().kind_catalogs,&b.get().kind_catalogs_extra)}));
                    self.inverse_done=true;
                    return Ok(RetainedCloneStep::Complete(p))
                },
                _=>return Err(invalid().into()),
            }
            Ok(RetainedCloneStep::Progress(p))
        })();
        conclude(effect,start,result,work,|step|step.progress(),reply)
    }

    /// 🌱️ The birth work of the listed slots.
    pub(super) fn x_birth_work()->Result<u64,ValueError>{
        let owners=[
            RetainedFieldPreparation::<Puzzle5dGrip>::embedded_birth_work()?,
            RetainedFieldPreparation::<Option<Puzzle5dKindCatalogs>>::embedded_birth_work()?,
            RetainedFieldPreparation::<OptText>::embedded_birth_work()?.checked_mul(2).ok_or_else(invalid)?,
            RetainedFieldList::<Text,Puzzle5dFastenerRemoval>::birth_work()?,
            RetainedFieldList::<Puzzle5dFastener,M>::birth_work()?,
            spliced::SSlots::birth_work()?,
        ];
        owners.into_iter().try_fold(0u64,|work,owner|work.checked_add(owner).ok_or_else(invalid))
    }
    /// 🧹️ Starts the closure of every listed owner.
    pub(super) fn x_begin_close(&mut self){
        self.x.d1.begin_close();self.x.d2.begin_close();self.x.s.begin_close();
        if let Some(l)=self.x.rems.as_mut(){l.begin_close()}
        if let Some(l)=self.x.conns.as_mut(){l.begin_close()}
    }
    /// ✅️ Whether every listed owner is closed.
    pub(super) fn x_terminal_is_empty(&self)->bool{
        self.x.d1.terminal_is_empty()&&self.x.d2.terminal_is_empty()&&self.x.grip.terminal_is_empty()&&self.x.cats.terminal_is_empty()&&self.x.o2.terminal_is_empty()&&self.x.o3.terminal_is_empty()
            &&self.x.rems.as_ref().is_none_or(|l|l.terminal_is_empty())&&self.x.conns.as_ref().is_none_or(|l|l.terminal_is_empty())&&self.x.s.terminal_is_empty()
    }
    /// 🧹️ The next listed closing turn's quote and work, if a listed owner is still open.
    pub(super) fn x_close_quote(&self,body:usize)->Option<Result<(RetirementDemand,u64),ValueError>>{
        macro_rules! diag{($f:ident)=>{if !self.x.$f.terminal_is_empty(){return Some(self.x.$f.close_demand(body).and_then(|d|Ok((d,self.x.$f.close_work_demand(body)?))))}}}
        macro_rules! slot{($f:ident)=>{if !self.x.$f.terminal_is_empty(){return Some(if self.x.$f.close_started(){self.x.$f.close_demand(body).and_then(|d|Ok((d,self.x.$f.close_work_demand(body)?)))}else{Ok((self.x.$f.begin_close_demand(),self.x.$f.begin_close_work_demand()))})}}}
        macro_rules! list{($f:ident)=>{if let Some(l)=self.x.$f.as_ref().filter(|l|!l.terminal_is_empty()){return Some(l.close_demand(body).and_then(|d|Ok((d,l.close_work_demand(body)?))))}}}
        diag!(d1);diag!(d2);slot!(grip);slot!(cats);slot!(o2);slot!(o3);list!(rems);list!(conns);
        self.x.s.close_quote(body)
    }
    /// 🧹️ Whether the listed closure needs the original birth.
    pub(super) fn x_requires_original_birth(&self)->Option<bool>{
        macro_rules! diag{($f:ident)=>{if !self.x.$f.terminal_is_empty(){return Some(self.x.$f.requires_original_birth())}}}
        macro_rules! slot{($f:ident)=>{if !self.x.$f.terminal_is_empty(){return Some(self.x.$f.close_started()&&self.x.$f.requires_original_birth())}}}
        macro_rules! list{($f:ident)=>{if let Some(l)=self.x.$f.as_ref().filter(|l|!l.terminal_is_empty()){return Some(l.requires_original_birth())}}}
        diag!(d1);diag!(d2);slot!(grip);slot!(cats);slot!(o2);slot!(o3);list!(rems);list!(conns);
        self.x.s.requires_original_birth()
    }
    /// 🧹️ Whether the listed closure needs the original control.
    pub(super) fn x_requires_original_control(&self)->Option<bool>{
        macro_rules! diag{($f:ident)=>{if !self.x.$f.terminal_is_empty(){return Some(self.x.$f.requires_original_control())}}}
        macro_rules! slot{($f:ident)=>{if !self.x.$f.terminal_is_empty(){return Some(self.x.$f.close_started()&&self.x.$f.requires_original_control())}}}
        macro_rules! list{($f:ident)=>{if let Some(l)=self.x.$f.as_ref().filter(|l|!l.terminal_is_empty()){return Some(l.requires_original_control())}}}
        diag!(d1);diag!(d2);slot!(grip);slot!(cats);slot!(o2);slot!(o3);list!(rems);list!(conns);
        self.x.s.requires_original_control()
    }
    /// 🧹️ One listed closing turn; `None` when no listed owner is open.
    pub(super) fn x_close_step(&mut self,original:Option<&mut OriginalRetirementCloseLoan<'_>>,body:usize,effect:&mut RetainedAllocationEffect<'_>,recover:bool,work:&mut u128)->Option<Result<RetainedCloneStep,RetirementPollExit>>{
        if !self.x.d1.terminal_is_empty(){return Some(diagnostic_close(&mut self.x.d1,&mut self.flight,CXD1,original,body,effect,recover,work))}
        if !self.x.d2.terminal_is_empty(){return Some(diagnostic_close(&mut self.x.d2,&mut self.flight,CXD2,original,body,effect,recover,work))}
        if !self.x.grip.terminal_is_empty(){return Some(field_close(&mut self.x.grip,&mut self.flight,CXG,original,body,effect,recover,work))}
        if !self.x.cats.terminal_is_empty(){return Some(field_close(&mut self.x.cats,&mut self.flight,CXC,original,body,effect,recover,work))}
        if !self.x.o2.terminal_is_empty(){return Some(field_close(&mut self.x.o2,&mut self.flight,CXO2,original,body,effect,recover,work))}
        if !self.x.o3.terminal_is_empty(){return Some(field_close(&mut self.x.o3,&mut self.flight,CXO3,original,body,effect,recover,work))}
        if let Some(l)=self.x.rems.as_mut().filter(|l|!l.terminal_is_empty()){return Some(list_close(l,&mut self.flight,CXRL,original,body,effect,recover,work))}
        if let Some(l)=self.x.conns.as_mut().filter(|l|!l.terminal_is_empty()){return Some(list_close(l,&mut self.flight,CXCL,original,body,effect,recover,work))}
        self.x.s.close_step(&mut self.flight,original,body,effect,recover,work)
    }
}

impl Puzzle5dMutationPreparation{
    /// 🧹️ One original-birth closing step of a listed owner; `None` when no listed owner is open.
    pub(super) fn x_close_original_birth_step(&mut self,original:&mut OriginalRetirementCloseLoan<'_>,grant:RetainedCloneGrant)->Option<OriginalRetirementPoll>{
        if !self.x.d1.terminal_is_empty(){return Some(self.x.d1.close_original_birth_step(original,grant))}
        if !self.x.d2.terminal_is_empty(){return Some(self.x.d2.close_original_birth_step(original,grant))}
        if !self.x.grip.terminal_is_empty(){return Some(self.x.grip.close_original_birth_step(original,grant))}
        if !self.x.cats.terminal_is_empty(){return Some(self.x.cats.close_original_birth_step(original,grant))}
        if !self.x.o2.terminal_is_empty(){return Some(self.x.o2.close_original_birth_step(original,grant))}
        if !self.x.o3.terminal_is_empty(){return Some(self.x.o3.close_original_birth_step(original,grant))}
        if let Some(l)=self.x.rems.as_mut().filter(|l|!l.terminal_is_empty()){return Some(l.close_original_birth_step(original,grant))}
        if let Some(l)=self.x.conns.as_mut().filter(|l|!l.terminal_is_empty()){return Some(l.close_original_birth_step(original,grant))}
        self.x.s.close_original_birth_step(original,grant)
    }
}
