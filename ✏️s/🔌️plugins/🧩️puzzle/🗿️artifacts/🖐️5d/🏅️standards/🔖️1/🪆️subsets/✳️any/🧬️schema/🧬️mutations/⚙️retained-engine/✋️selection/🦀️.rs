//! ✋️ Funded Puzzle5d selections: `DragSelection2d`, `DragSelection3d`, `RotateSelection3d` and `ScaleSelection3d` sort their ids, classify one snapshot row against the sorted ids per turn, count what the messages and rows need, and then write the diff rows, the inverse rows and one diagnostic at a time over scratch reserved once.
//!
//! Child of the listed phases like `spliced`: it adds its own decision and inverse phases and keeps its state in [`SelSlots`]. The engine names no variant, [`Selecting`] is the whole variant table. Unproven: written without a compiler.
use super::*;
use crate::standards::v1::subsets::any::schema::diff::{Puzzle5dPart2dPatch,Puzzle5dPart3dPatch};
use crate::standards::v1::subsets::any::schema::document_records::Puzzle5dScale;
use crate::standards::v1::subsets::any::schema::mutations::support::{PUZZLE5D_FLAT_TO_WORLD as FLAT,puzzle5d_scaled as scaled};
use semio_s_artifact_puzzle_3d_model::{quat_from_axis_angle,quat_mul};
use protocol::{RetainedDiagnosticList,RetainedDiagnosticPart as P,RetainedDiagnosticTarget,TextReadView};
use semio_framework_diagnostic::Severity;
use semio_framework_replication_retained_selection_index::{index::{Probe as Seek,Sorted,Sorter},messages};
use std::collections::TryReserveError;

const S_START:u8=0;const S_ALLOC:u8=1;const S_INIT:u8=2;const S_SORT:u8=3;const S_DUP:u8=4;const S_CLASS:u8=5;const S_TALLY:u8=6;const S_MODS:u8=7;const S_OPEN:u8=8;const S_ADV:u8=9;const S_TAKE:u8=10;const S_SETTLE:u8=11;
const M_PLAN:u8=12;const M_LIST:u8=13;const M_START:u8=14;const M_ADV:u8=15;const M_TAKE:u8=16;const M_CLOSE:u8=17;
const I_START:u8=0;const I_FIND:u8=1;const I_ADV:u8=2;const I_TAKE:u8=3;const I_SETTLE:u8=4;
const SURVIVOR:u8=0;const LOCKED:u8=1;const MISSING:u8=2;const UNREACHED:u8=3;const UNSET:u8=255;
const UNREACHED_MSG:u8=9;
const SL:u8=50;const CSL:u8=51;
const IDENTITY:[f64;4]=[0.0,0.0,0.0,1.0];

const BAD_DRAG:RetainedDiagnosticSpec=RetainedDiagnosticSpec::fixed(Severity::Fatal,"mutation.invariant","a drag offset must be finite");
const BAD_ROTATE:RetainedDiagnosticSpec=RetainedDiagnosticSpec::fixed(Severity::Fatal,"mutation.invariant","a rotation axis and angle must be finite");
const BAD_SCALE:RetainedDiagnosticSpec=RetainedDiagnosticSpec::fixed(Severity::Fatal,"mutation.invariant","every scale factor must be a finite number greater than 0");
const UNKNOWN_SPEC:RetainedDiagnosticSpec=RetainedDiagnosticSpec::with_parts(Severity::Error,"mutation.target-missing",&[P::Text("none of the "),P::Detail(0),P::Text(" target(s) is an unlocked part or target volume this transform reaches")]);
const MISSING_SPEC:RetainedDiagnosticSpec=RetainedDiagnosticSpec::with_parts(Severity::Warning,"mutation.partial",&[P::ListCount,P::Text(" of "),P::TotalCount,P::Text(" target(s) skipped (not in this puzzle): "),P::ListJoined]);
const UNREACHED_SPEC:RetainedDiagnosticSpec=RetainedDiagnosticSpec::with_parts(Severity::Warning,"mutation.partial",&[P::ListCount,P::Text(" of "),P::TotalCount,P::Text(" target(s) skipped (target volumes live in the world, not on the board): "),P::ListJoined]);

/// 🧭️ Which selection a command is.
#[derive(Clone,Copy,PartialEq,Eq,Debug)]
pub enum Kind{Drag2d,Drag3d,Rotate3d,Scale3d}

/// 🧾️ What the engine reads of a selection command: its ids and its numbers (`v` is the drag offset with `dy` second for the board drag, the rotation axis or the scale factors).
pub struct Cmd<'a>{pub kind:Kind,pub targets:&'a [Text],pub v:[f64;3],pub angle:f64}

/// ↩️ The absolute pose a row is restored to, one per inverse command.
pub enum Inv{Move2d(f64,f64),Move3d([f64;3]),MoveVolume([f64;3]),Rotate3d(Option<[f64;4]>),RotateVolume(Option<[f64;4]>),Scale3d(Option<Puzzle5dScale>),ScaleVolume(Option<Puzzle5dScale>)}

/// 🧩️ The variant table of the selections: the only place that names the mutation type.
pub trait Selecting:Sized{
    fn selection(&self)->Option<Cmd<'_>>;
    fn selection_row(id:Text,row:Inv)->Self;
}

impl Kind{
    fn reaches(self)->bool{self!=Self::Drag2d}
    fn bad(self)->RetainedDiagnosticSpec{match self{Self::Drag2d|Self::Drag3d=>BAD_DRAG,Self::Rotate3d=>BAD_ROTATE,Self::Scale3d=>BAD_SCALE}}
}

