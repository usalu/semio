"""🧪 Exercise actual relationship plan and tracked Post over shaped native receipts."""
from pathlib import Path
import subprocess,json
ticket=Path(__file__).parent
fixture=ticket/'audit-zip-relationship-modify.py';scope={'__file__':str(fixture)}
exec(compile(fixture.read_text().split('s+=r"""',1)[0],str(fixture),'exec'),scope)
rust=scope['s'];source=scope['source'];root=source.parent
rust=rust.replace('extern crate self as semio_framework_value;', 'extern crate self as semio_framework_value; extern crate self as semio_os_kernel;')
rust=rust.replace('pub enum RetainedCloneStep { Progress(RetainedCloneProgress), Complete(RetainedCloneProgress) }','pub enum RetainedCloneStep { Progress(RetainedCloneProgress), Complete(RetainedCloneProgress) }\nimpl RetainedCloneStep { fn progress(&self)->RetainedCloneProgress { match self { Self::Progress(p)|Self::Complete(p)=>*p } } }')
rust=rust.replace(' for flags in 1..8 { for accepted in [false,true] { modify_case(flags,false,accepted); } modify_case(flags,true,true); }',' for remove in [false,true] { for accepted in [false,true] { plan_case(remove,accepted); } for cut in 0..6{plan_cancel(remove,cut);} } plan_noop();')
rust+=r'''
#[derive(Clone,Copy,PartialEq,Eq)] pub enum OriginalConstructionAcceptStatus { Accepted, Refused }
mod native_decoding {
 use super::*;
 pub fn allocate_empty_vec<T>(count:usize,actual:&mut Option<usize>)->Result<Vec<T>,ValueError>{if actual.is_some(){return Err(ValueError)}let mut v=Vec::<T>::new();v.try_reserve_exact(count).map_err(|_|ValueError)?;*actual=Some(v.capacity()*std::mem::size_of::<T>());Ok(v)}
 #[derive(Clone,Copy)] pub struct OriginalConstructionPostIdentity(u64,u64,u64);
 pub struct OriginalConstructionPostProof<'a>(pub u64,pub u64,pub u64,pub OriginalConstructionAcceptStatus,pub std::marker::PhantomData<&'a()>);
 impl OriginalConstructionPostProof<'_>{pub fn status(&self)->OriginalConstructionAcceptStatus{self.3}}
 impl OriginalConstructionPostIdentity {
  pub fn from_effect(e:&RetainedAllocationEffect<'_>)->Result<Self,ValueError>{Ok(Self(e.stamp.ok_or(ValueError)?,e.issuer,5))}
  pub fn accepts(&self,p:&OriginalConstructionPostProof<'_>)->bool{self.0==p.0&&self.1==p.1&&self.2==p.2}
 }
}
pub enum RetainedDiffPreflightAdvance { Progress(RetainedCloneProgress), Ready(RetainedCloneProgress,bool) }
#[path=PHYSICAL] mod relationship_physical;
#[path=TRACKED] mod tracked_post;
#[path=APPLY] mod relationship_apply;
#[path=MODIFY] mod relationship_modify;
impl relationship_apply::OpcRelationshipApplySource for OpcDiff {fn relationship_owners_mut(base:&mut OpcRelationshipOwners)->&mut OpcRelationshipOwners{base}}
fn effect(work:u64)->RetainedAllocationEffect<'static>{RetainedAllocationEffect{actual:None,grant:usize::MAX,remaining:work,done:0,issuer:1,stamp:None,phantom:std::marker::PhantomData}}
fn fixture(remove:bool,noop:bool)->(OpcDiff,OpcRelationshipOwners,OpcRelationshipOwners){
 let before=OpcRelationshipOwners(vec![("sheet".into(),(0..4).map(|i|Rel{id:format!("rId{i}"),rel_type:format!("type{i}"),target:format!("path{i}"),target_mode:OpcTargetMode::Internal}).collect())]);let post=before.clone();
 let edit=if remove{Owned::Remove(Remove{id:"rId0".into(),index:0})}else{Owned::Move(Move{id:"rId0".into(),from:0,to:if noop{0}else{3}})};
 (OpcDiff{owner:"sheet".into(),edit},before,post)
}
fn prepare(plan:&mut relationship_apply::RelationshipPlan,d:retained_clone::RetainedCloneRef<'_,OpcDiff>,b:retained_clone::RetainedCloneRef<'_,OpcRelationshipOwners>,post:&OpcRelationshipOwners){
 let p=retained_clone::RetainedCloneRef{data:post,id:(3,0,0,0)};
 for _ in 0..1000{let(_,w)=plan.preflight_quote(4,5);if let RetainedDiffPreflightAdvance::Ready(_,true)=plan.preflight(d,b,p,4,5,&mut effect(w)).unwrap(){return}}panic!("preflight")
}
fn close(plan:&mut relationship_apply::RelationshipPlan){
 for _ in 0..10{if plan.empty(){return} let mut no=effect(0);assert_eq!(plan.close(&mut no).unwrap().progress().copied_items,0);plan.close(&mut effect(1)).unwrap();}panic!("close")
}
fn plan_case(remove:bool,accepted:bool){
 let(diff,before,mut post)=fixture(remove,false);let d=retained_clone::RetainedCloneRef{data:&diff,id:(1,0,0,0)};let b=retained_clone::RetainedCloneRef{data:&before,id:(2,0,0,0)};
 let mut plan=relationship_apply::RelationshipPlan::default();prepare(&mut plan,d,b,&post);let mut tracked=0;
 for _ in 0..100{let(_,w)=plan.commit_quote(d).unwrap();let mut denied=effect(0);assert_eq!(plan.commit(d,b,&mut post,w,&mut denied).unwrap().progress().copied_items,0);
  if plan.post_demand().is_some(){tracked+=1;assert!(plan.commit(d,b,&mut post,w,&mut effect(w)).is_err());let mut action=effect(w);action.stamp=Some(4);assert!(matches!(plan.commit(d,b,&mut post,w,&mut action).unwrap(),RetainedCloneStep::Complete(_)));break}
  plan.commit(d,b,&mut post,w,&mut effect(w)).unwrap();
 }
 assert_eq!(tracked,1);assert!(plan.post_pending());assert!(plan.close(&mut effect(1)).is_err());
 let status=if accepted{OriginalConstructionAcceptStatus::Accepted}else{OriginalConstructionAcceptStatus::Refused};
 let wrong=native_decoding::OriginalConstructionPostProof(4,1,6,status,Default::default());assert!(plan.acknowledge(d,b,&post,&wrong,&mut effect(2),false).is_err());
 let proof=native_decoding::OriginalConstructionPostProof(4,1,5,status,Default::default());let mut denied=effect(2);denied.grant=0;assert_eq!(plan.acknowledge(d,b,&post,&proof,&mut denied,false).unwrap().copied_items,0);assert!(plan.post_pending());
 plan.acknowledge(d,b,&post,&proof,&mut effect(2),false).unwrap();assert!(!plan.post_pending());close(&mut plan);
}
fn plan_cancel(remove:bool,cut:usize){
 let(diff,before,mut post)=fixture(remove,false);let d=retained_clone::RetainedCloneRef{data:&diff,id:(1,0,0,0)};let b=retained_clone::RetainedCloneRef{data:&before,id:(2,0,0,0)};let mut plan=relationship_apply::RelationshipPlan::default();prepare(&mut plan,d,b,&post);
 for _ in 0..cut{if plan.post_demand().is_some(){break}let(_,w)=plan.commit_quote(d).unwrap();plan.commit(d,b,&mut post,w,&mut effect(w)).unwrap();}
 assert!(!plan.post_pending());close(&mut plan);
}
fn plan_noop(){
 let(diff,before,mut post)=fixture(false,true);let d=retained_clone::RetainedCloneRef{data:&diff,id:(1,0,0,0)};let b=retained_clone::RetainedCloneRef{data:&before,id:(2,0,0,0)};let mut plan=relationship_apply::RelationshipPlan::default();prepare(&mut plan,d,b,&post);
 for _ in 0..10{assert!(plan.post_demand().is_none());let(_,w)=plan.commit_quote(d).unwrap();if matches!(plan.commit(d,b,&mut post,w,&mut effect(w)).unwrap(),RetainedCloneStep::Complete(_)){close(&mut plan);return}}panic!("noop")
}
'''
for key,name in [('PHYSICAL','relationship-physical.rs'),('TRACKED','tracked-post.rs'),('APPLY','relationship-apply.rs'),('MODIFY','relationship-modify.rs')]:rust=rust.replace(key,json.dumps(str(root/name),ensure_ascii=False))
rust=rust.replace('SOURCE',json.dumps(str(source.with_name('relationship-preflight.rs')),ensure_ascii=False)).replace('POST',json.dumps(str(source.with_name('relationship-post.rs')),ensure_ascii=False))
generated=ticket/'🗑️generated';generated.mkdir(exist_ok=True)
path=generated/'relationship-plan-law.rs';path.write_text(rust);binary=generated/'relationship-plan-law'
subprocess.run(['rustc','--edition=2021','-Awarnings',str(path),'-o',str(binary)],check=True)
subprocess.run([str(binary)],check=True)
print('relationship plan Move/Remove actual tracked Post, refusal and cancellation laws passed')
