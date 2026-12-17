//! 🔀️ Funded `SpliceSceneRows` and `SpliceSceneRowBatch`: every edit is applied to a piece table of at most 65 segments per table (a batch holds at most 32 edits and every edit adds at most two segments), so each turn touches a bounded number of segments whatever the table holds. The diff lists only the base rows no segment keeps and the payload rows the segments insert; the inverse replays the piece table to clone the rows every edit removes.
use super::*;
use crate::standards::v1::subsets::any::schema::diff::{Puzzle5dFastenerInsertion,Puzzle5dKindCompatibilityInsertion,Puzzle5dKindCompatibilityKey,Puzzle5dKindCompatibilityRemoval,Puzzle5dPartInsertion};
use crate::standards::v1::subsets::any::schema::document_records::Puzzle5dKindCompatibility;
use mu::splice_scene_row_batch::{SpliceSceneRowBatch as Bat,SCENE_SPLICE_BATCH};
use mu::splice_scene_rows::{SpliceSceneRows as Spl,SCENE_ROW_CHUNK};
use semio_framework_value::{RetireOwned,retained_clone::RetainedClone};

const BASE:usize=usize::MAX;
const SEGS:usize=2*SCENE_SPLICE_BATCH+1;

const D_INIT:u8=0;const D_EDIT:u8=101;const D_K1:u8=102;const D_K2:u8=103;const D_DC:u8=104;const D_APPLY:u8=105;
const D_NEXT:u8=106;const D_RADV:u8=107;const D_RDRAIN:u8=108;const D_IADV:u8=109;const D_IDRAIN:u8=110;
const DG_START:u8=150;const DG_ADV:u8=151;const DG_TAKE:u8=152;const DG_CLOSE:u8=153;const DG_RES:u8=154;
const V_INIT:u8=0;const V_TAB_A:u8=121;const V_TAB_T:u8=122;const V_TABS_INIT:u8=123;const V_TABS_ADV:u8=124;const V_TABS_DRAIN:u8=125;
const V_BEGIN:u8=126;const V_LIST_INIT:u8=127;const V_ADV:u8=128;const V_DRAIN:u8=129;const V_APPLY:u8=130;
const SRL:u8=40;const SIL:u8=41;const SVL:u8=42;const STL:u8=43;const STS:u8=44;
const CSRL:u8=45;const CSIL:u8=46;const CSVL:u8=47;const CSTL:u8=48;const CSTS:u8=49;

/// 🚫️ The refusals of a splice, with the static reasons of the cold path.
#[derive(Clone,Copy,PartialEq,Eq)]
pub(super) enum SWhy{Mismatch,Extent,Overflow,Outside,Duplicate,Disconnect,Batch}

impl SWhy{
    fn spec(self)->RetainedDiagnosticSpec{
        RetainedDiagnosticSpec::fixed(Severity::Fatal,"mutation.invariant",match self{
            Self::Mismatch=>"scene row payload does not match its table",
            Self::Extent=>"scene row splice exceeds its bounded extent",
            Self::Overflow=>"scene row splice overflows its table",
            Self::Outside=>"scene row splice lies outside its table",
            Self::Duplicate=>"scene row splice introduces a duplicate key",
            Self::Disconnect=>"disconnect fasteners before removing their grips",
            Self::Batch=>"scene splice batch exceeds its bounded extent",
        })
    }
}

/// 🧩️ One run of rows: base rows (`edit==BASE`) or the payload rows of one edit.
#[derive(Clone,Copy,Default)]
struct Seg{edit:usize,from:usize,len:usize}

/// 🧩️ The piece table of the three scene tables.
struct Pieces{segs:[[Seg;SEGS];3],n:[usize;3],tot:[usize;3]}

fn put(out:&mut [Seg;SEGS],k:&mut usize,s:Seg)->bool{
    if s.len==0{return true}
    if *k>=SEGS{return false}
    out[*k]=s;*k+=1;true
}

impl Pieces{
    fn new()->Self{Self{segs:[[Seg::default();SEGS];3],n:[0;3],tot:[0;3]}}
    fn reset(&mut self,lens:[usize;3]){for t in 0..3{self.n[t]=usize::from(lens[t]>0);self.tot[t]=lens[t];self.segs[t][0]=Seg{edit:BASE,from:0,len:lens[t]}}}
    fn at(&self,t:usize,pos:usize)->Option<(usize,usize)>{
        let mut a=0;
        for s in &self.segs[t][..self.n[t]]{if pos<a+s.len{return Some((s.edit,s.from+pos-a))}a+=s.len}
        None
    }
    fn splice(&mut self,t:usize,start:usize,del:usize,ins:usize,edit:usize)->bool{
        let end=start+del;
        let mut out=[Seg::default();SEGS];let mut k=0;let mut pos=0;let mut placed=false;
        for s in self.segs[t][..self.n[t]].iter().copied(){
            let (a,b)=(pos,pos+s.len);pos=b;
            if a<start&&!put(&mut out,&mut k,Seg{edit:s.edit,from:s.from,len:b.min(start)-a}){return false}
            if !placed&&b>=start{placed=true;if !put(&mut out,&mut k,Seg{edit,from:0,len:ins}){return false}}
            let r=a.max(end);
            if r<b&&!put(&mut out,&mut k,Seg{edit:s.edit,from:s.from+(r-a),len:b-r}){return false}
        }
        if !placed&&!put(&mut out,&mut k,Seg{edit,from:0,len:ins}){return false}
        self.segs[t]=out;self.n[t]=k;self.tot[t]=self.tot[t]-del+ins;true
    }
    fn kept(&self,t:usize)->usize{self.segs[t][..self.n[t]].iter().filter(|s|s.edit==BASE).map(|s|s.len).sum()}
    fn next_uncovered(&self,t:usize,from:usize,blen:usize)->Option<usize>{
        let mut c=from;
        for s in self.segs[t][..self.n[t]].iter().filter(|s|s.edit==BASE){if c<s.from{break}if c<s.from+s.len{c=s.from+s.len}}
        (c<blen).then_some(c)
    }
    fn next_ins(&self,t:usize,mut si:usize,mut so:usize,mut fp:usize)->Option<(usize,usize,usize)>{
        while si<self.n[t]{
            let s=self.segs[t][si];
            if so>=s.len{si+=1;so=0;continue}
            if s.edit==BASE{fp+=s.len;si+=1;so=0;continue}
            return Some((si,so,fp))
        }
        None
    }
}