impl Cmd<'_>{
    fn ok(&self)->bool{
        match self.kind{
            Kind::Drag2d=>self.v[0].is_finite()&&self.v[1].is_finite(),
            Kind::Drag3d=>self.v.iter().all(|x|x.is_finite()),
            Kind::Rotate3d=>self.v.iter().all(|x|x.is_finite())&&self.angle.is_finite(),
            Kind::Scale3d=>self.v.iter().all(|x|x.is_finite()&&*x>0.0),
        }
    }
    fn turn(&self)->[f64;4]{quat_from_axis_angle(self.v[0],self.v[1],self.v[2],self.angle)}
    fn turned(&self,o:Option<[f64;4]>)->Option<[f64;4]>{Some(quat_mul(self.turn(),o.unwrap_or(IDENTITY)))}
    fn moved(&self,o:[f64;3])->[f64;3]{[o[0]+self.v[0],o[1]+self.v[1],o[2]+self.v[2]]}
    fn identity(&self)->bool{
        match self.kind{
            Kind::Drag2d|Kind::Drag3d=>self.v==[0.0;3],
            Kind::Rotate3d=>self.angle==0.0||self.turn()==IDENTITY,
            Kind::Scale3d=>self.v==[1.0;3],
        }
    }
}

/// 🩹️ The board patch of a part: the flat offset itself for the board drag, the ground-plane motion through the flat-to-world factor (board y points the other way) for the world drag.
fn board(c:&Cmd,p:&Puzzle5dPart)->Puzzle5dPart2dPatch{
    let [dx,dy,_]=c.v;
    let (x,y)=(p.part_2d.x,p.part_2d.y);
    let (nx,ny)=if c.kind==Kind::Drag2d{(x+dx,y+dy)}else{(x+dx/FLAT,y-dy/FLAT)};
    Puzzle5dPart2dPatch{x:Some(nx).filter(|v|*v!=x),y:Some(ny).filter(|v|*v!=y),..Default::default()}
}

/// 🩹️ The whole patch of a part, empty when the transform leaves it as it is.
fn part_patch(c:&Cmd,p:&Puzzle5dPart)->Puzzle5dPartPatch{
    let w=&p.part_3d;
    let world=match c.kind{
        Kind::Drag2d=>Puzzle5dPart3dPatch::default(),
        Kind::Drag3d=>Puzzle5dPart3dPatch{origin:Some(c.moved(w.origin)).filter(|o|*o!=w.origin),..Default::default()},
        Kind::Rotate3d=>Puzzle5dPart3dPatch{orientation:Some(c.turned(w.orientation)).filter(|o|*o!=w.orientation),..Default::default()},
        Kind::Scale3d=>Puzzle5dPart3dPatch{scale:Some(Some(scaled(w.scale,c.v))).filter(|s|*s!=w.scale),..Default::default()},
    };
    let flat=matches!(c.kind,Kind::Drag2d|Kind::Drag3d).then(||board(c,p)).filter(|b|!b.is_empty());
    Puzzle5dPartPatch{part_2d:flat,part_3d:Some(world).filter(|w|!w.is_empty()),..Default::default()}
}

/// 🩹️ The whole patch of a target volume, empty when the transform leaves it as it is or does not reach it.
fn volume_patch(c:&Cmd,v:&Puzzle5dTargetVolume)->Puzzle5dTargetVolumePatch{
    match c.kind{
        Kind::Drag3d=>Puzzle5dTargetVolumePatch{origin:Some(c.moved(v.origin)).filter(|o|*o!=v.origin),..Default::default()},
        Kind::Rotate3d=>Puzzle5dTargetVolumePatch{orientation:Some(c.turned(v.orientation)).filter(|o|*o!=v.orientation),..Default::default()},
        Kind::Scale3d=>Puzzle5dTargetVolumePatch{scale:Some(Some(scaled(v.scale,c.v))).filter(|s|*s!=v.scale),..Default::default()},
        Kind::Drag2d=>Default::default(),
    }
}

/// ↩️ The restoring pose of a part: sub 0 is the board row, sub 1 the world row; present exactly when the patch moves that projection.
fn part_inv(c:&Cmd,p:&Puzzle5dPart,sub:u8)->Option<Inv>{
    let patch=part_patch(c,p);
    match (c.kind,sub){
        (Kind::Drag2d|Kind::Drag3d,0)=>patch.part_2d.map(|_|Inv::Move2d(p.part_2d.x,p.part_2d.y)),
        (Kind::Drag3d,1)=>patch.part_3d.map(|_|Inv::Move3d(p.part_3d.origin)),
        (Kind::Rotate3d,1)=>patch.part_3d.map(|_|Inv::Rotate3d(p.part_3d.orientation)),
        (Kind::Scale3d,1)=>patch.part_3d.map(|_|Inv::Scale3d(p.part_3d.scale)),
        _=>None,
    }
}

/// ↩️ The restoring pose of a target volume, present exactly when its patch is not empty.
fn vol_inv(c:&Cmd,v:&Puzzle5dTargetVolume)->Option<Inv>{
    (!volume_patch(c,v).is_empty()).then(||match c.kind{Kind::Rotate3d=>Inv::RotateVolume(v.orientation),Kind::Scale3d=>Inv::ScaleVolume(v.scale),_=>Inv::MoveVolume(v.origin)})
}

/// 🆔️ The id of the base row a selection row names: kind 0 a part, kind 1 a target volume.
fn id_source<'a>(b:Ref<'a,S>,kind:u8,at:usize)->Ref<'a,Text>{
    if kind==0{b.project(520,|s|&s.parts).project(400_000+at,move|v|v.get(at).expect("admitted original row")).project(521,|r|&r.id)}
    else{b.project(522,|s|&s.target_volumes).project(400_000+at,move|v|v.get(at).expect("admitted original row")).project(523,|r|&r.id)}
}
fn item_kind(sub:u8)->u8{u8::from(sub==2)}

/// 📋️ The diagnostic slot of a message: the repeated id for the duplicate message, the number of ids for the unknown one.
fn slots<'a,const N:usize>(kind:u8,dup:&'a str,nt:usize)->[RetainedDiagnosticTarget<'a>;N]{
    std::array::from_fn(|_|if kind==messages::DUPLICATE{RetainedDiagnosticTarget::Text(TextReadView::from_str(dup))}else{RetainedDiagnosticTarget::Number(nt as f64)})
}

