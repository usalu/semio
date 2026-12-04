"""🧪 Exercise actual staged whole-owner insertion plan and original allocation custody."""
from pathlib import Path
import subprocess,json
ticket=Path(__file__).parent
fixture=ticket/'audit-zip-relationship-owner-plan.py';scope={'__file__':str(fixture)}
exec(compile(fixture.read_text().split(chr(10)+'s+=r"""',1)[0],str(fixture),'exec'),scope)
s=scope['s']
s=s.replace('copy_bytes:usize, depth:usize, release_bytes:usize', 'copy_bytes:usize, depth:usize, release_bytes:usize, capacity_bytes:usize')
s=s.replace('copied_items:usize, copied_bytes:usize, released_bytes:usize', 'copied_items:usize, copied_bytes:usize, released_bytes:usize, retained_capacity_bytes:usize')
s=s.replace('g>=d.copy_bytes && g>=d.release_bytes','g>=d.copy_bytes && g>=d.release_bytes && g>=d.capacity_bytes')
s=s.replace('issuer:u64, stamp:Option<u64>, phantom:', 'issuer:u64, stamp:Option<u64>, actual:Option<usize>, phantom:')
s=s.replace('issuer:1,stamp:None,phantom:', 'issuer:1,stamp:None,actual:None,phantom:').replace('issuer:2,stamp:None,phantom:', 'issuer:2,stamp:None,actual:None,phantom:')
s=s.replace('fn grant(&self)->usize{self.grant}', 'fn grant(&self)->usize{self.grant} fn actual(&mut self)->&mut Option<usize>{&mut self.actual}')
s=s.replace('pub fn as_rows(&self)', ''' pub fn replace_owner_row_for_apply(&mut self,i:usize,row:(String,Vec<Rel>),_:crate::ApplyCapability)->Result<(String,Vec<Rel>),(String,Vec<Rel>)>{match self.0.get_mut(i){Some(v)=>Ok(std::mem::replace(v,row)),None=>Err(row)}}
 pub fn exchange_owner_backing_for_apply(&mut self,rows:&mut Vec<(String,Vec<Rel>)>,_:crate::ApplyCapability){std::mem::swap(&mut self.0,rows)}
 pub fn as_rows(&self)''')