fn tbl(s:&Spl)->Option<usize>{
    match s.table.as_str(){
        "parts" if s.fasteners.is_empty()&&s.kind_compatibility.is_empty()=>Some(0),
        "fasteners" if s.parts.is_empty()&&s.kind_compatibility.is_empty()=>Some(1),
        "kindCompatibility" if s.parts.is_empty()&&s.fasteners.is_empty()=>Some(2),
        _=>None,
    }
}
fn ins_len(s:&Spl,t:usize)->usize{match t{0=>s.parts.len(),1=>s.fasteners.len(),_=>s.kind_compatibility.len()}}
fn spl_of(m:&M,e:usize)->Option<&Spl>{match m{M::SpliceSceneRows(p)=>(e==0).then_some(p),M::SpliceSceneRowBatch(p)=>p.edits.get(e),_=>None}}
fn n_of(m:&M)->usize{match m{M::SpliceSceneRows(_)=>1,M::SpliceSceneRowBatch(p)=>p.edits.len(),_=>0}}
fn spl_ref<'a>(m:Ref<'a,M>,e:usize)->Ref<'a,Spl>{
    if matches!(m.get(),M::SpliceSceneRows(_)){m.project(350,|m|match m{M::SpliceSceneRows(p)=>p,_=>unreachable!("admitted leaf")})}
    else{m.project(351,|m|match m{M::SpliceSceneRowBatch(p)=>&p.edits,_=>unreachable!("admitted leaf")}).project(300_000+e,move|v|v.get(e).expect("admitted edit"))}
}
fn table_ref<'a>(m:Ref<'a,M>,e:usize)->Ref<'a,Text>{spl_ref(m,e).project(370,|s|&s.table)}
fn tab_spl(table:Text,_:usize)->Spl{Spl{table,..Default::default()}}
fn same<T>(row:T,_:usize)->T{row}
fn diff_empty(d:&Puzzle5dDiff)->bool{<Puzzle5dDiff as protocol::DiffAlgebra<Puzzle5dSnapshot>>::is_empty(d)}

macro_rules! lists_acc{($r:ident,$i:ident,$v:ident)=>{
    fn rems(s:&SSlots)->&Option<RetainedFieldList<Self::Key,Self::Rem>>{&s.$r}
    fn rems_mut(s:&mut SSlots)->&mut Option<RetainedFieldList<Self::Key,Self::Rem>>{&mut s.$r}
    fn inss(s:&SSlots)->&Option<RetainedFieldList<Self::Row,Self::Ins>>{&s.$i}
    fn inss_mut(s:&mut SSlots)->&mut Option<RetainedFieldList<Self::Row,Self::Ins>>{&mut s.$i}
    fn invs(s:&SSlots)->&Option<RetainedFieldList<Self::Row,Self::Row>>{&s.$v}
    fn invs_mut(s:&mut SSlots)->&mut Option<RetainedFieldList<Self::Row,Self::Row>>{&mut s.$v}
}}
macro_rules! by_tab{($t:expr,$T:ident=>$e:expr)=>{match $t{0=>{type $T=PartsTab;$e},1=>{type $T=FastTab;$e},_=>{type $T=CompTab;$e}}}}

/// 🗂️ The three scene tables behind one interface.
trait Tab{
    type Row:RetainedClone+RetireOwned+Clone+PartialEq;
    type Key:RetainedClone;
    type Rem:RetireOwned;
    type Ins:RetireOwned;
    const T:usize;
    fn blen(b:&S)->usize;
    fn bat(b:&S,i:usize)->Option<&Self::Row>;
    fn pay(s:&Spl)->&Vec<Self::Row>;
    fn pay_mut(s:&mut Spl)->&mut Vec<Self::Row>;
    fn same_key(a:&Self::Row,b:&Self::Row)->bool;
    fn brow<'a>(b:Ref<'a,S>,i:usize)->Ref<'a,Self::Row>;
    fn bkey<'a>(b:Ref<'a,S>,i:usize)->Ref<'a,Self::Key>;
    fn prow<'a>(m:Ref<'a,M>,e:usize,k:usize)->Ref<'a,Self::Row>;
    fn rem_of(k:Self::Key,tag:usize)->Self::Rem;
    fn ins_of(r:Self::Row,tag:usize)->Self::Ins;
    fn delta(d:&mut Puzzle5dDiff,rem:Option<Vec<Self::Rem>>,ins:Option<Vec<Self::Ins>>);
    fn rems(s:&SSlots)->&Option<RetainedFieldList<Self::Key,Self::Rem>>;
    fn rems_mut(s:&mut SSlots)->&mut Option<RetainedFieldList<Self::Key,Self::Rem>>;
    fn inss(s:&SSlots)->&Option<RetainedFieldList<Self::Row,Self::Ins>>;
    fn inss_mut(s:&mut SSlots)->&mut Option<RetainedFieldList<Self::Row,Self::Ins>>;
    fn invs(s:&SSlots)->&Option<RetainedFieldList<Self::Row,Self::Row>>;
    fn invs_mut(s:&mut SSlots)->&mut Option<RetainedFieldList<Self::Row,Self::Row>>;
}

struct PartsTab;struct FastTab;struct CompTab;