/// 🧹️ The quote of settling one id slot: begin its closure, then retire it.
fn settle(f:&RetainedFieldPreparation<Text>,body:usize)->Result<(RetirementDemand,u64),ValueError>{
    Ok(if f.close_started(){(f.close_demand(body)?,f.close_work_demand(body)?)}else{(f.begin_close_demand(),f.begin_close_work_demand())})
}

/// ➡️ Where the solver goes after one unit: on to a phase, to a refusal, or to the no-op decision.
pub(super) enum Next{Go(u8),Refuse(&'static str),Same}

/// 🧮️ The scratch of one selection solve: every vector is reserved once, then only filled within its capacity, one element per turn.
#[derive(Default)]
pub(super) struct Sel{
    pt:Vec<usize>,
    buf:Vec<usize>,
    tcls:Vec<u8>,
    psel:Vec<bool>,
    vsel:Vec<bool>,
    pmods:Vec<usize>,
    vmods:Vec<usize>,
    sorter:Sorter,
    seek:Seek,
    probing:bool,
    survivors:usize,
    pub missing:usize,
    pub locked:usize,
    pub unreached:usize,
    dup_at:usize,
    i:usize,
    pub irows:usize,
    done:usize,
    stage:u8,
    item:(u8,usize),
}

impl Sel{
    fn sizes(c:&Cmd,b:&S)->[usize;3]{[c.targets.len(),b.parts.len(),b.target_volumes.len()]}
    pub fn bytes(c:&Cmd,b:&S)->usize{let [nt,np,nv]=Self::sizes(c,b);nt*(2*size_of::<usize>()+1)+(np+nv)*(size_of::<usize>()+1)}
    pub fn alloc(&mut self,c:&Cmd,b:&S)->Result<usize,TryReserveError>{
        let [nt,np,nv]=Self::sizes(c,b);
        self.pt.try_reserve_exact(nt)?;self.buf.try_reserve_exact(nt)?;self.tcls.try_reserve_exact(nt)?;
        self.psel.try_reserve_exact(np)?;self.pmods.try_reserve_exact(np)?;self.vsel.try_reserve_exact(nv)?;self.vmods.try_reserve_exact(nv)?;
        Ok(self.held())
    }
    pub fn held(&self)->usize{(self.pt.capacity()+self.buf.capacity()+self.pmods.capacity()+self.vmods.capacity())*size_of::<usize>()+self.tcls.capacity()+self.psel.capacity()+self.vsel.capacity()}
    pub fn class_of(&self,i:usize)->u8{self.tcls[i]}
    pub fn solve(&mut self,phase:u8,c:&Cmd,b:&S)->Next{
        match phase{S_INIT=>self.init(c,b),S_SORT=>self.sort(c),S_DUP=>self.dups(c),S_CLASS=>self.classify(c,b),S_TALLY=>self.tally(c),_=>self.mods(c,b)}
    }
    fn init(&mut self,c:&Cmd,b:&S)->Next{
        let [nt,np,nv]=Self::sizes(c,b);
        let i=self.i;
        if i<nt{self.tcls.push(UNSET)}
        if i<np{self.psel.push(false)}
        if i<nv{self.vsel.push(false)}
        self.i+=1;
        if self.i>=nt.max(np).max(nv){self.i=0;self.sorter.start(nt);Next::Go(S_SORT)}else{Next::Go(S_INIT)}
    }
    fn sort(&mut self,c:&Cmd)->Next{
        let t=c.targets;
        if self.sorter.step(&mut self.pt,&mut self.buf,|i|t[i].as_str())==Sorted::Done{self.i=0;self.dup_at=usize::MAX;Next::Go(S_DUP)}else{Next::Go(S_SORT)}
    }
    fn dups(&mut self,c:&Cmd)->Next{
        let t=c.targets;
        if self.i+1<t.len(){
            let (a,z)=(self.pt[self.i],self.pt[self.i+1]);
            if t[a]==t[z]{self.dup_at=self.dup_at.min(a.max(z))}
            self.i+=1;
        }
        if self.i+1<t.len(){return Next::Go(S_DUP)}
        if self.dup_at!=usize::MAX{return Next::Refuse("mutation.invariant")}
        self.i=0;self.probing=false;
        Next::Go(S_CLASS)
    }
    fn classify(&mut self,c:&Cmd,b:&S)->Next{
        let (np,nv)=(b.parts.len(),b.target_volumes.len());
        if self.i>=np+nv{self.i=0;self.probing=false;return Next::Go(S_TALLY)}
        let (id,part,locked)=if self.i<np{let p=&b.parts[self.i];(p.id.as_str(),true,p.part_2d.locked==Some(true))}else{let v=&b.target_volumes[self.i-np];(v.id.as_str(),false,v.locked)};
        if !self.probing{self.seek.start(c.targets.len());self.probing=true}
        let t=c.targets;
        if let Some(found)=self.seek.step(&self.pt,|r|t[r].as_str(),&id){
            self.probing=false;
            if let Some(r)=found{
                if self.tcls[r]==UNSET{self.tcls[r]=if locked{LOCKED}else if !part&&!c.kind.reaches(){UNREACHED}else{SURVIVOR}}
                let on=self.tcls[r]==SURVIVOR&&(part||c.kind.reaches());
                if part{self.psel[self.i]=on}else{self.vsel[self.i-np]=on}
            }
            self.i+=1;
        }
        Next::Go(S_CLASS)
    }
    fn tally(&mut self,c:&Cmd)->Next{
        if let Some(k)=self.tcls.get_mut(self.i){
            if *k==UNSET{*k=MISSING}
            match *k{MISSING=>self.missing+=1,LOCKED=>self.locked+=1,UNREACHED=>self.unreached+=1,_=>self.survivors+=1}
            self.i+=1;
            return Next::Go(S_TALLY)
        }
        self.i=0;
        if self.survivors==0{Next::Refuse("mutation.target-missing")}else if c.identity(){Next::Same}else{Next::Go(S_MODS)}
    }
    fn mods(&mut self,c:&Cmd,b:&S)->Next{
        let (np,nv)=(b.parts.len(),b.target_volumes.len());
        if self.i>=np+nv{return if self.pmods.is_empty()&&self.vmods.is_empty(){Next::Same}else{Next::Go(S_OPEN)}}
        let at=self.i;
        self.i+=1;
        if at<np{
            let p=&b.parts[at];
            if self.psel[at]&&!part_patch(c,p).is_empty(){self.pmods.push(at);self.irows+=usize::from(part_inv(c,p,0).is_some())+usize::from(part_inv(c,p,1).is_some())}
        }else if self.vsel[at-np]&&!volume_patch(c,&b.target_volumes[at-np]).is_empty(){self.vmods.push(at-np);self.irows+=1}
        Next::Go(S_MODS)
    }
    pub fn diff_bytes(&self)->usize{self.pmods.len()*size_of::<Puzzle5dPartModification>()+self.vmods.len()*size_of::<Puzzle5dTargetVolumeModification>()}
    pub fn row_bytes(kind:u8)->usize{if kind==0{size_of::<Puzzle5dPartModification>()}else{size_of::<Puzzle5dTargetVolumeModification>()}}
    pub fn open_diff(&self,d:&mut Puzzle5dDiff)->Result<usize,TryReserveError>{
        let mut bytes=0;
        if !self.pmods.is_empty(){let mut t=Puzzle5dPartsDelta::default();t.modified.try_reserve_exact(self.pmods.len())?;bytes+=t.modified.capacity()*size_of::<Puzzle5dPartModification>();d.parts=Some(t)}
        if !self.vmods.is_empty(){let mut t=Puzzle5dTargetVolumesDelta::default();t.modified.try_reserve_exact(self.vmods.len())?;bytes+=t.modified.capacity()*size_of::<Puzzle5dTargetVolumeModification>();d.target_volumes=Some(t)}
        Ok(bytes)
    }
    pub fn total(&self)->usize{self.pmods.len()+self.vmods.len()}
    pub fn diff_item(&self)->(u8,usize){let np=self.pmods.len();if self.done<np{(0,self.pmods[self.done])}else{(1,self.vmods[self.done-np])}}
    pub fn put_diff(&mut self,d:&mut Puzzle5dDiff,c:&Cmd,b:&S,id:Text){
        let (kind,at)=self.diff_item();
        if kind==0{if let Some(t)=d.parts.as_mut(){t.modified.push(Puzzle5dPartModification{id,patch:part_patch(c,&b.parts[at])})}}
        else if let Some(t)=d.target_volumes.as_mut(){t.modified.push(Puzzle5dTargetVolumeModification{id,patch:volume_patch(c,&b.target_volumes[at])})}
        self.done+=1;
    }
    pub fn begin_inverse(&mut self){self.done=0;self.i=0;self.stage=0}
    pub fn ifind(&mut self,c:&Cmd,b:&S)->Option<bool>{
        let (nv,np)=(self.vmods.len(),self.pmods.len());
        if self.stage==0{
            if self.i<nv{self.item=(2,self.vmods[nv-1-self.i]);self.i+=1;return Some(true)}
            self.stage=1;self.i=0;
        }
        let pos=np.checked_sub(1+self.i/2)?;
        let sub=(1-self.i%2) as u8;
        self.i+=1;
        let at=self.pmods[pos];
        let found=part_inv(c,&b.parts[at],sub).is_some();
        if found{self.item=(sub,at)}
        Some(found)
    }
    pub fn put_inverse<M:Puzzle5dRetained>(&mut self,rows:&mut Vec<M>,c:&Cmd,b:&S,id:Text)->bool{
        let (sub,at)=self.item;
        let inv=if sub==2{vol_inv(c,&b.target_volumes[at])}else{part_inv(c,&b.parts[at],sub)}.expect("admitted inverse row");
        rows.push(M::selection_row(id,inv));
        self.done+=1;
        self.done>=self.irows
    }
}

macro_rules! sd{($s:ident,|$d:ident|$e:expr)=>{match $s.x.sel.dk{0=>{let $d=&mut $s.diagnostic;$e},_=>{let $d=&mut $s.x.d1;$e}}}}
macro_rules! sdr{($s:ident,|$d:ident|$e:expr)=>{match $s.x.sel.dk{0=>{let $d=&$s.diagnostic;$e},_=>{let $d=&$s.x.d1;$e}}}}

/// 📋️ Whether the message prints a list of ids.
fn listed(kind:u8)->bool{matches!(kind,messages::PARTIAL_MISSING|messages::PARTIAL_LOCKED|UNREACHED_MSG)}

/// 🧾️ The declaration of one listed message and the total its text prints.
fn list_spec(kind:u8,c:&Cmd)->Result<(RetainedDiagnosticSpec,usize),ValueError>{
    let nt=c.targets.len();
    Ok(match kind{
        messages::NOT_FINITE=>(c.kind.bad(),0),messages::EMPTY=>(messages::EMPTY_SPEC,0),messages::DUPLICATE=>(messages::DUPLICATE_SPEC,0),messages::UNKNOWN=>(UNKNOWN_SPEC,0),
        messages::PARTIAL_MISSING=>(MISSING_SPEC,nt),messages::PARTIAL_LOCKED=>(messages::PARTIAL_LOCKED_SPEC,nt),UNREACHED_MSG=>(UNREACHED_SPEC,nt),messages::NO_CHANGE=>(messages::NO_CHANGE_SPEC,0),
        _=>return Err(invalid()),
    })
}

/// 🪢️ Settles the growing id list of the close ladder under the issuer's grant.
fn dlist_close(l:&mut RetainedDiagnosticList,flight:&mut Flight,route:u8,mut original:Option<&mut OriginalRetirementCloseLoan<'_>>,body:usize,effect:&mut RetainedAllocationEffect<'_>,recover:bool,work:&mut u128)->Result<RetainedCloneStep,RetirementPollExit>{
    if recover{if flight.resume(effect,body,0,original.as_deref_mut())?!=route{return Err(invalid().into())}}else{flight.start(effect,route,body,0,original.as_deref_mut())?;}
    let before=effect.performed_work();
    let mut stored=None;
    let reply=semio_framework_value::retained_clone::OriginalEffectReply::borrow(&mut stored)?;
    drop(match (recover,original){
        (false,None)=>l.close_into(body,effect,reply),
        (true,None)=>l.recover_close_into(body,effect,reply),
        (false,Some(loan))=>l.close_original_into(loan,body,effect,reply),
        (true,Some(loan))=>l.recover_close_original_into(loan,body,effect,reply),
    }?);
    *work+=effect.performed_work().saturating_sub(before);
    flight.settle(&mut stored).ok_or(RetirementPollExit::Pending(0))?.map_err(Into::into)
}

/// 🪜️ The state of the selection phases: the scratch, the growing id list of the message in flight and the message cursor.
#[derive(Default)]
pub(super) struct SelSlots{
    s:Option<Sel>,
    list:Option<RetainedDiagnosticList>,
    plan:messages::Plan,
    lscan:usize,
    dk:u8,
    dclosing:bool,
    noop:bool,
}

impl SelSlots{
    pub(super) fn terminal_is_empty(&self)->bool{self.s.is_none()&&self.list.as_ref().is_none_or(|l|l.terminal_is_empty())}
    pub(super) fn begin_close(&mut self){if let Some(l)=self.list.as_mut(){l.begin_close()}}
    pub(super) fn close_quote(&self,body:usize)->Option<Result<(RetirementDemand,u64),ValueError>>{
        if let Some(l)=self.list.as_ref().filter(|l|!l.terminal_is_empty()){return Some(l.close_demand(body).and_then(|d|Ok((d,l.close_work_demand(body)?))))}
        self.s.as_ref().map(|s|Ok((RetirementDemand{release_bytes:s.held(),..fixed(size_of::<usize>())},1)))
    }
    pub(super) fn requires_original_birth(&self)->Option<bool>{
        if let Some(l)=self.list.as_ref().filter(|l|!l.terminal_is_empty()){return Some(l.requires_original_birth())}
        self.s.is_some().then_some(false)
    }
    pub(super) fn requires_original_control(&self)->Option<bool>{
        if let Some(l)=self.list.as_ref().filter(|l|!l.terminal_is_empty()){return Some(l.requires_original_control())}
        self.s.is_some().then_some(false)
    }
    pub(super) fn close_original_birth_step(&mut self,original:&mut OriginalRetirementCloseLoan<'_>,grant:RetainedCloneGrant)->Option<OriginalRetirementPoll>{
        self.list.as_mut().filter(|l|!l.terminal_is_empty()).map(|l|l.close_original_birth_step(original,grant))
    }
    pub(super) fn close_step(&mut self,flight:&mut Flight,original:Option<&mut OriginalRetirementCloseLoan<'_>>,body:usize,effect:&mut RetainedAllocationEffect<'_>,recover:bool,work:&mut u128)->Option<Result<RetainedCloneStep,RetirementPollExit>>{
        if let Some(l)=self.list.as_mut().filter(|l|!l.terminal_is_empty()){return Some(dlist_close(l,flight,CSL,original,body,effect,recover,work))}
        let s=self.s.take()?;
        *work+=1;
        let mut q=progress(fixed(size_of::<usize>()));
        q.released_bytes=s.held();
        drop(s);
        Some(Ok(RetainedCloneStep::Progress(q)))
    }
}

impl<M:Puzzle5dRetained> Puzzle5dMutationPreparation<M>{
    fn plan_for(&self,c:&Cmd)->messages::Plan{
        let mut plan=messages::Plan::default();
        match (self.reason,self.x.sel.s.as_ref()){
            (Some("mutation.invariant"),_)=>plan.push(if !c.ok(){messages::NOT_FINITE}else if c.targets.is_empty(){messages::EMPTY}else{messages::DUPLICATE}),
            (Some(_),_)=>plan.push(messages::UNKNOWN),
            (None,Some(s))=>{
                if s.missing>0{plan.push(messages::PARTIAL_MISSING)}
                if s.locked>0{plan.push(messages::PARTIAL_LOCKED)}
                if s.unreached>0{plan.push(UNREACHED_MSG)}
                if self.x.sel.noop{plan.push(messages::NO_CHANGE)}
            },
            (None,None)=>{},
        }
        plan
    }
    fn sel_finish(&mut self,c:&Cmd)->bool{if self.plan_for(c).len()==0{self.decision_done=true;true}else{self.decision_phase=M_PLAN;false}}
    fn list_len(&self,kind:u8,c:&Cmd)->usize{
        let s=self.x.sel.s.as_ref();
        match kind{messages::PARTIAL_MISSING=>s.map_or(0,|s|s.missing),messages::PARTIAL_LOCKED=>s.map_or(0,|s|s.locked),UNREACHED_MSG=>s.map_or(0,|s|s.unreached),_=>c.targets.len()}
    }
    fn dup_text<'a>(&self,c:&Cmd<'a>)->&'a str{self.x.sel.s.as_ref().and_then(|s|c.targets.get(s.dup_at)).map_or("",|t|t.as_str())}
    fn list_view<'a>(&self,kind:u8,targets:&'a [Text])->Result<(bool,Option<TextReadView<'a>>),ValueError>{
        let x=&self.x.sel;
        if !x.list.as_ref().ok_or_else(invalid)?.needs_source(){return Ok((false,None))}
        let id=TextReadView::from_str(targets[x.lscan].as_str());
        let want=match kind{messages::PARTIAL_MISSING=>MISSING,messages::PARTIAL_LOCKED=>LOCKED,UNREACHED_MSG=>UNREACHED,_=>return Ok((false,Some(id)))};
        let hit=x.s.as_ref().ok_or_else(invalid)?.class_of(x.lscan)==want;
        Ok((!hit,hit.then_some(id)))
    }
    fn begin_message(&mut self,c:&Cmd)->Result<(),ValueError>{
        let kind=self.x.sel.plan.current().ok_or_else(invalid)?;
        let len=self.list_len(kind,c);
        let x=&mut self.x.sel;
        x.lscan=0;
        x.dk=u8::from(matches!(kind,messages::DUPLICATE|messages::UNKNOWN));
        if listed(kind){x.list=Some(RetainedDiagnosticList::new(len));self.decision_phase=M_LIST}else{x.list=None;self.decision_phase=M_START}
        Ok(())
    }
    fn end_message(&mut self,c:&Cmd)->Result<bool,ValueError>{
        let clean=match self.x.sel.dk{0=>self.diagnostic.terminal_is_empty(),_=>self.x.d1.terminal_is_empty()}&&self.x.sel.list.as_ref().is_none_or(|l|l.terminal_is_empty());
        if !clean{return Err(invalid())}
        match self.x.sel.dk{0=>self.diagnostic=Default::default(),_=>self.x.d1=Default::default()}
        self.x.sel.list=None;
        self.x.sel.plan.advance();
        if self.x.sel.plan.current().is_some(){self.begin_message(c)?;Ok(false)}else{self.decision_done=true;Ok(true)}
    }

