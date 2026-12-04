"""🧪 Exercise actual whole-owner plan through its tracked Post and nested cleanup."""
from pathlib import Path
import subprocess,json
ticket=Path(__file__).parent
fixture=ticket/'audit-zip-relationship-owner-remove.py';scope={'__file__':str(fixture)}
exec(compile(fixture.read_text().split('\n'+'s+=r"""',1)[0],str(fixture),'exec'),scope)
s=scope['s']
s=s.replace('pub enum RetainedCloneStep { Progress(RetainedCloneProgress), Complete(RetainedCloneProgress) }','pub enum RetainedCloneStep { Progress(RetainedCloneProgress), Complete(RetainedCloneProgress) }\nimpl RetainedCloneStep { fn progress(&self)->RetainedCloneProgress { match self { Self::Progress(p)|Self::Complete(p)=>*p } } }')
s=s.replace('issuer:u64, phantom:', 'issuer:u64, stamp:Option<u64>, phantom:').replace('issuer:1,phantom:', 'issuer:1,stamp:None,phantom:').replace('issuer:2,phantom:', 'issuer:2,stamp:None,phantom:')
s=s.replace('pub mod retained_clone {','pub mod retained_clone { pub use crate::OriginalConstructionAcceptStatus;')
s=s.replace(' for cut in 0..5 { remove_case(cut,false); } remove_case(100,true);',' for accepted in [false,true] { plan_case(accepted,1000); } for cut in 0..8{plan_case(true,cut);}')
s+=r"""
#[path=OWNER] mod relationship_owner_preflight;
#[path=OWNERPOST] mod relationship_owner_post;
mod relationship_owner_growth {
 pub struct OpcRelationshipOwnerGrowth;
 impl OpcRelationshipOwnerGrowth {
  pub(crate) fn validates_rebind(
   &self,_:crate::relationship_owner_preflight::OpcRelationshipOwnerIndexEdit,_:(usize,usize),
   _:(u64,usize,usize,usize),_:(u64,usize,usize,usize),_:&crate::opc::OpcRelationshipOwners,
   _:&crate::RetainedAllocationEffect<'_>,
  )->Result<bool,crate::ValueError>{Err(crate::ValueError)}
 }
}
#[path=REMOVE] mod relationship_owner_remove;
#[path=TRACKED] mod tracked_post;
#[path=PLAN] mod relationship_owner_apply;
pub enum RetainedDiffPreflightAdvance { Progress(RetainedCloneProgress), Ready(RetainedCloneProgress,bool) }
mod relationship_apply {
 pub trait OpcRelationshipApplySource:crate::relationship_preflight::OpcRelationshipPreflightSource {
  fn relationship_owners_mut(base:&mut Self::Base)->&mut crate::opc::OpcRelationshipOwners;
 }
 impl OpcRelationshipApplySource for crate::opc::diff::OpcDiff {
  fn relationship_owners_mut(base:&mut Self::Base)->&mut crate::opc::OpcRelationshipOwners{base}
 }
}
#[derive(Clone,Copy,PartialEq,Eq)] pub enum OriginalConstructionAcceptStatus { Accepted,Refused }
mod native_decoding {
 use super::*;
 #[derive(Clone,Copy)] pub struct OriginalConstructionPostIdentity(u64,u64,u64);
 pub struct OriginalConstructionPostProof<'a>(pub u64,pub u64,pub u64,pub OriginalConstructionAcceptStatus,pub std::marker::PhantomData<&'a()>);
 impl OriginalConstructionPostProof<'_>{pub fn status(&self)->OriginalConstructionAcceptStatus{self.3}}
 impl OriginalConstructionPostIdentity {
  pub fn from_effect(e:&RetainedAllocationEffect<'_>)->Result<Self,ValueError>{Ok(Self(e.stamp.ok_or(ValueError)?,e.issuer,5))}
  pub fn accepts(&self,p:&OriginalConstructionPostProof<'_>)->bool{self.0==p.0&&self.1==p.1&&self.2==p.2}
 }
}
fn fx(work:u64)->RetainedAllocationEffect<'static>{RetainedAllocationEffect{grant:usize::MAX,remaining:work,done:0,issuer:1,stamp:None,phantom:std::marker::PhantomData}}
fn owner_ids(o:&OpcRelationshipOwners)->Vec<(usize,usize,Vec<usize>)>{o.0.iter().map(|(k,r)|(k.as_ptr() as usize,r.as_ptr() as usize,r.iter().map(|x|x.id.as_ptr() as usize).collect())).collect()}
fn close_plan(plan:&mut relationship_owner_apply::RelationshipOwnerPlan)->usize{
 let mut count=0;while !plan.empty(){assert!(count<10);let mut no=fx(0);assert!(matches!(plan.close(&mut no).unwrap(),RetainedCloneStep::Progress(_)));assert_eq!(no.done,0);assert!(matches!(plan.close(&mut fx(1)).unwrap(),RetainedCloneStep::Progress(_)));count+=1}count
}
fn plan_case(accepted:bool,cut:usize){
 let base=OpcRelationshipOwners((0..4).map(|i|(format!("owner{i}"),(0..2).map(|j|Rel{id:format!("r{i}{j}"),rel_type:"type".into(),target:"path".into(),target_mode:0}).collect())).collect());let mut post=base.clone();let original=owner_ids(&post);let backing=post.as_rows().as_ptr() as usize;
 let diff=OpcDiff{owner:String::new(),edit:Owned::Modify(Modify{id:String::new()}),structural:Some(OwnerOwned::Remove(OwnerRemove{id:"owner0".into(),index:0}))};
 let d=RetainedCloneRef{data:&diff,id:(1,0,0,0)};let b=RetainedCloneRef{data:&base,id:(2,0,0,0)};let p=RetainedCloneRef{data:&post,id:(3,0,0,0)};
 let mut plan=relationship_owner_apply::RelationshipOwnerPlan::default();let mut ready=false;
 for _ in 0..1000{let(_,w)=plan.preflight_quote(4,5);if let RetainedDiffPreflightAdvance::Ready(_,true)=plan.preflight(d,b,p,4,5,&mut fx(w)).unwrap(){ready=true;break}}assert!(ready);
 let mut tracked=0;
 for _ in 0..cut{let(_,w)=plan.commit_quote();let mut no=fx(0);assert_eq!(plan.commit(d,b,&mut post,w,&mut no,ApplyCapability).unwrap().progress().copied_items,0);
  if plan.post_demand().is_some(){tracked+=1;assert!(plan.commit(d,b,&mut post,w,&mut fx(w),ApplyCapability).is_err());let mut action=fx(w);action.stamp=Some(4);assert!(matches!(plan.commit(d,b,&mut post,w,&mut action,ApplyCapability).unwrap(),RetainedCloneStep::Complete(_)));break}
  plan.commit(d,b,&mut post,w,&mut fx(w),ApplyCapability).unwrap();
 }
 if tracked==0{assert!(!plan.post_pending());close_plan(&mut plan);return}
 assert_eq!(tracked,1);assert!(plan.post_pending());assert!(plan.close(&mut fx(1)).is_err());
 let status=if accepted{OriginalConstructionAcceptStatus::Accepted}else{OriginalConstructionAcceptStatus::Refused};
 let wrong=native_decoding::OriginalConstructionPostProof(4,1,6,status,Default::default());assert!(plan.acknowledge(d,b,&post,&wrong,&mut fx(2),false).is_err());
 let proof=native_decoding::OriginalConstructionPostProof(4,1,5,status,Default::default());let mut denied=fx(2);denied.grant=0;assert_eq!(plan.acknowledge(d,b,&post,&proof,&mut denied,false).unwrap().copied_items,0);assert!(plan.post_pending());
 plan.acknowledge(d,b,&post,&proof,&mut fx(2),false).unwrap();assert!(!plan.post_pending());assert_eq!(owner_ids(&post),original[1..]);assert_eq!(post.as_rows().as_ptr() as usize,backing);
 assert_eq!(close_plan(&mut plan),4);
}
"""
root=Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎒️zip/📦️opc/🔺️diff/🧳️retained').resolve()
for k,p in [('OWNERPOST',root.parent/'🧳️owner-retained'/'relationship-owner-post.rs'),('OWNER',root.parent/'🧳️owner-retained'/'relationship-owner-preflight.rs'),('REMOVE',root.parent/'🧳️owner-retained'/'relationship-owner-remove.rs'),('TRACKED',root/'tracked-post.rs'),('PLAN',root.parent/'🧳️owner-retained'/'relationship-owner-apply.rs'),('SOURCE',root/'relationship-preflight.rs'),('POST',root/'relationship-post.rs')]:s=s.replace(k,json.dumps(str(p),ensure_ascii=False))
generated=ticket/'🗑️generated';generated.mkdir(exist_ok=True);path=generated/'relationship-owner-plan-law.rs';path.write_text(s);exe=generated/'relationship-owner-plan-law'
subprocess.run(['rustc','--edition=2021','-Awarnings',str(path),'-o',str(exe)],check=True);subprocess.run([str(exe)],check=True)
print('whole relationship owner plan: actual tracked Post, denial, cancellation and nested close passed')