impl Tab for PartsTab{
    type Row=Puzzle5dPart;type Key=Text;type Rem=Puzzle5dPartRemoval;type Ins=Puzzle5dPartInsertion;const T:usize=0;
    fn blen(b:&S)->usize{b.parts.len()}
    fn bat(b:&S,i:usize)->Option<&Puzzle5dPart>{b.parts.get(i)}
    fn pay(s:&Spl)->&Vec<Puzzle5dPart>{&s.parts}
    fn pay_mut(s:&mut Spl)->&mut Vec<Puzzle5dPart>{&mut s.parts}
    fn same_key(a:&Puzzle5dPart,b:&Puzzle5dPart)->bool{a.id==b.id}
    fn brow<'a>(b:Ref<'a,S>,i:usize)->Ref<'a,Puzzle5dPart>{b.project(340,|s|&s.parts).project(100_000+i,move|v|v.get(i).expect("admitted original row"))}
    fn bkey<'a>(b:Ref<'a,S>,i:usize)->Ref<'a,Text>{Self::brow(b,i).project(341,|r|&r.id)}
    fn prow<'a>(m:Ref<'a,M>,e:usize,k:usize)->Ref<'a,Puzzle5dPart>{spl_ref(m,e).project(360,|s|&s.parts).project(200_000+k,move|v|v.get(k).expect("admitted payload row"))}
    fn rem_of(id:Text,tag:usize)->Puzzle5dPartRemoval{Puzzle5dPartRemoval{id,index:tag}}
    fn ins_of(row:Puzzle5dPart,tag:usize)->Puzzle5dPartInsertion{Puzzle5dPartInsertion{index:tag,row}}
    fn delta(d:&mut Puzzle5dDiff,rem:Option<Vec<Puzzle5dPartRemoval>>,ins:Option<Vec<Puzzle5dPartInsertion>>){let t=d.parts.get_or_insert_with(Default::default);if let Some(r)=rem{t.removed=r}if let Some(i)=ins{t.inserted=i}}
    lists_acc!(rem0,ins0,inv0);
}
impl Tab for FastTab{
    type Row=Puzzle5dFastener;type Key=Text;type Rem=Puzzle5dFastenerRemoval;type Ins=Puzzle5dFastenerInsertion;const T:usize=1;
    fn blen(b:&S)->usize{b.fasteners.len()}
    fn bat(b:&S,i:usize)->Option<&Puzzle5dFastener>{b.fasteners.get(i)}
    fn pay(s:&Spl)->&Vec<Puzzle5dFastener>{&s.fasteners}
    fn pay_mut(s:&mut Spl)->&mut Vec<Puzzle5dFastener>{&mut s.fasteners}
    fn same_key(a:&Puzzle5dFastener,b:&Puzzle5dFastener)->bool{a.id==b.id}
    fn brow<'a>(b:Ref<'a,S>,i:usize)->Ref<'a,Puzzle5dFastener>{b.project(342,|s|&s.fasteners).project(100_000+i,move|v|v.get(i).expect("admitted original row"))}
    fn bkey<'a>(b:Ref<'a,S>,i:usize)->Ref<'a,Text>{Self::brow(b,i).project(343,|r|&r.id)}
    fn prow<'a>(m:Ref<'a,M>,e:usize,k:usize)->Ref<'a,Puzzle5dFastener>{spl_ref(m,e).project(361,|s|&s.fasteners).project(200_000+k,move|v|v.get(k).expect("admitted payload row"))}
    fn rem_of(id:Text,tag:usize)->Puzzle5dFastenerRemoval{Puzzle5dFastenerRemoval{id,index:tag}}
    fn ins_of(row:Puzzle5dFastener,tag:usize)->Puzzle5dFastenerInsertion{Puzzle5dFastenerInsertion{index:tag,row}}
    fn delta(d:&mut Puzzle5dDiff,rem:Option<Vec<Puzzle5dFastenerRemoval>>,ins:Option<Vec<Puzzle5dFastenerInsertion>>){let t=d.fasteners.get_or_insert_with(Default::default);if let Some(r)=rem{t.removed=r}if let Some(i)=ins{t.inserted=i}}
    lists_acc!(rem1,ins1,inv1);
}
impl Tab for CompTab{
    type Row=Puzzle5dKindCompatibility;type Key=Puzzle5dKindCompatibility;type Rem=Puzzle5dKindCompatibilityRemoval;type Ins=Puzzle5dKindCompatibilityInsertion;const T:usize=2;
    fn blen(b:&S)->usize{b.kind_compatibility.len()}
    fn bat(b:&S,i:usize)->Option<&Puzzle5dKindCompatibility>{b.kind_compatibility.get(i)}
    fn pay(s:&Spl)->&Vec<Puzzle5dKindCompatibility>{&s.kind_compatibility}
    fn pay_mut(s:&mut Spl)->&mut Vec<Puzzle5dKindCompatibility>{&mut s.kind_compatibility}
    fn same_key(a:&Puzzle5dKindCompatibility,b:&Puzzle5dKindCompatibility)->bool{a.source==b.source&&a.target==b.target}
    fn brow<'a>(b:Ref<'a,S>,i:usize)->Ref<'a,Puzzle5dKindCompatibility>{b.project(344,|s|&s.kind_compatibility).project(100_000+i,move|v|v.get(i).expect("admitted original row"))}
    fn bkey<'a>(b:Ref<'a,S>,i:usize)->Ref<'a,Puzzle5dKindCompatibility>{Self::brow(b,i)}
    fn prow<'a>(m:Ref<'a,M>,e:usize,k:usize)->Ref<'a,Puzzle5dKindCompatibility>{spl_ref(m,e).project(362,|s|&s.kind_compatibility).project(200_000+k,move|v|v.get(k).expect("admitted payload row"))}
    fn rem_of(row:Puzzle5dKindCompatibility,tag:usize)->Puzzle5dKindCompatibilityRemoval{Puzzle5dKindCompatibilityRemoval{id:Puzzle5dKindCompatibilityKey{source:row.source,target:row.target},index:tag}}
    fn ins_of(row:Puzzle5dKindCompatibility,tag:usize)->Puzzle5dKindCompatibilityInsertion{Puzzle5dKindCompatibilityInsertion{index:tag,row}}
    fn delta(d:&mut Puzzle5dDiff,rem:Option<Vec<Puzzle5dKindCompatibilityRemoval>>,ins:Option<Vec<Puzzle5dKindCompatibilityInsertion>>){let t=d.kind_compatibility.get_or_insert_with(Default::default);if let Some(r)=rem{t.removed=r}if let Some(i)=ins{t.inserted=i}}
    lists_acc!(rem2,ins2,inv2);
}

fn row_at<'a,T:Tab>(b:&'a S,m:&'a M,edit:usize,idx:usize)->Option<&'a T::Row>{
    if edit==BASE{T::bat(b,idx)}else{spl_of(m,edit).and_then(|s|T::pay(s).get(idx))}
}
fn src<'a,T:Tab>(b:Ref<'a,S>,m:Ref<'a,M>,seg:(usize,usize))->Ref<'a,T::Row>{if seg.0==BASE{T::brow(b,seg.1)}else{T::prow(m,seg.0,seg.1)}}

/// 🔀️ The state of the splice phases: lists, piece table and cursors.
pub(super) struct SSlots{
    tab:RetainedFieldPreparation<Text>,
    tabs:Option<RetainedFieldList<Text,Spl>>,
    rem0:Option<RetainedFieldList<Text,Puzzle5dPartRemoval>>,
    rem1:Option<RetainedFieldList<Text,Puzzle5dFastenerRemoval>>,
    rem2:Option<RetainedFieldList<Puzzle5dKindCompatibility,Puzzle5dKindCompatibilityRemoval>>,
    ins0:Option<RetainedFieldList<Puzzle5dPart,Puzzle5dPartInsertion>>,
    ins1:Option<RetainedFieldList<Puzzle5dFastener,Puzzle5dFastenerInsertion>>,
    ins2:Option<RetainedFieldList<Puzzle5dKindCompatibility,Puzzle5dKindCompatibilityInsertion>>,
    inv0:Option<RetainedFieldList<Puzzle5dPart,Puzzle5dPart>>,
    inv1:Option<RetainedFieldList<Puzzle5dFastener,Puzzle5dFastener>>,
    inv2:Option<RetainedFieldList<Puzzle5dKindCompatibility,Puzzle5dKindCompatibility>>,
    pieces:Pieces,
    blens:[usize;3],
    touched:[bool;3],
    why:Option<SWhy>,
    e:usize,
    n:usize,
    t:usize,
    start:usize,
    del:usize,
    ins:usize,
    dt:usize,
    rc:usize,
    cur:Option<usize>,
    si:usize,
    so:usize,
    fp:usize,
}