    /// 🎟️ The quote and work of one selection decision turn.
    pub(super) fn sel_decision_quote(&self,m:Ref<'_,M>,b:Ref<'_,S>,body:usize,max:u64)->Result<(RetirementDemand,u64),ValueError>{
        let c=m.get().selection().ok_or_else(invalid)?;
        let inner=body.saturating_sub(1).max(CHILD_BODY_FLOOR);
        let child_max=max.saturating_sub(1);
        let x=&self.x.sel;
        let sc=||x.s.as_ref().ok_or_else(invalid);
        let kind=||x.plan.current().ok_or_else(invalid);
        match self.decision_phase{
            S_START=>Ok((fixed(2*size_of::<bool>()),1)),
            S_ALLOC=>Ok((RetirementDemand{capacity_bytes:Sel::bytes(&c,b.get()),..fixed(2*size_of::<usize>())},1)),
            S_INIT..=S_MODS=>Ok((fixed(2*size_of::<usize>()),1)),
            S_OPEN=>Ok((RetirementDemand{capacity_bytes:sc()?.diff_bytes(),..fixed(size_of::<Puzzle5dDiff>())},1)),
            S_ADV=>{let (k,at)=sc()?.diff_item();Ok((nested(self.did.demand(id_source(b,k,at),inner,child_max)?,1)?,self.did.advance_work_demand(id_source(b,k,at),inner,child_max)?.checked_add(1).ok_or_else(invalid)?))},
            S_TAKE=>{let (k,_)=sc()?.diff_item();Ok((nested(self.did.exchange_demand()?,Sel::row_bytes(k))?,2))},
            S_SETTLE=>settle(&self.did,body),
            M_PLAN=>Ok((RetirementDemand{capacity_bytes:self.plan_for(&c).len()*size_of::<MutationMessage>(),..fixed(size_of::<Vec<MutationMessage>>())},1)),
            M_LIST=>{
                let k=kind()?;
                let (skip,view)=self.list_view(k,c.targets)?;
                if skip{return Ok((fixed(size_of::<usize>()),1))}
                let l=x.list.as_ref().ok_or_else(invalid)?;
                Ok((l.demand(view,body,max)?,l.work_demand(self.list_view(k,c.targets)?.1,body,max)?))
            },
            M_START=>Ok((if listed(kind()?){RetainedDiagnosticPreparation::<0>::start_list_demand()}else{RetainedDiagnosticPreparation::<0>::start_demand()},1)),
            M_ADV=>{let (k,dup,nt)=(kind()?,self.dup_text(&c),c.targets.len());Ok(sdr!(self,|d|(d.target_demand(slots(k,dup,nt),body,max)?,d.advance_targets_work_demand(slots(k,dup,nt),body,max)?)))},
            M_TAKE=>Ok((RetainedDiagnosticPreparation::<0>::take_into_demand(),sdr!(self,|d|d.take_work_demand()?))),
            M_CLOSE=>Ok(if x.dclosing{sdr!(self,|d|(d.close_demand(body)?,d.close_work_demand(body)?))}else{(fixed(15*size_of::<bool>()),1)}),
            _=>Err(invalid()),
        }
    }

