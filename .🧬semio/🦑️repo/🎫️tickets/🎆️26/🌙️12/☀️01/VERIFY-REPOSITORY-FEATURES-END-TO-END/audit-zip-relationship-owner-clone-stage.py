"""🧪 Exercise actual owner clone stage with shaped resumable cursor and routing."""
from pathlib import Path
import ast,json,subprocess
ticket=Path(__file__).parent
tree=ast.parse((ticket/'audit-zip-relationship-owner-clone.py').read_text())
s=next(ast.literal_eval(n.value) for n in tree.body if isinstance(n,ast.Assign) and any(isinstance(t,ast.Name) and t.id=='s' for t in n.targets))
s=s.replace('extern crate self as semio_framework_value;', 'extern crate self as semio_framework_value; extern crate self as semio_os_kernel;')
s=s.replace('copy_bytes:usize,depth:usize','copy_bytes:usize,depth:usize,capacity_bytes:usize,release_bytes:usize')
s=s.replace('#[derive(Default)] pub struct RetainedCloneProgress{copied_items:usize,copied_bytes:usize}', '#[derive(Default,Clone,Copy)] pub struct RetainedCloneProgress{copied_items:usize,copied_bytes:usize,released_bytes:usize} impl RetainedCloneProgress{fn saturating_add(self,o:Self)->Self{Self{copied_items:self.copied_items+o.copied_items,copied_bytes:self.copied_bytes+o.copied_bytes,released_bytes:self.released_bytes+o.released_bytes}}}')
s=s.replace('pub enum RetainedCloneStep{Progress(RetainedCloneProgress),Complete(RetainedCloneProgress)}','#[derive(Clone,Copy)] pub enum RetainedCloneStep{Progress(RetainedCloneProgress),Complete(RetainedCloneProgress)} impl RetainedCloneStep{fn progress(self)->RetainedCloneProgress{match self{Self::Progress(p)|Self::Complete(p)=>p}}}')
s=s.replace('pub struct OpcOwnerRow{pub key:String,pub ids:Vec<String>}', 'pub struct OpcOwnerRow{pub key:String,pub ids:Vec<String>,pub owner:String,pub relationships:Vec<super::OpcRelationship>}').replace('pub mod opc{pub mod diff{','pub mod opc{pub struct OpcRelationship{pub id:String,pub rel_type:String,pub target:String} pub mod diff{')
s=s.replace('key:"copy".into(),ids:vec![]','key:"copy".into(),ids:vec![],owner:"copy".into(),relationships:vec![]').replace('key:"owner".into(),ids:vec!["r1".into(),"r2".into()]','key:"owner".into(),ids:vec!["r1".into(),"r2".into()],owner:"owner".into(),relationships:vec![]')
s=s.replace('pub struct RetainedCloneSelection;', '#[derive(Clone,Copy)] pub struct RetainedCloneSelection(pub RetirementDemand); impl RetainedCloneSelection{pub fn demand(self)->RetirementDemand{self.0}pub fn work(self)->u64{1}}')
s=s.replace('fn advance_selection(&self,_:RetainedCloneRef<\'_,T>,_:usize,_:u64)->Result<RetainedCloneSelection,ValueError>{Ok(RetainedCloneSelection)}', 'fn advance_selection(&self,_:RetainedCloneRef<\'_,T>,body:usize,_:u64)->Result<RetainedCloneSelection,ValueError>{Ok(RetainedCloneSelection(RetirementDemand{copy_bytes:body,..Default::default()}))}')
s=s.replace('key:"copy".into(),ids:vec![],owner:"copy".into(),relationships:vec![]', 'key:"copy".into(),ids:vec![],owner:"copy".into(),relationships:vec![opc::OpcRelationship{id:"r1".into(),rel_type:"t".into(),target:"x".into()},opc::OpcRelationship{id:"r2".into(),rel_type:"t".into(),target:"x".into()}]')
s=s.replace('pub struct RetainedWorkOutcome<T>{result:Result<T,ValueError>,work:u128}', 'pub struct RetainedWorkOutcome<T,E=ValueError>{result:Result<T,E>,work:u128}')
s=s.replace('impl ValueError{fn invariant(_:&str)->Self{Self}}','impl ValueError{fn invariant(_:&str)->Self{Self} fn retained_progress(&self)->RetainedCloneProgress{Default::default()} fn with_retained_progress(self,_:RetainedCloneProgress)->Self{self}} impl OriginalRetirementFailure{fn retained_progress(&self)->RetainedCloneProgress{Default::default()}fn with_retained_progress(self,_:RetainedCloneProgress)->Self{self}}')
s=s.replace('pub struct OriginalEffectReply<', 'pub struct OriginalEffectReply<')
s=s.replace('pub fn done(self,value:Result<T,E>)->', 'pub fn complete(self,value:Result<T,E>)->').replace('r.done(', 'r.complete(')
s=s.replace('impl<\'a,T,E> OriginalEffectReply<\'a,T,E>{pub fn complete', 'impl<\'a,T,E> OriginalEffectReply<\'a,T,E>{pub fn pending(self)->OriginalEffectReplyComplete<\'a,T,E>{OriginalEffectReplyComplete(std::marker::PhantomData)} pub fn borrow(slot:&\'a mut Option<Result<T,E>>)->Result<Self,ValueError>{Ok(Self{slot})} pub fn complete')
s=s.replace('fn main(){','fn main(){ stage_case(); stage_cleanup_case(); for cut in 0..6{stage_cut_case(cut);}')
s=s.replace('pub struct FakeCursor{copied:usize,closing:bool,empty:bool}', 'pub struct FakeCursor{copied:usize,closing:bool,empty:bool,special:bool}').replace('FakeCursor{copied:0,closing:false,empty:false}', 'FakeCursor{copied:0,closing:false,empty:false,special:false}')
s=s.replace('if e.performed(1)?{self.copied+=1;}Ok(r.complete', 'if s.data.key=="stage-close"{self.special=true;}if e.performed(1)?{self.copied+=1;}Ok(r.complete')
s=s.replace('fn close_started(&self)->bool{self.closing}fn terminal_is_empty(&self)->bool{self.empty}', 'fn close_started(&self)->bool{self.closing}fn terminal_is_empty(&self)->bool{self.empty}fn requires_original_control(&self)->bool{self.copied!=201}')
s=s.replace('self.empty=true;Ok(r.complete(Ok(RetainedCloneStep::Complete(Default::default()))))', 'if self.special && self.copied!=201{self.copied=201;return Ok(r.pending())}self.empty=true;Ok(r.complete(Ok(RetainedCloneStep::Complete(Default::default()))))')
s=s.replace('if e.performed(1)?{self.copied+=1;}Ok(r.complete', 'if s.data.key.starts_with("stage") && self.copied==0 {self.copied=100;return Ok(r.pending())} if e.performed(1)?{self.copied+=1;}Ok(r.complete')
s=s.replace(' fn output_ready(&self)->bool{self.copied>=3}', ' fn recover_advance_into<\'r>(&mut self,s:RetainedCloneRef<\'_,OpcOwnerRow>,b:usize,m:u64,e:&mut RetainedAllocationEffect<\'_>,r:OriginalEffectReply<\'r,RetainedCloneStep,OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<\'r,RetainedCloneStep,OriginalRetirementFailure>,ValueError>{if self.copied==100{self.copied=1;}self.advance_into(s,b,m,e,r)}\n fn output_ready(&self)->bool{self.copied>=3 && self.copied!=100}')
s+=r"""
pub enum RetirementPollExit{Pending(u128),Failed(OriginalRetirementFailure)}
impl From<ValueError> for RetirementPollExit{fn from(_:ValueError)->Self{Self::Failed(OriginalRetirementFailure)}}
impl From<OriginalRetirementFailure> for RetirementPollExit{fn from(x:OriginalRetirementFailure)->Self{Self::Failed(x)}}
pub type RetainedReply<'a,T>=retained_clone::OriginalEffectReply<'a,T,OriginalRetirementFailure>;
pub type RetainedDone<'a,T>=retained_clone::OriginalEffectReplyComplete<'a,T,OriginalRetirementFailure>;
#[derive(Default)]pub struct RetainedFlight(Option<(u8,usize,u64,bool)>);
impl RetainedFlight{
 fn idle(&self)->bool{self.0.is_none()}fn route(&self)->Option<u8>{self.0.map(|x|x.0)}fn loaned(&self)->Option<bool>{self.0.map(|x|x.3)}
 fn start(&mut self,_:&RetainedAllocationEffect<'_>,r:u8,b:usize,m:u64,l:Option<&mut OriginalRetirementCloseLoan<'_>>)->Result<(),ValueError>{self.0=Some((r,b,m,l.is_some()));Ok(())}
 fn resume(&self,_:&RetainedAllocationEffect<'_>,b:usize,m:u64,l:Option<&mut OriginalRetirementCloseLoan<'_>>)->Result<u8,ValueError>{let(r,ob,om,ol)=self.0.ok_or(ValueError)?;if (b,m,l.is_some())!=(ob,om,ol){return Err(ValueError)}Ok(r)}
 fn settle<T>(&mut self,s:&mut Option<T>)->Option<T>{let x=s.take();if x.is_some(){self.0=None}x}
}
pub fn retained_slot<T,E>(s:&mut Option<Result<T,E>>)->Result<retained_clone::OriginalEffectReply<'_,T,E>,ValueError>{retained_clone::OriginalEffectReply::borrow(s)}
pub fn retained_conclude<'r,T>(_:&mut RetainedAllocationEffect<'_>,_:u128,result:Result<T,RetirementPollExit>,_:u128,_:impl FnOnce(&T)->RetainedCloneProgress,reply:RetainedReply<'r,T>)->Result<RetainedDone<'r,T>,ValueError>{Ok(match result{Ok(x)=>reply.complete(Ok(x)),Err(RetirementPollExit::Failed(x))=>reply.complete(Err(x)),Err(RetirementPollExit::Pending(_))=>reply.pending()})}
#[macro_export] macro_rules! retained_routed{
 ($flight:expr,$effect:ident,$recover:expr,$route:expr,$body:expr,$max:expr,$loan:expr,$work:expr,|$r:ident| $fresh:expr,$again:expr)=>{{let mut stash=None;let before=$effect.performed_work();if $recover{$flight.resume($effect,$body,$max,$loan)?;}else{$flight.start($effect,$route,$body,$max,$loan)?;}{let $r=crate::retained_slot(&mut stash)?;let done=if $recover{$again}else{$fresh}?;drop(done);}$work+=$effect.performed_work()-before;match $flight.settle(&mut stash){None=>return Err(crate::RetirementPollExit::Pending(0)),Some(x)=>x}}};
}
mod relationship_preflight{pub trait OpcRelationshipPreflightSource{type Base;fn row(&self)->&crate::OpcOwnerRow;}}
mod relationship_owner_preflight{
 use super::*;
 #[derive(PartialEq,Eq)]pub enum OpcRelationshipOwnerIndexEdit{Insert(usize)}
 pub struct OpcRelationshipOwnerPreflight;
 impl OpcRelationshipOwnerPreflight{pub fn authorized<D:relationship_preflight::OpcRelationshipPreflightSource>(&self,_:RetainedCloneRef<'_,D>,_:RetainedCloneRef<'_,D::Base>,_:&RetainedAllocationEffect<'_>)->Result<Option<OpcRelationshipOwnerIndexEdit>,ValueError>{Ok(Some(OpcRelationshipOwnerIndexEdit::Insert(3)))}}
}
struct Diff{row:OpcOwnerRow}impl relationship_preflight::OpcRelationshipPreflightSource for Diff{type Base=();fn row(&self)->&OpcOwnerRow{&self.row}}
"""
s=s.replace("impl<'a> AuthoredRelationshipOwner<'a>{", "impl<'a> AuthoredRelationshipOwner<'a>{")
# Add fake authored projection after the module, preserving the actual clone wrapper.
marker='#[path=CLONE] mod relationship_owner_clone;'
extra=r"""
mod relationship_owner_authored_api {
}
"""
# The pre-existing authored module gets only these additional public functions.
pos=s.index(marker)
s=s[:pos].replace('pub struct AuthoredRelationshipOwner', 'pub struct AuthoredRelationshipOwner')+s[pos:]
s=s.replace('pub fn row(&self)->RetainedCloneRef<\'a,OpcOwnerRow>{self.row}}\n}', '''pub fn row(&self)->RetainedCloneRef<'a,OpcOwnerRow>{self.row}}
 pub fn authored_owner_quote<D:crate::relationship_preflight::OpcRelationshipPreflightSource>()->Result<(crate::RetirementDemand,u64),crate::ValueError>{Ok((crate::RetirementDemand{copy_bytes:7,..Default::default()},1))}
 pub fn borrow_owner_for_quote<'a,D:crate::relationship_preflight::OpcRelationshipPreflightSource>(diff:crate::RetainedCloneRef<'a,D>,rank:usize)->Result<AuthoredRelationshipOwner<'a>,crate::ValueError>{Ok(AuthoredRelationshipOwner{rank,row:crate::RetainedCloneRef{data:diff.data.row(),id:(diff.id.0,0,0,0)}})}
 pub fn project_authored_owner<'a,D:crate::relationship_preflight::OpcRelationshipPreflightSource>(_:&crate::relationship_owner_preflight::OpcRelationshipOwnerPreflight,diff:crate::RetainedCloneRef<'a,D>,_:crate::RetainedCloneRef<'_,D::Base>,effect:&mut crate::RetainedAllocationEffect<'_>)->crate::RetainedWorkOutcome<Option<(AuthoredRelationshipOwner<'a>,crate::RetainedCloneProgress)>>{effect.performed(1).unwrap();crate::RetainedWorkOutcome{result:Ok(Some((borrow_owner_for_quote(diff,3).unwrap(),crate::RetainedCloneProgress{copied_items:1,copied_bytes:7,..Default::default()}))),work:1}}
}''')
s+=r"""
#[path=STAGE] mod relationship_owner_clone_stage;
fn stage_cut_case(cut:usize){
 let diff=Diff{row:OpcOwnerRow{key:"stage".into(),ids:vec!["r1".into(),"r2".into()],owner:"owner".into(),relationships:vec![]}};let d=RetainedCloneRef{data:&diff,id:(9,0,0,0)};let b=RetainedCloneRef{data:&(),id:(8,0,0,0)};let scan=relationship_owner_preflight::OpcRelationshipOwnerPreflight;let mut stage=relationship_owner_clone_stage::OwnerCloneStage::new(3);
 let mut recover=false;for _ in 0..cut{if stage.ready(){break}let mut answer=None;stage.advance_into(&scan,d,b,1024,10,&mut effect(usize::MAX,10,1),OriginalEffectReply{slot:&mut answer},recover).unwrap();recover=answer.is_none();}
 if recover{let mut answer=None;stage.close_into(None,1024,&mut effect(usize::MAX,10,1),OriginalEffectReply{slot:&mut answer},false).unwrap();assert!(answer.unwrap().is_err());let mut answer=None;stage.advance_into(&scan,d,b,1024,10,&mut effect(usize::MAX,10,1),OriginalEffectReply{slot:&mut answer},true).unwrap();assert!(answer.is_some());}
 for _ in 0..10{if stage.empty(){return}let mut no=None;stage.close_into(None,1024,&mut effect(0,10,1),OriginalEffectReply{slot:&mut no},false).unwrap();assert!(no.is_some());let mut answer=None;if stage.requires_original_control(){let mut loan=OriginalRetirementCloseLoan{issuer:1,phantom:Default::default()};stage.close_into(Some(&mut loan),1024,&mut effect(usize::MAX,10,1),OriginalEffectReply{slot:&mut answer},false).unwrap();}else{stage.close_into(None,1024,&mut effect(usize::MAX,10,1),OriginalEffectReply{slot:&mut answer},false).unwrap();}assert!(answer.unwrap().is_ok());}panic!("stage close stalled")
}
fn stage_cleanup_case(){
 let diff=Diff{row:OpcOwnerRow{key:"stage".into(),ids:vec!["r1".into(),"r2".into()],owner:"owner".into(),relationships:vec![]}};let d=RetainedCloneRef{data:&diff,id:(9,0,0,0)};let b=RetainedCloneRef{data:&(),id:(8,0,0,0)};let scan=relationship_owner_preflight::OpcRelationshipOwnerPreflight;let mut stage=relationship_owner_clone_stage::OwnerCloneStage::new(3);
 let mut recover=false;for _ in 0..10{if stage.ready(){break}let mut answer=None;stage.advance_into(&scan,d,b,1024,10,&mut effect(usize::MAX,10,1),OriginalEffectReply{slot:&mut answer},recover).unwrap();recover=answer.is_none()}assert!(stage.ready());
 let mut wrong=None;assert!(stage.close_into(None,1024,&mut effect(usize::MAX,10,2),OriginalEffectReply{slot:&mut wrong},false).is_err());let mut denied=None;stage.close_into(None,1024,&mut effect(0,10,1),OriginalEffectReply{slot:&mut denied},false).unwrap();assert!(stage.ready());
 let mut answer=None;stage.close_into(None,1024,&mut effect(usize::MAX,10,1),OriginalEffectReply{slot:&mut answer},false).unwrap();assert!(!stage.ready());assert!(stage.take_slot_for_insert(&effect(usize::MAX,1,1)).is_err());let mut denied=None;assert!(stage.advance_into(&scan,d,b,1024,10,&mut effect(usize::MAX,10,1),OriginalEffectReply{slot:&mut denied},false).is_err());
 while stage.output_close_demand().unwrap().is_some(){let mut answer=None;stage.close_into(None,1024,&mut effect(usize::MAX,10,1),OriginalEffectReply{slot:&mut answer},false).unwrap();}
 let mut answer=None;stage.close_into(None,1024,&mut effect(usize::MAX,10,1),OriginalEffectReply{slot:&mut answer},false).unwrap();
 let mut loan=OriginalRetirementCloseLoan{issuer:1,phantom:Default::default()};let mut answer=None;stage.close_into(Some(&mut loan),1024,&mut effect(usize::MAX,10,1),OriginalEffectReply{slot:&mut answer},false).unwrap();
 let mut answer=None;stage.close_into(None,1024,&mut effect(usize::MAX,10,1),OriginalEffectReply{slot:&mut answer},false).unwrap();assert!(matches!(answer.unwrap().unwrap(),RetainedCloneStep::Progress(_)));assert!(stage.empty());let mut answer=None;stage.close_into(None,1024,&mut effect(usize::MAX,10,1),OriginalEffectReply{slot:&mut answer},false).unwrap();assert!(matches!(answer.unwrap().unwrap(),RetainedCloneStep::Complete(_)));
}
fn stage_case(){
 let diff=Diff{row:OpcOwnerRow{key:"stage-close".into(),ids:vec!["r1".into(),"r2".into()],owner:"owner".into(),relationships:vec![]}};let d=RetainedCloneRef{data:&diff,id:(9,0,0,0)};let b=RetainedCloneRef{data:&(),id:(8,0,0,0)};let scan=relationship_owner_preflight::OpcRelationshipOwnerPreflight;let mut stage=relationship_owner_clone_stage::OwnerCloneStage::new(3);
 let mut recover=false;let mut pending=0;for _ in 0..10{if stage.ready(){break}let mut answer=None;stage.advance_into(&scan,d,b,1024,10,&mut effect(usize::MAX,10,1),OriginalEffectReply{slot:&mut answer},recover).unwrap();if recover{assert_eq!(answer.as_ref().unwrap().as_ref().unwrap().progress().copied_bytes,7)}recover=answer.is_none();if recover{pending+=1}}assert_eq!(pending,1);assert!(stage.ready());
 let mut output=None;stage.handoff(&mut output,&mut effect(usize::MAX,1,1)).unwrap();assert!(output.is_some());assert_eq!(stage.quote(d,1024,10).unwrap().1,0);
 let mut answer=None;stage.close_into(None,1024,&mut effect(usize::MAX,10,1),OriginalEffectReply{slot:&mut answer},false).unwrap();
 let mut loan=OriginalRetirementCloseLoan{issuer:1,phantom:Default::default()};let mut answer=None;stage.close_into(Some(&mut loan),1024,&mut effect(usize::MAX,10,1),OriginalEffectReply{slot:&mut answer},false).unwrap();assert!(answer.is_none());assert_eq!(stage.pending_loaned(),Some(true));assert!(stage.requires_original_control());assert!(!stage.requires_original_birth());let mut answer=None;stage.close_into(Some(&mut loan),1024,&mut effect(usize::MAX,10,1),OriginalEffectReply{slot:&mut answer},true).unwrap();assert!(answer.unwrap().is_ok());
 let mut answer=None;stage.close_into(None,1024,&mut effect(usize::MAX,10,1),OriginalEffectReply{slot:&mut answer},false).unwrap();assert!(matches!(answer.unwrap().unwrap(),RetainedCloneStep::Progress(_)));assert!(stage.empty());let mut answer=None;stage.close_into(None,1024,&mut effect(usize::MAX,10,1),OriginalEffectReply{slot:&mut answer},false).unwrap();assert!(matches!(answer.unwrap().unwrap(),RetainedCloneStep::Complete(_)));
}
"""
root=Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎒️zip/📦️opc/🔺️diff/🧳️retained').resolve()
s=s.replace('CLONE',json.dumps(str(root.parent/'🧳️owner-retained'/'relationship-owner-clone.rs'),ensure_ascii=False)).replace('STAGE',json.dumps(str(root.parent/'🧳️owner-retained'/'relationship-owner-clone-stage.rs'),ensure_ascii=False))
generated=ticket/'🗑️generated';generated.mkdir(exist_ok=True);path=generated/'relationship-owner-clone-stage-law.rs';path.write_text(s);exe=generated/'relationship-owner-clone-stage-law'
subprocess.run(['rustc','--edition=2021','-Awarnings',str(path),'-o',str(exe)],check=True);subprocess.run([str(exe)],check=True)
print('owner clone stage: actual stage/wrapper, shaped projection, cursor and reply routing passed')