impl Default for SSlots{
    fn default()->Self{Self{tab:Default::default(),tabs:None,rem0:None,rem1:None,rem2:None,ins0:None,ins1:None,ins2:None,inv0:None,inv1:None,inv2:None,pieces:Pieces::new(),blens:[0;3],touched:[false;3],why:None,e:0,n:0,t:0,start:0,del:0,ins:0,dt:0,rc:0,cur:None,si:0,so:0,fp:0}}
}

impl SSlots{
    fn lists_empty(&self)->bool{
        self.tabs.as_ref().is_none_or(|l|l.terminal_is_empty())&&self.rem0.as_ref().is_none_or(|l|l.terminal_is_empty())&&self.rem1.as_ref().is_none_or(|l|l.terminal_is_empty())&&self.rem2.as_ref().is_none_or(|l|l.terminal_is_empty())
            &&self.ins0.as_ref().is_none_or(|l|l.terminal_is_empty())&&self.ins1.as_ref().is_none_or(|l|l.terminal_is_empty())&&self.ins2.as_ref().is_none_or(|l|l.terminal_is_empty())
            &&self.inv0.as_ref().is_none_or(|l|l.terminal_is_empty())&&self.inv1.as_ref().is_none_or(|l|l.terminal_is_empty())&&self.inv2.as_ref().is_none_or(|l|l.terminal_is_empty())
    }
    pub(super) fn terminal_is_empty(&self)->bool{self.tab.terminal_is_empty()&&self.lists_empty()}
    pub(super) fn begin_close(&mut self){
        macro_rules! begin{($($f:ident)*)=>{$(if let Some(l)=self.$f.as_mut(){l.begin_close()})*}}
        begin!(tabs rem0 rem1 rem2 ins0 ins1 ins2 inv0 inv1 inv2);
    }
    pub(super) fn birth_work()->Result<u64,ValueError>{
        let owners=[
            RetainedFieldPreparation::<Text>::embedded_birth_work()?,
            RetainedFieldList::<Text,Spl>::birth_work()?,
            RetainedFieldList::<Text,Puzzle5dPartRemoval>::birth_work()?,
            RetainedFieldList::<Text,Puzzle5dFastenerRemoval>::birth_work()?,
            RetainedFieldList::<Puzzle5dKindCompatibility,Puzzle5dKindCompatibilityRemoval>::birth_work()?,
            RetainedFieldList::<Puzzle5dPart,Puzzle5dPartInsertion>::birth_work()?,
            RetainedFieldList::<Puzzle5dFastener,Puzzle5dFastenerInsertion>::birth_work()?,
            RetainedFieldList::<Puzzle5dKindCompatibility,Puzzle5dKindCompatibilityInsertion>::birth_work()?,
            RetainedFieldList::<Puzzle5dPart,Puzzle5dPart>::birth_work()?,
            RetainedFieldList::<Puzzle5dFastener,Puzzle5dFastener>::birth_work()?,
            RetainedFieldList::<Puzzle5dKindCompatibility,Puzzle5dKindCompatibility>::birth_work()?,
        ];
        owners.into_iter().try_fold(0u64,|work,owner|work.checked_add(owner).ok_or_else(invalid))
    }
    pub(super) fn close_quote(&self,body:usize)->Option<Result<(RetirementDemand,u64),ValueError>>{
        if !self.tab.terminal_is_empty(){return Some(if self.tab.close_started(){self.tab.close_demand(body).and_then(|d|Ok((d,self.tab.close_work_demand(body)?)))}else{Ok((self.tab.begin_close_demand(),self.tab.begin_close_work_demand()))})}
        macro_rules! list{($($f:ident)*)=>{$(if let Some(l)=self.$f.as_ref().filter(|l|!l.terminal_is_empty()){return Some(l.close_demand(body).and_then(|d|Ok((d,l.close_work_demand(body)?))))})*}}
        list!(tabs rem0 rem1 rem2 ins0 ins1 ins2 inv0 inv1 inv2);
        None
    }
    pub(super) fn requires_original_birth(&self)->Option<bool>{
        if !self.tab.terminal_is_empty(){return Some(self.tab.close_started()&&self.tab.requires_original_birth())}
        macro_rules! list{($($f:ident)*)=>{$(if let Some(l)=self.$f.as_ref().filter(|l|!l.terminal_is_empty()){return Some(l.requires_original_birth())})*}}
        list!(tabs rem0 rem1 rem2 ins0 ins1 ins2 inv0 inv1 inv2);
        None
    }
    pub(super) fn requires_original_control(&self)->Option<bool>{
        if !self.tab.terminal_is_empty(){return Some(self.tab.close_started()&&self.tab.requires_original_control())}
        macro_rules! list{($($f:ident)*)=>{$(if let Some(l)=self.$f.as_ref().filter(|l|!l.terminal_is_empty()){return Some(l.requires_original_control())})*}}
        list!(tabs rem0 rem1 rem2 ins0 ins1 ins2 inv0 inv1 inv2);
        None
    }
    pub(super) fn close_original_birth_step(&mut self,original:&mut OriginalRetirementCloseLoan<'_>,grant:RetainedCloneGrant)->Option<OriginalRetirementPoll>{
        if !self.tab.terminal_is_empty(){return Some(self.tab.close_original_birth_step(original,grant))}
        macro_rules! list{($($f:ident)*)=>{$(if let Some(l)=self.$f.as_mut().filter(|l|!l.terminal_is_empty()){return Some(l.close_original_birth_step(original,grant))})*}}
        list!(tabs rem0 rem1 rem2 ins0 ins1 ins2 inv0 inv1 inv2);
        None
    }
    pub(super) fn close_step(&mut self,flight:&mut Flight,original:Option<&mut OriginalRetirementCloseLoan<'_>>,body:usize,effect:&mut RetainedAllocationEffect<'_>,recover:bool,work:&mut u128)->Option<Result<RetainedCloneStep,RetirementPollExit>>{
        if !self.tab.terminal_is_empty(){return Some(field_close(&mut self.tab,flight,CSTS,original,body,effect,recover,work))}
        macro_rules! list{($route:ident;$($f:ident)*)=>{$(if let Some(l)=self.$f.as_mut().filter(|l|!l.terminal_is_empty()){return Some(list_close(l,flight,$route,original,body,effect,recover,work))})*}}
        list!(CSTL;tabs);list!(CSRL;rem0 rem1 rem2);list!(CSIL;ins0 ins1 ins2);list!(CSVL;inv0 inv1 inv2);
        None
    }
}

impl Puzzle5dMutationPreparation{
    fn s_refuse(&mut self,why:SWhy)->u8{self.x.s.why=Some(why);self.reason=Some("mutation.invariant");DG_START}