    /// 🪜️ One selection decision turn.
    pub(super) fn sel_decision_reply<'r>(&mut self,m:Ref<'_,M>,b:Ref<'_,S>,body:usize,max:u64,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>,recover:bool)->Result<Done<'r>,ValueError>{
        let start=effect.performed_work();
        let g=effect.grant();
        let mut work=0;
        let result=(||->Result<RetainedCloneStep,RetirementPollExit>{
            let d=if recover{Default::default()}else{
                let (d,w)=self.sel_decision_quote(m,b,body,max)?;
                if !retained_clone_grant_admits(g,d)||!(w>0&&w<=max){return Ok(RetainedCloneStep::Progress(Default::default()))}
                d
            };
            let c=m.get().selection().ok_or_else(invalid)?;
            let inner=body.saturating_sub(1).max(CHILD_BODY_FLOOR);
            let child_max=max.saturating_sub(1);
            let mut p=progress(d);
            match self.decision_phase{
                S_START=>{
                    work+=1;
                    if !c.ok()||c.targets.is_empty(){self.reason=Some("mutation.invariant");self.decision_phase=M_PLAN}else{self.decision_phase=S_ALLOC}
                },
                S_ALLOC=>{
                    work+=1;
                    let mut scratch=Sel::default();
                    let allocated=scratch.alloc(&c,b.get());
                    p.retained_capacity_bytes=scratch.held();
                    self.x.sel.s=Some(scratch);
                    if allocated.is_err()||!p.fits(g){return Err(ValueError::literal(ValueRefusalKind::AllocationFailed,"Puzzle5d selection scratch allocation refused").with_retained_progress(p).into())}
                    self.decision_phase=S_INIT;
                },
                S_INIT..=S_MODS=>{
                    work+=1;
                    let next=self.x.sel.s.as_mut().ok_or_else(invalid)?.solve(self.decision_phase,&c,b.get());
                    match next{
                        Next::Go(phase)=>self.decision_phase=phase,
                        Next::Refuse(reason)=>{self.reason=Some(reason);self.decision_phase=M_PLAN},
                        Next::Same=>{*self.output=Some(Puzzle5dDiff::default());self.x.sel.noop=true;self.decision_phase=M_PLAN},
                    }
                },
                S_OPEN=>{
                    work+=1;
                    *self.output=Some(Puzzle5dDiff::default());
                    let allocated=self.x.sel.s.as_ref().ok_or_else(invalid)?.open_diff(self.output.as_mut().ok_or_else(invalid)?);
                    let Ok(capacity)=allocated else{return Err(ValueError::literal(ValueRefusalKind::AllocationFailed,"Puzzle5d selection row allocation refused").into())};
                    p.retained_capacity_bytes=capacity;
                    if !p.fits(g){return Err(ValueError::literal(ValueRefusalKind::AllocationFailed,"Puzzle5d selection row allocation exceeds the grant").with_retained_progress(p).into())}
                    self.x.sel.s.as_mut().ok_or_else(invalid)?.done=0;
                    self.decision_phase=S_ADV;
                },
                S_ADV=>{
                    let (kind,at)=self.x.sel.s.as_ref().ok_or_else(invalid)?.diff_item();
                    let src=id_source(b,kind,at);
                    let q=protocol::retained_routed!(self.flight,effect,recover,DID,inner,child_max,None,work,|reply|
                        self.did.advance_into(src,inner,child_max,&mut effect.nested(child(g,1)),reply),
                        self.did.recover_advance_into(src,inner,child_max,&mut effect.nested(child(g,1)),reply)
                    ).map_err(RetirementPollExit::from)?.progress();
                    stalled(q,self.did.value().is_some())?;p=paid(q,1);work+=1;
                    if self.did.value().is_some(){self.decision_phase=S_TAKE}
                },
                S_TAKE=>{
                    let (kind,_)=self.x.sel.s.as_ref().ok_or_else(invalid)?.diff_item();
                    let rb=Sel::row_bytes(kind);
                    let mut v=None;
                    let q=native_child(effect,&mut work,|e,r|self.did.take_into(&mut v,&mut e.nested(child(g,rb)),r))??.progress();
                    let id=v.ok_or_else(invalid)?;
                    let s=self.x.sel.s.as_mut().ok_or_else(invalid)?;
                    s.put_diff(self.output.as_mut().ok_or_else(invalid)?,&c,b.get(),id);
                    let all=s.done>=s.total();
                    p=paid(q,rb);work+=1;
                    if all{if self.sel_finish(&c){return Ok(RetainedCloneStep::Complete(p))}}else{self.decision_phase=S_SETTLE}
                },
                S_SETTLE=>{
                    let step=field_close(&mut self.did,&mut self.flight,CDID,None,body,effect,recover,&mut work)?;
                    p=step.progress();
                    if self.did.terminal_is_empty(){self.did=Default::default();self.decision_phase=S_ADV}
                },
                M_PLAN=>{
                    work+=1;
                    let plan=self.plan_for(&c);
                    self.x.sel.plan=plan;
                    let mut rows=Vec::new();
                    let reserved=rows.try_reserve_exact(plan.len());
                    p.retained_capacity_bytes=rows.capacity()*size_of::<MutationMessage>();
                    *self.messages=Some(rows);
                    if reserved.is_err()||!p.fits(g){return Err(ValueError::literal(ValueRefusalKind::AllocationFailed,"Puzzle5d message list allocation refused").with_retained_progress(p).into())}
                    self.begin_message(&c)?;
                },
                M_LIST=>{
                    let kind=self.x.sel.plan.current().ok_or_else(invalid)?;
                    let (skip,view)=self.list_view(kind,c.targets)?;
                    if skip{work+=1;self.x.sel.lscan+=1}
                    else{
                        let list=self.x.sel.list.as_mut().ok_or_else(invalid)?;
                        let before=list.len();
                        let s=protocol::retained_routed!(self.flight,effect,recover,SL,body,max,None,work,|reply|
                            list.advance_into(view,body,max,effect,reply),
                            list.recover_advance_into(view,body,max,effect,reply)
                        ).map_err(RetirementPollExit::from)?;
                        p=s.progress();
                        if list.len()>before{self.x.sel.lscan+=1}
                        if list.is_done(){self.decision_phase=M_START}
                    }
                },
                M_START=>{
                    work+=1;
                    let kind=self.x.sel.plan.current().ok_or_else(invalid)?;
                    let (spec,total)=list_spec(kind,&c)?;
                    p=if listed(kind){let list=self.x.sel.list.as_mut().ok_or_else(invalid)?;sd!(self,|d|d.start_list(spec,total,list,g))?}else{sd!(self,|d|d.start(spec,g))?};
                    self.decision_phase=M_ADV;
                },
                M_ADV=>{
                    let (kind,dup,nt)=(self.x.sel.plan.current().ok_or_else(invalid)?,self.dup_text(&c),c.targets.len());
                    let route=if self.x.sel.dk==0{DDIAG}else{XD1};
                    let s=sd!(self,|d|protocol::retained_routed!(self.flight,effect,recover,route,body,max,None,work,|reply|
                        d.advance_targets_into(slots(kind,dup,nt),body,max,effect,reply),
                        d.recover_advance_targets_into(slots(kind,dup,nt),body,max,effect,reply)
                    ).map_err(RetirementPollExit::from)?);
                    p=s.progress();
                    if matches!(s,RetainedCloneStep::Complete(_)){self.decision_phase=M_TAKE}
                },
                M_TAKE=>{
                    let turn=sd!(self,|d|d.take_into(self.messages.as_mut().ok_or_else(invalid)?,g));
                    work+=turn.work;
                    p=turn.result.map_err(RetirementPollExit::from)?.ok_or_else(invalid)?;
                    self.x.sel.dclosing=false;
                    self.decision_phase=M_CLOSE;
                },
                M_CLOSE=>{
                    if !self.x.sel.dclosing{work+=1;sd!(self,|d|d.begin_close());self.x.sel.dclosing=true}
                    else{
                        let route=if self.x.sel.dk==0{DDIAG}else{XD1};
                        let s=sd!(self,|d|protocol::retained_routed!(self.flight,effect,recover,route,body,max,None,work,|reply|
                            d.close_into(body,effect,reply),
                            d.recover_close_into(body,effect,reply)
                        ).map_err(RetirementPollExit::from)?);
                        p=s.progress();
                        if sdr!(self,|d|d.terminal_is_empty())&&self.end_message(&c)?{return Ok(RetainedCloneStep::Complete(p))}
                    }
                },
                _=>return Err(invalid().into()),
            }
            Ok(RetainedCloneStep::Progress(p))
        })();
        record_extent(effect,&result);
        conclude(effect,start,result,work,|step|step.progress(),reply)
    }