s=s.replace('pub struct OwnerRow{pub owner:String,pub relationships:Vec<Rel>}', 'pub struct OwnerRow{pub owner:String,pub relationships:Vec<Rel>} pub type OpcOwnerRow=OwnerRow;')
s=s.replace(' for accepted in [false,true] { plan_case(accepted,1000); } for cut in 0..8{plan_case(true,cut);}', ' for spare in [false,true] { for accepted in [false,true] { insert_case(spare,accepted,1000); } for cut in 0..15 { insert_case(spare,true,cut); } }')
s+=r"""
#[path=OWNER] mod relationship_owner_preflight;
#[path=OWNERPOST] mod relationship_owner_post;
#[path=GROWTH] mod relationship_owner_growth;
#[path=STORAGE] mod row_storage_growth;
#[path=INSERT] mod relationship_owner_insert;
#[path=PLAN] mod relationship_owner_insert_plan;
#[path=TRACKED] mod tracked_post;
#[derive(Clone,Copy,PartialEq,Eq)] pub enum OriginalConstructionAcceptStatus{Accepted,Refused}
mod native_decoding {
 use super::*;
 pub fn allocate_empty_vec<T>(count:usize,actual:&mut Option<usize>)->Result<Vec<T>,ValueError>{if actual.is_some(){return Err(ValueError)}let mut v=Vec::<T>::new();v.try_reserve_exact(count).map_err(|_|ValueError)?;*actual=Some(v.capacity()*std::mem::size_of::<T>());Ok(v)}
 #[derive(Clone,Copy)]pub struct OriginalConstructionPostIdentity(u64,u64,u64);
 pub struct OriginalConstructionPostProof<'a>(pub u64,pub u64,pub u64,pub OriginalConstructionAcceptStatus,pub std::marker::PhantomData<&'a()>);
 impl OriginalConstructionPostProof<'_>{pub fn status(&self)->OriginalConstructionAcceptStatus{self.3}}
 impl OriginalConstructionPostIdentity{pub fn from_effect(e:&RetainedAllocationEffect<'_>)->Result<Self,ValueError>{Ok(Self(e.stamp.ok_or(ValueError)?,e.issuer,5))}pub fn accepts(&self,p:&OriginalConstructionPostProof<'_>)->bool{self.0==p.0&&self.1==p.1&&self.2==p.2}}
}
fn fx(work:u64)->RetainedAllocationEffect<'static>{RetainedAllocationEffect{grant:usize::MAX,remaining:work,done:0,issuer:1,stamp:None,actual:None,phantom:Default::default()}}
fn owner_ids(o:&OpcRelationshipOwners)->Vec<(usize,usize,Vec<usize>)>{o.0.iter().map(|(k,r)|(k.as_ptr() as usize,r.as_ptr() as usize,r.iter().map(|x|x.id.as_ptr() as usize).collect())).collect()}
fn close_plan(plan:&mut relationship_owner_insert_plan::RelationshipOwnerInsertionPlan)->(usize,usize){
 let mut n=0;let mut released=0;
 while !plan.empty(){assert!(n<40);let mut no=fx(0);assert!(matches!(plan.close(&mut no).unwrap(),RetainedCloneStep::Progress(_)));assert_eq!(no.done,0);
  released+=plan.close(&mut fx(1)).unwrap().progress().released_bytes;n+=1;
 }
 (n,released)
}
fn row_bytes(key:&String, rows:&Vec<Rel>)->usize{
 key.capacity()+rows.capacity()*std::mem::size_of::<Rel>()+rows.iter().map(|r|r.id.capacity()+r.rel_type.capacity()+r.target.capacity()).sum::<usize>()
}
fn owners_bytes(rows:&OpcRelationshipOwners)->usize{
 rows.0.capacity()*std::mem::size_of::<(String,Vec<Rel>)>()+rows.0.iter().map(|(key,rows)|row_bytes(key,rows)).sum::<usize>()
}
fn stage_bytes(stage:&Option<OwnerRow>)->usize{stage.as_ref().map_or(0,|row|row_bytes(&row.owner,&row.relationships))}
fn insert_case(spare:bool,accepted:bool,cut:usize){
 let base=OpcRelationshipOwners([0,2,3].into_iter().map(|i|(format!("owner{i}"),(0..2).map(|j|Rel{id:format!("r{i}{j}"),rel_type:"type".into(),target:"path".into(),target_mode:0}).collect())).collect());let mut post=base.clone();post.0=std::mem::take(&mut post.0).into_boxed_slice().into_vec();if spare{post.0.reserve(1)}assert_eq!(post.0.capacity()>post.0.len(),spare);
 let original=owner_ids(&post);let outer=post.as_rows().as_ptr() as usize;
 let new=||OwnerRow{owner:"owner1".into(),relationships:vec![Rel{id:"new0".into(),rel_type:"type".into(),target:"path".into(),target_mode:0},Rel{id:"new1".into(),rel_type:"type".into(),target:"path".into(),target_mode:0}]};
 let diff=OpcDiff{owner:String::new(),edit:Owned::Modify(Modify{id:String::new()}),structural:Some(OwnerOwned::Insert(OwnerInsert{index:1,row:new()}))};let mut staged=Some(new());let staged_id=(staged.as_ref().unwrap().owner.as_ptr() as usize,staged.as_ref().unwrap().relationships.as_ptr() as usize,staged.as_ref().unwrap().relationships.iter().map(|r|r.id.as_ptr() as usize).collect::<Vec<_>>());
 let d=RetainedCloneRef{data:&diff,id:(1,0,0,0)};let b=RetainedCloneRef{data:&base,id:(2,0,0,0)};let p=RetainedCloneRef{data:&post,id:(3,0,0,0)};
 let mut scan=relationship_owner_preflight::OpcRelationshipOwnerPreflight::begin(d,b,&mut fx(1)).result.unwrap().unwrap();while !scan.ready(){scan.advance(d,b,4,&mut fx(5)).result.unwrap();}
 let mut proof=None;loop{if matches!(relationship_owner_post::OpcRelationshipOwnerPostCheck::advance(&mut proof,&scan,d,b,p,4,&mut fx(5)).unwrap(),RetainedCloneStep::Complete(_)){break}}
 let mut plan=relationship_owner_insert_plan::RelationshipOwnerInsertionPlan::default();let mut tracked=0;
 let before=owners_bytes(&post)+stage_bytes(&staged);let mut born=0;
 for _ in 0..cut {
  let(_,w)=plan.quote(&post).unwrap();let mut no=fx(0);assert_eq!(plan.advance(proof.as_mut().unwrap(),&scan,d,b,&mut post,&mut staged,w,&mut no,ApplyCapability).unwrap().progress().copied_items,0);
  if plan.post_demand().is_some(){tracked+=1;assert!(plan.advance(proof.as_mut().unwrap(),&scan,d,b,&mut post,&mut staged,w,&mut fx(w),ApplyCapability).is_err());let mut action=fx(w);action.stamp=Some(4);assert!(matches!(plan.advance(proof.as_mut().unwrap(),&scan,d,b,&mut post,&mut staged,w,&mut action,ApplyCapability).unwrap(),RetainedCloneStep::Complete(_)));break}
  born+=plan.advance(proof.as_mut().unwrap(),&scan,d,b,&mut post,&mut staged,w,&mut fx(w),ApplyCapability).unwrap().progress().retained_capacity_bytes;
 }
 if tracked==0{assert!(!plan.post_pending());if let Some(row)=&staged{assert_eq!(row.owner.as_ptr() as usize,staged_id.0);assert_eq!(row.relationships.as_ptr() as usize,staged_id.1)}let (_,released)=close_plan(&mut plan);assert_eq!(owners_bytes(&post)+stage_bytes(&staged)+released,before+born,"cancelled ownership at cut {cut}");return}
 assert_eq!(tracked,1);assert!(plan.post_pending());assert!(plan.close(&mut fx(1)).is_err());
 let status=if accepted{OriginalConstructionAcceptStatus::Accepted}else{OriginalConstructionAcceptStatus::Refused};
 let wrong=native_decoding::OriginalConstructionPostProof(4,1,6,status,Default::default());assert!(plan.acknowledge(&scan,d,b,&post,&wrong,&mut fx(2),false).is_err());
 let proof=native_decoding::OriginalConstructionPostProof(4,1,5,status,Default::default());let mut no=fx(2);no.grant=0;assert_eq!(plan.acknowledge(&scan,d,b,&post,&proof,&mut no,false).unwrap().copied_items,0);plan.acknowledge(&scan,d,b,&post,&proof,&mut fx(2),false).unwrap();
 assert!(staged.is_none());assert_eq!(post.0.iter().map(|(k,_)|k.as_str()).collect::<Vec<_>>(),vec!["owner0","owner1","owner2","owner3"]);
 let after=owner_ids(&post);assert_eq!(vec![after[0].clone(),after[2].clone(),after[3].clone()],original);assert_eq!(after[1],staged_id);assert_eq!(post.as_rows().as_ptr() as usize==outer,spare);close_plan(&mut plan);
}
"""
root=Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎒️zip/📦️opc/🔺️diff/🧳️retained').resolve()
for k,p in [('OWNERPOST',root.parent/'🧳️owner-retained'/'relationship-owner-post.rs'),('OWNER',root.parent/'🧳️owner-retained'/'relationship-owner-preflight.rs'),('GROWTH',root.parent/'🧳️owner-retained'/'relationship-owner-growth.rs'),('STORAGE',root/'row-storage-growth.rs'),('INSERT',root.parent/'🧳️owner-retained'/'relationship-owner-insert.rs'),('PLAN',root.parent/'🧳️owner-retained'/'relationship-owner-insert-plan.rs'),('TRACKED',root/'tracked-post.rs'),('SOURCE',root/'relationship-preflight.rs'),('POST',root/'relationship-post.rs')]:s=s.replace(k,json.dumps(str(p),ensure_ascii=False))
generated=ticket/'🗑️generated';generated.mkdir(exist_ok=True);path=generated/'relationship-owner-insert-plan-law.rs';path.write_text(s);exe=generated/'relationship-owner-insert-plan-law'
subprocess.run(['rustc','--edition=2021','-Awarnings',str(path),'-o',str(exe)],check=True);subprocess.run([str(exe)],check=True)
print('whole owner insertion plan: full/spare growth, receipts and cancellation passed')