    /// 🎟️ The quote and work of one splice decision turn.
    pub(super) fn s_decision_quote(&self,m:Ref<'_,M>,b:Ref<'_,S>,body:usize,max:u64)->Result<(RetirementDemand,u64),ValueError>{
        let inner=body.saturating_sub(1).max(CHILD_BODY_FLOOR);
        let child_max=max.saturating_sub(1);
        let s=&self.x.s;
        let scan=||Ok((fixed(2*size_of::<usize>()),1));
        match self.decision_phase{
            D_INIT|D_EDIT|D_K1|D_K2|D_DC|D_APPLY|D_NEXT=>scan(),
            D_RDRAIN|D_IDRAIN=>Ok((fixed(3*size_of::<Vec<usize>>()),1)),
            D_RADV=>by_tab!(s.t,T=>{
                let l=T::rems(s).as_ref().ok_or_else(invalid)?;
                let idx=s.cur.or_else(||s.pieces.next_uncovered(T::T,s.rc,s.blens[T::T])).ok_or_else(invalid)?;
                let src=if l.needs_source(){Some(T::bkey(b,idx))}else{None};
                Ok((nested(l.demand(src,inner,child_max)?,1)?,l.work_demand(src,inner,child_max)?.checked_add(1).ok_or_else(invalid)?))
            }),
            D_IADV=>by_tab!(s.t,T=>{
                let l=T::inss(s).as_ref().ok_or_else(invalid)?;
                let src=if l.needs_source(){let (si,so,_)=s.pieces.next_ins(T::T,s.si,s.so,s.fp).ok_or_else(invalid)?;let seg=s.pieces.segs[T::T][si];Some(T::prow(m,seg.edit,seg.from+so))}else{None};
                Ok((nested(l.demand(src,inner,child_max)?,1)?,l.work_demand(src,inner,child_max)?.checked_add(1).ok_or_else(invalid)?))
            }),
            DG_START=>Ok((RetainedDiagnosticPreparation::<0>::start_demand(),1)),
            DG_ADV=>Ok((self.diagnostic.demand([],body,max)?,self.diagnostic.advance_work_demand([],body,max)?)),
            DG_RES=>Ok((RetirementDemand{capacity_bytes:size_of::<MutationMessage>(),..fixed(size_of::<Vec<MutationMessage>>())},1)),
            DG_TAKE=>Ok((RetainedDiagnosticPreparation::<0>::take_into_demand(),self.diagnostic.take_work_demand()?)),
            DG_CLOSE=>if self.x.dclosing{Ok((self.diagnostic.close_demand(body)?,self.diagnostic.close_work_demand(body)?))}else{Ok((fixed(15*size_of::<bool>()),1))},
            _=>Err(invalid()),
        }
    }
    /// 🪜️ One splice decision turn.
    pub(super) fn s_decision_reply<'r>(&mut self,m:Ref<'_,M>,b:Ref<'_,S>,body:usize,max:u64,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>,recover:bool)->Result<Done<'r>,ValueError>{
        let start=effect.performed_work();
        let g=effect.grant();
        let mut work=0;
        let result=(||->Result<RetainedCloneStep,RetirementPollExit>{
            let d=if recover{Default::default()}else{
                let (d,w)=self.s_decision_quote(m,b,body,max)?;
                if !retained_clone_grant_admits(g,d)||!(w>0&&w<=max){return Ok(RetainedCloneStep::Progress(Default::default()))}
                d
            };
            let inner=body.saturating_sub(1).max(CHILD_BODY_FLOOR);
            let child_max=max.saturating_sub(1);
            let mut p=progress(d);
            let single=matches!(m.get(),M::SpliceSceneRows(_));
            match self.decision_phase{
                D_INIT=>{
                    work+=1;
                    let n=n_of(m.get());
                    if !single&&(n==0||n>SCENE_SPLICE_BATCH){self.decision_phase=self.s_refuse(SWhy::Batch)}
                    else{
                        let base=b.get();
                        let s=&mut self.x.s;
                        s.n=n;s.e=0;s.touched=[false;3];s.dt=0;
                        s.blens=[base.parts.len(),base.fasteners.len(),base.kind_compatibility.len()];
                        s.pieces.reset(s.blens);
                        *self.output=Some(Puzzle5dDiff::default());
                        self.cursor=0;
                        self.decision_phase=D_EDIT;
                    }
                },
                D_EDIT=>{
                    work+=1;
                    if self.x.s.e>=self.x.s.n{self.x.s.dt=0;self.decision_phase=D_NEXT}
                    else{
                        let sp=spl_of(m.get(),self.x.s.e).ok_or_else(invalid)?;
                        let verdict=match tbl(sp){
                            None=>Err(SWhy::Mismatch),
                            Some(t)=>{
                                let ins=ins_len(sp,t);
                                if sp.delete_count>SCENE_ROW_CHUNK||ins>SCENE_ROW_CHUNK{Err(SWhy::Extent)}
                                else{match sp.start.checked_add(sp.delete_count){None=>Err(SWhy::Overflow),Some(end) if end>self.x.s.pieces.tot[t]=>Err(SWhy::Outside),Some(_)=>Ok((t,sp.start,sp.delete_count,ins))}}
                            },
                        };
                        match verdict{
                            Err(why)=>self.decision_phase=self.s_refuse(why),
                            Ok((t,start,del,ins))=>{let s=&mut self.x.s;s.t=t;s.start=start;s.del=del;s.ins=ins;self.cursor=0;self.decision_phase=D_K1}
                        }
                    }
                },
                D_K1=>{
                    work+=1;
                    let (t,start,end,pos,e)=(self.x.s.t,self.x.s.start,self.x.s.start+self.x.s.del,self.cursor,self.x.s.e);
                    if pos>=self.x.s.pieces.tot[t]{self.cursor=0;self.decision_phase=D_K2}
                    else{
                        if pos<start||pos>=end{
                            let (edit,idx)=self.x.s.pieces.at(t,pos).ok_or_else(invalid)?;
                            let sp=spl_of(m.get(),e).ok_or_else(invalid)?;
                            let dup=by_tab!(t,T=>{let row=row_at::<T>(b.get(),m.get(),edit,idx).ok_or_else(invalid)?;T::pay(sp).iter().any(|r|T::same_key(row,r))});
                            if dup{self.decision_phase=self.s_refuse(SWhy::Duplicate);return Ok(RetainedCloneStep::Progress(p))}
                        }
                        self.cursor+=1;
                    }
                },
                D_K2=>{
                    work+=1;
                    let (t,j,e)=(self.x.s.t,self.cursor,self.x.s.e);
                    if j>=self.x.s.ins{
                        let s=&self.x.s;
                        self.cursor=0;
                        self.decision_phase=if t==0&&s.pieces.tot[1]>0&&s.del>0{D_DC}else{D_APPLY};
                    }else{
                        let sp=spl_of(m.get(),e).ok_or_else(invalid)?;
                        let dup=by_tab!(t,T=>{let rows=T::pay(sp);rows[..j].iter().any(|r|T::same_key(r,&rows[j]))});
                        if dup{self.decision_phase=self.s_refuse(SWhy::Duplicate);return Ok(RetainedCloneStep::Progress(p))}
                        self.cursor+=1;
                    }
                },
                D_DC=>{
                    work+=1;
                    let (pos,e)=(self.cursor,self.x.s.e);
                    if pos>=self.x.s.pieces.tot[1]{self.cursor=0;self.decision_phase=D_APPLY}
                    else{
                        let s=&self.x.s;
                        let (edit,idx)=s.pieces.at(1,pos).ok_or_else(invalid)?;
                        let f=row_at::<FastTab>(b.get(),m.get(),edit,idx).ok_or_else(invalid)?;
                        let sp=spl_of(m.get(),e).ok_or_else(invalid)?;
                        let hit=|joined:&str|->bool{
                            let removed=(s.start..s.start+s.del).any(|q|s.pieces.at(0,q).and_then(|(ed,ix)|row_at::<PartsTab>(b.get(),m.get(),ed,ix)).is_some_and(|part|part.grips.iter().any(|grip|is_full(joined,&part.id,&grip.id))));
                            removed&&!sp.parts.iter().any(|row|row.grips.iter().any(|grip|is_full(joined,&row.id,&grip.id)))
                        };
                        if hit(&f.source)||hit(&f.target){self.decision_phase=self.s_refuse(SWhy::Disconnect);return Ok(RetainedCloneStep::Progress(p))}
                        self.cursor+=1;
                    }
                },
                D_APPLY=>{
                    work+=1;
                    let s=&mut self.x.s;
                    if !s.pieces.splice(s.t,s.start,s.del,s.ins,s.e){return Err(invalid().into())}
                    s.touched[s.t]=true;s.e+=1;
                    self.cursor=0;
                    self.decision_phase=D_EDIT;
                },
                D_NEXT=>{
                    work+=1;
                    let s=&mut self.x.s;
                    while s.dt<3&&!s.touched[s.dt]{s.dt+=1}
                    if s.dt>=3{self.decision_done=true;return Ok(RetainedCloneStep::Complete(p))}
                    let t=s.dt;s.t=t;
                    let kept=s.pieces.kept(t);
                    let (nrem,nins)=(s.blens[t]-kept,s.pieces.tot[t]-kept);
                    s.rc=0;s.si=0;s.so=0;s.fp=0;s.cur=None;
                    let diff=self.output.as_mut().ok_or_else(invalid)?;
                    by_tab!(t,T=>{
                        T::delta(diff,None,None);
                        *T::rems_mut(s)=(nrem>0).then(||RetainedFieldList::new(nrem));
                        *T::inss_mut(s)=(nins>0).then(||RetainedFieldList::new(nins));
                    });
                    let (n0,n1)=(nrem>0,nins>0);
                    if n0{self.decision_phase=D_RADV}else if n1{self.decision_phase=D_IADV}
                    else{s.dt+=1}
                },
                D_RADV=>{
                    let t=self.x.s.t;
                    by_tab!(t,T=>{
                        let s=&mut self.x.s;
                        let idx=match s.cur{Some(i)=>i,None=>s.pieces.next_uncovered(T::T,s.rc,s.blens[T::T]).ok_or_else(invalid)?};
                        s.cur=Some(idx);
                        let list=T::rems_mut(s).as_mut().ok_or_else(invalid)?;
                        let source=if list.needs_source(){Some(T::bkey(b,idx))}else{None};let had=source.is_some();
                        let q=protocol::retained_routed!(self.flight,effect,recover,SRL,inner,child_max,None,work,|reply|
                            list.advance_reply(source,idx,inner,child_max,&mut effect.nested(child(g,1)),reply,false,None,T::rem_of),
                            list.advance_reply(source,idx,inner,child_max,&mut effect.nested(child(g,1)),reply,true,None,T::rem_of)
                        ).map_err(RetirementPollExit::from)?.progress();
                        work+=1;p=paid(q,1);
                        let done=list.is_done();
                        if had{self.x.begun=true}
                        if self.x.begun&&!list.tag_held(){s.cur=None;s.rc=idx+1;self.x.begun=false}
                        if done{self.decision_phase=D_RDRAIN}
                    });
                },
                D_RDRAIN=>{
                    work+=1;
                    let t=self.x.s.t;
                    let diff=self.output.as_mut().ok_or_else(invalid)?;
                    by_tab!(t,T=>{
                        let rows=T::rems_mut(&mut self.x.s).as_mut().ok_or_else(invalid)?.take_rows().ok_or_else(invalid)?;
                        *T::rems_mut(&mut self.x.s)=None;
                        T::delta(diff,Some(rows),None);
                    });
                    let s=&mut self.x.s;
                    if s.pieces.tot[t]>s.pieces.kept(t){self.decision_phase=D_IADV}else{s.dt+=1;self.decision_phase=D_NEXT}
                },
                D_IADV=>{
                    let t=self.x.s.t;
                    by_tab!(t,T=>{
                        let s=&mut self.x.s;
                        let (si,so,fp)=s.pieces.next_ins(T::T,s.si,s.so,s.fp).ok_or_else(invalid)?;
                        let seg=s.pieces.segs[T::T][si];
                        s.cur=Some(fp);
                        let list=T::inss_mut(s).as_mut().ok_or_else(invalid)?;
                        let source=if list.needs_source(){Some(T::prow(m,seg.edit,seg.from+so))}else{None};let had=source.is_some();
                        let q=protocol::retained_routed!(self.flight,effect,recover,SIL,inner,child_max,None,work,|reply|
                            list.advance_reply(source,fp,inner,child_max,&mut effect.nested(child(g,1)),reply,false,None,T::ins_of),
                            list.advance_reply(source,fp,inner,child_max,&mut effect.nested(child(g,1)),reply,true,None,T::ins_of)
                        ).map_err(RetirementPollExit::from)?.progress();
                        work+=1;p=paid(q,1);
                        let done=list.is_done();
                        if had{self.x.begun=true}
                        if self.x.begun&&!list.tag_held(){s.cur=None;s.si=si;s.so=so+1;s.fp=fp+1;self.x.begun=false}
                        if done{self.decision_phase=D_IDRAIN}
                    });
                },
                D_IDRAIN=>{
                    work+=1;
                    let t=self.x.s.t;
                    let diff=self.output.as_mut().ok_or_else(invalid)?;
                    by_tab!(t,T=>{
                        let rows=T::inss_mut(&mut self.x.s).as_mut().ok_or_else(invalid)?.take_rows().ok_or_else(invalid)?;
                        *T::inss_mut(&mut self.x.s)=None;
                        T::delta(diff,None,Some(rows));
                    });
                    self.x.s.dt+=1;self.decision_phase=D_NEXT;
                },
                DG_START=>{work+=1;p=self.diagnostic.start(self.x.s.why.ok_or_else(invalid)?.spec(),g)?;self.decision_phase=DG_ADV},
                DG_ADV=>{
                    let s=protocol::retained_routed!(self.flight,effect,recover,DDIAG,body,max,None,work,|reply|
                        self.diagnostic.advance_into([],body,max,effect,reply),
                        self.diagnostic.recover_advance_into([],body,max,effect,reply)
                    ).map_err(RetirementPollExit::from)?;
                    p=s.progress();
                    if matches!(s,RetainedCloneStep::Complete(_)){self.decision_phase=DG_RES}
                },
                DG_RES=>{work+=1;
                    let mut rows=Vec::new();
                    let reserved=rows.try_reserve_exact(1);
                    p.retained_capacity_bytes=rows.capacity()*size_of::<MutationMessage>();
                    *self.messages=Some(rows);
                    if reserved.is_err()||!p.fits(g){return Err(ValueError::literal(ValueRefusalKind::AllocationFailed,"Puzzle5d message list allocation refused").with_retained_progress(p).into())}
                    self.decision_phase=DG_TAKE;
                },
                DG_TAKE=>{
                    let turn=self.diagnostic.take_into(self.messages.as_mut().ok_or_else(invalid)?,g);
                    work+=turn.work;
                    p=turn.result.map_err(RetirementPollExit::from)?.ok_or_else(invalid)?;
                    self.x.dclosing=false;
                    self.decision_phase=DG_CLOSE;
                },
                DG_CLOSE=>{
                    if !self.x.dclosing{work+=1;self.diagnostic.begin_close();self.x.dclosing=true}
                    else{
                        let s=protocol::retained_routed!(self.flight,effect,recover,DDIAG,body,max,None,work,|reply|
                            self.diagnostic.close_into(body,effect,reply),
                            self.diagnostic.recover_close_into(body,effect,reply)
                        ).map_err(RetirementPollExit::from)?;
                        p=s.progress();
                        if self.diagnostic.terminal_is_empty(){
                            self.diagnostic=Default::default();self.x.dclosing=false;self.decision_done=true;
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

    fn s_out(&mut self,e:usize)->Result<&mut Spl,ValueError>{
        let n=self.x.s.n;
        match self.rows.as_mut().and_then(|r|r.first_mut()).ok_or_else(invalid)?{
            M::SpliceSceneRows(p)=>Ok(p),
            M::SpliceSceneRowBatch(p)=>p.edits.get_mut(n-1-e).ok_or_else(invalid),
            _=>Err(invalid()),
        }
    }

    /// 🎟️ The quote and work of one splice inverse turn.
    pub(super) fn s_inverse_quote(&self,m:Ref<'_,M>,b:Ref<'_,S>,d:Ref<'_,Puzzle5dDiff>,body:usize,max:u64)->Result<(RetirementDemand,u64),ValueError>{
        let inner=body.saturating_sub(1).max(CHILD_BODY_FLOOR);
        let child_max=max.saturating_sub(1);
        let s=&self.x.s;
        let scan=||Ok((fixed(2*size_of::<usize>()),1));
        let single=matches!(m.get(),M::SpliceSceneRows(_));
        match self.inverse_phase{
            V_INIT=>{let noop=single&&diff_empty(d.get());Ok((RetirementDemand{capacity_bytes:if noop{0}else{size_of::<M>()},..fixed(2*mutation_head())},1))},
            V_BEGIN|V_LIST_INIT|V_APPLY|V_TABS_INIT=>scan(),
            V_DRAIN|V_TABS_DRAIN=>Ok((fixed(3*size_of::<Vec<usize>>()),1)),
            V_TAB_A=>Ok((nested(s.tab.demand(table_ref(m,s.e),inner,child_max)?,1)?,s.tab.advance_work_demand(table_ref(m,s.e),inner,child_max)?.checked_add(1).ok_or_else(invalid)?)),
            V_TAB_T=>Ok((nested(s.tab.exchange_demand()?,mutation_head())?,2)),
            V_TABS_ADV=>{
                let l=s.tabs.as_ref().ok_or_else(invalid)?;
                let src=if l.needs_source(){Some(table_ref(m,s.n-1-self.cursor))}else{None};
                Ok((nested(l.demand(src,inner,child_max)?,1)?,l.work_demand(src,inner,child_max)?.checked_add(1).ok_or_else(invalid)?))
            },
            V_ADV=>by_tab!(s.t,T=>{
                let l=T::invs(s).as_ref().ok_or_else(invalid)?;
                let src=if l.needs_source(){Some(src::<T>(b,m,s.pieces.at(T::T,s.start+self.cursor).ok_or_else(invalid)?))}else{None};
                Ok((nested(l.demand(src,inner,child_max)?,1)?,l.work_demand(src,inner,child_max)?.checked_add(1).ok_or_else(invalid)?))
            }),
            _=>Err(invalid()),
        }
    }
    /// 🔁️ One splice inverse turn.
    pub(super) fn s_inverse_reply<'r>(&mut self,m:Ref<'_,M>,b:Ref<'_,S>,diff:Ref<'_,Puzzle5dDiff>,body:usize,max:u64,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>,recover:bool)->Result<Done<'r>,ValueError>{
        let start=effect.performed_work();
        let g=effect.grant();
        let mut work=0;
        let result=(||->Result<RetainedCloneStep,RetirementPollExit>{
            let d=if recover{Default::default()}else{
                let (d,w)=self.s_inverse_quote(m,b,diff,body,max)?;
                if !retained_clone_grant_admits(g,d)||!(w>0&&w<=max){return Ok(RetainedCloneStep::Progress(Default::default()))}
                d
            };
            let inner=body.saturating_sub(1).max(CHILD_BODY_FLOOR);
            let child_max=max.saturating_sub(1);
            let mut p=progress(d);
            let single=matches!(m.get(),M::SpliceSceneRows(_));
            match self.inverse_phase{
                V_INIT=>{
                    work+=1;
                    if single&&diff_empty(diff.get()){*self.rows=Some(Vec::new());self.inverse_done=true;return Ok(RetainedCloneStep::Complete(p))}
                    let rows=self.rows.get_or_insert_with(Vec::new);
                    let allocated=rows.try_reserve_exact(1);
                    p.retained_capacity_bytes=size_of::<M>();
                    if allocated.is_err()||!p.fits(g){return Err(ValueError::literal(ValueRefusalKind::AllocationFailed,"Puzzle5d inverse row allocation refused").with_retained_progress(p).into())}
                    rows.push(if single{M::SpliceSceneRows(Spl::default())}else{M::SpliceSceneRowBatch(Bat{edits:Vec::new()})});
                    let base=b.get();
                    let s=&mut self.x.s;
                    s.n=n_of(m.get());s.e=0;s.cur=None;
                    s.pieces.reset([base.parts.len(),base.fasteners.len(),base.kind_compatibility.len()]);
                    self.cursor=0;
                    self.inverse_phase=if single{V_BEGIN}else{V_TABS_INIT};
                },
                V_TABS_INIT=>{
                    work+=1;
                    self.x.s.tabs=Some(RetainedFieldList::new(self.x.s.n));
                    self.cursor=0;
                    self.inverse_phase=V_TABS_ADV;
                },
                V_TABS_ADV=>{
                    let k=self.cursor;
                    let s=&mut self.x.s;
                    let list=s.tabs.as_mut().ok_or_else(invalid)?;
                    let source=if list.needs_source(){Some(table_ref(m,s.n-1-k))}else{None};let had=source.is_some();
                    let q=protocol::retained_routed!(self.flight,effect,recover,STL,inner,child_max,None,work,|reply|
                        list.advance_reply(source,k,inner,child_max,&mut effect.nested(child(g,1)),reply,false,None,tab_spl),
                        list.advance_reply(source,k,inner,child_max,&mut effect.nested(child(g,1)),reply,true,None,tab_spl)
                    ).map_err(RetirementPollExit::from)?.progress();
                    work+=1;p=paid(q,1);
                    let done=list.is_done();
                    if had{self.x.begun=true}
                    if self.x.begun&&!list.tag_held(){self.cursor+=1;self.x.begun=false}
                    if done{self.inverse_phase=V_TABS_DRAIN}
                },
                V_TABS_DRAIN=>{
                    work+=1;
                    let edits=self.x.s.tabs.as_mut().ok_or_else(invalid)?.take_rows().ok_or_else(invalid)?;
                    self.x.s.tabs=None;
                    let M::SpliceSceneRowBatch(out)=self.rows.as_mut().and_then(|r|r.first_mut()).ok_or_else(invalid)?else{return Err(invalid().into())};
                    out.edits=edits;
                    self.cursor=0;
                    self.inverse_phase=V_BEGIN;
                },
                V_BEGIN=>{
                    work+=1;
                    let e=self.x.s.e;
                    if e>=self.x.s.n{self.inverse_done=true;return Ok(RetainedCloneStep::Complete(p))}
                    let sp=spl_of(m.get(),e).ok_or_else(invalid)?;
                    let t=tbl(sp).ok_or_else(invalid)?;
                    let (start,del,ins)=(sp.start,sp.delete_count,ins_len(sp,t));
                    let s=&mut self.x.s;
                    s.t=t;s.start=start;s.del=del;s.ins=ins;
                    let out=self.s_out(e)?;
                    out.start=start;out.delete_count=ins;
                    self.cursor=0;
                    self.inverse_phase=if single{V_TAB_A}else{V_LIST_INIT};
                },
                V_TAB_A=>{
                    let e=self.x.s.e;
                    let q=protocol::retained_routed!(self.flight,effect,recover,STS,inner,child_max,None,work,|reply|
                        self.x.s.tab.advance_into(table_ref(m,e),inner,child_max,&mut effect.nested(child(g,1)),reply),
                        self.x.s.tab.recover_advance_into(table_ref(m,e),inner,child_max,&mut effect.nested(child(g,1)),reply)
                    ).map_err(RetirementPollExit::from)?.progress();
                    stalled(q,self.x.s.tab.value().is_some())?;p=paid(q,1);work+=1;
                    if self.x.s.tab.value().is_some(){self.inverse_phase=V_TAB_T}
                },
                V_TAB_T=>{
                    let mut v=None;
                    let q=native_child(effect,&mut work,|e,r|self.x.s.tab.take_into(&mut v,&mut e.nested(child(g,mutation_head())),r))??.progress();
                    let e=self.x.s.e;
                    self.s_out(e)?.table=v.ok_or_else(invalid)?;
                    p=paid(q,mutation_head());work+=1;
                    self.inverse_phase=V_LIST_INIT;
                },
                V_LIST_INIT=>{
                    work+=1;
                    let (t,del)=(self.x.s.t,self.x.s.del);
                    if del==0{self.inverse_phase=V_APPLY}
                    else{
                        let s=&mut self.x.s;
                        by_tab!(t,T=>{*T::invs_mut(s)=Some(RetainedFieldList::new(del))});
                        self.cursor=0;
                        self.inverse_phase=V_ADV;
                    }
                },
                V_ADV=>{
                    let t=self.x.s.t;
                    by_tab!(t,T=>{
                        let k=self.cursor;
                        let s=&mut self.x.s;
                        let seg=s.pieces.at(T::T,s.start+k).ok_or_else(invalid)?;
                        let list=T::invs_mut(s).as_mut().ok_or_else(invalid)?;
                        let source=if list.needs_source(){Some(src::<T>(b,m,seg))}else{None};let had=source.is_some();
                        let q=protocol::retained_routed!(self.flight,effect,recover,SVL,inner,child_max,None,work,|reply|
                            list.advance_reply(source,k,inner,child_max,&mut effect.nested(child(g,1)),reply,false,None,same::<<T as Tab>::Row>),
                            list.advance_reply(source,k,inner,child_max,&mut effect.nested(child(g,1)),reply,true,None,same::<<T as Tab>::Row>)
                        ).map_err(RetirementPollExit::from)?.progress();
                        work+=1;p=paid(q,1);
                        let done=list.is_done();
                        if had{self.x.begun=true}
                    if self.x.begun&&!list.tag_held(){self.cursor+=1;self.x.begun=false}
                        if done{self.inverse_phase=V_DRAIN}
                    });
                },
                V_DRAIN=>{
                    work+=1;
                    let (t,e)=(self.x.s.t,self.x.s.e);
                    by_tab!(t,T=>{
                        let rows=T::invs_mut(&mut self.x.s).as_mut().ok_or_else(invalid)?.take_rows().ok_or_else(invalid)?;
                        *T::invs_mut(&mut self.x.s)=None;
                        *T::pay_mut(self.s_out(e)?)=rows;
                    });
                    self.inverse_phase=V_APPLY;
                },
                V_APPLY=>{
                    work+=1;
                    let s=&mut self.x.s;
                    if !s.pieces.splice(s.t,s.start,s.del,s.ins,s.e){return Err(invalid().into())}
                    s.e+=1;
                    self.inverse_phase=V_BEGIN;
                },
                _=>return Err(invalid().into()),
            }
            Ok(RetainedCloneStep::Progress(p))
        })();
        conclude(effect,start,result,work,|step|step.progress(),reply)
    }
}