    /// 🎟️ The quote and work of one selection inverse turn.
    pub(super) fn sel_inverse_quote(&self,m:Ref<'_,M>,b:Ref<'_,S>,d:Ref<'_,Puzzle5dDiff>,body:usize,max:u64)->Result<(RetirementDemand,u64),ValueError>{
        let _=m;
        let inner=body.saturating_sub(1).max(CHILD_BODY_FLOOR);
        let child_max=max.saturating_sub(1);
        let s=self.x.sel.s.as_ref().ok_or_else(invalid)?;
        match self.inverse_phase{
            I_START=>Ok((RetirementDemand{capacity_bytes:if d.get()==&Puzzle5dDiff::default(){0}else{s.irows*size_of::<M>()},..fixed(2*mutation_head::<M>())},1)),
            I_FIND=>Ok((fixed(2*size_of::<usize>()),1)),
            I_ADV=>{let (sub,at)=s.item;Ok((nested(self.iid.demand(id_source(b,item_kind(sub),at),inner,child_max)?,1)?,self.iid.advance_work_demand(id_source(b,item_kind(sub),at),inner,child_max)?.checked_add(1).ok_or_else(invalid)?))},
            I_TAKE=>Ok((nested(self.iid.exchange_demand()?,mutation_head::<M>())?,2)),
            I_SETTLE=>settle(&self.iid,body),
            _=>Err(invalid()),
        }
    }

    /// 🔁️ One selection inverse turn.
    pub(super) fn sel_inverse_reply<'r>(&mut self,m:Ref<'_,M>,b:Ref<'_,S>,diff:Ref<'_,Puzzle5dDiff>,body:usize,max:u64,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>,recover:bool)->Result<Done<'r>,ValueError>{
        let start=effect.performed_work();
        let g=effect.grant();
        let mut work=0;
        let result=(||->Result<RetainedCloneStep,RetirementPollExit>{
            let d=if recover{Default::default()}else{
                let (d,w)=self.sel_inverse_quote(m,b,diff,body,max)?;
                if !retained_clone_grant_admits(g,d)||!(w>0&&w<=max){return Ok(RetainedCloneStep::Progress(Default::default()))}
                d
            };
            let c=m.get().selection().ok_or_else(invalid)?;
            let inner=body.saturating_sub(1).max(CHILD_BODY_FLOOR);
            let child_max=max.saturating_sub(1);
            let mut p=progress(d);
            match self.inverse_phase{
                I_START=>{
                    work+=1;
                    *self.rows=Some(Vec::new());
                    if diff.get()==&Puzzle5dDiff::default(){self.inverse_done=true;return Ok(RetainedCloneStep::Complete(p))}
                    let irows=self.x.sel.s.as_ref().ok_or_else(invalid)?.irows;
                    let rows=self.rows.as_mut().ok_or_else(invalid)?;
                    let allocated=rows.try_reserve_exact(irows);
                    p.retained_capacity_bytes=rows.capacity()*size_of::<M>();
                    if allocated.is_err()||!p.fits(g){return Err(ValueError::literal(ValueRefusalKind::AllocationFailed,"Puzzle5d inverse row allocation refused").with_retained_progress(p).into())}
                    self.x.sel.s.as_mut().ok_or_else(invalid)?.begin_inverse();
                    self.inverse_phase=I_FIND;
                },
                I_FIND=>{
                    work+=1;
                    if self.x.sel.s.as_mut().ok_or_else(invalid)?.ifind(&c,b.get()).ok_or_else(invalid)?{self.inverse_phase=I_ADV}
                },
                I_ADV=>{
                    let (sub,at)=self.x.sel.s.as_ref().ok_or_else(invalid)?.item;
                    let src=id_source(b,item_kind(sub),at);
                    let q=protocol::retained_routed!(self.flight,effect,recover,IID,inner,child_max,None,work,|reply|
                        self.iid.advance_into(src,inner,child_max,&mut effect.nested(child(g,1)),reply),
                        self.iid.recover_advance_into(src,inner,child_max,&mut effect.nested(child(g,1)),reply)
                    ).map_err(RetirementPollExit::from)?.progress();
                    stalled(q,self.iid.value().is_some())?;p=paid(q,1);work+=1;
                    if self.iid.value().is_some(){self.inverse_phase=I_TAKE}
                },
                I_TAKE=>{
                    let mut v=None;
                    let q=native_child(effect,&mut work,|e,r|self.iid.take_into(&mut v,&mut e.nested(child(g,mutation_head::<M>())),r))??.progress();
                    let id=v.ok_or_else(invalid)?;
                    let last=self.x.sel.s.as_mut().ok_or_else(invalid)?.put_inverse(self.rows.as_mut().ok_or_else(invalid)?,&c,b.get(),id);
                    p=paid(q,mutation_head::<M>());work+=1;
                    if last{self.inverse_done=true;return Ok(RetainedCloneStep::Complete(p))}
                    self.inverse_phase=I_SETTLE;
                },
                I_SETTLE=>{
                    let step=field_close(&mut self.iid,&mut self.flight,CIID,None,body,effect,recover,&mut work)?;
                    p=step.progress();
                    if self.iid.terminal_is_empty(){self.iid=Default::default();self.inverse_phase=I_FIND}
                },
                _=>return Err(invalid().into()),
            }
            Ok(RetainedCloneStep::Progress(p))
        })();
        record_extent(effect,&result);
        conclude(effect,start,result,work,|step|step.progress(),reply)
    }
}
