"""🧪 Exercise actual sparse relationship modification and staged custody."""
from pathlib import Path
import subprocess,json
ticket=Path(__file__).parent
fixture=ticket/'audit-zip-relationship-authored.py';scope={'__file__':str(fixture)}
exec(compile(fixture.read_text().split('extra=r"""',1)[0],str(fixture),'exec'),scope)
s=scope['s'];source=scope['source'];root=source.parent
s=s.replace('pub fn owner_count(&self)->usize{self.0.len()}', 'pub fn group_at_mut(&mut self,i:usize)->Option<(&str,&mut Vec<Rel>)>{self.0.get_mut(i).map(|(k,v)|(k.as_str(),v))} pub fn owner_count(&self)->usize{self.0.len()}')
s=s.replace(' CASES\n for variant in 0..4{post_case(variant);} for variant in 0..9{authored_case(variant);}', ' for flags in 1..8 { for accepted in [false,true] { modify_case(flags,false,accepted); } modify_case(flags,true,true); }')
s=s.replace('issuer:u64, phantom:', 'issuer:u64, stamp:Option<u64>, phantom:').replace('issuer:1,phantom:', 'issuer:1,stamp:None,phantom:').replace('issuer:2,phantom:', 'issuer:2,stamp:None,phantom:')
s=s.replace('pub mod retained_clone {','pub mod retained_clone { pub use crate::OriginalConstructionAcceptStatus;')
start=s.index('mod relationship_growth {');end=s.index('#[path=POST]',start)
s=s[:start]+'#[path='+json.dumps(str(root/'relationship-growth.rs'),ensure_ascii=False)+'] mod relationship_growth;\n#[path='+json.dumps(str(root/'row-storage-growth.rs'),ensure_ascii=False)+'] mod row_storage_growth;\n#[path='+json.dumps(str(root/'relationship-insert.rs'),ensure_ascii=False)+'] mod relationship_insert;\n'+s[end:]
s+=r"""
#[path=MODIFY] mod relationship_modify;
#[path=TRACKED] mod tracked_post;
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

fn fx(work:u64)->RetainedAllocationEffect<'static>{RetainedAllocationEffect{actual:None,grant:usize::MAX,remaining:work,done:0,issuer:1,stamp:None,phantom:std::marker::PhantomData}}
fn modify_case(flags:u8,cancel:bool,accepted:bool){
 let base=OpcRelationshipOwners(vec![("sheet".into(),vec![Rel{id:"rId1".into(),rel_type:"old-type".into(),target:"old-path".into(),target_mode:OpcTargetMode::Internal}])]);
 let mut post=base.clone();let ptr=(post.0[0].1[0].id.as_ptr(),post.0[0].1[0].rel_type.as_ptr(),post.0[0].1[0].target.as_ptr());
 let edit=Owned::Modify(Modify{id:"rId1".into(),patch:Patch{rel_type:(flags&1!=0).then(||"new-type".into()),target:(flags&2!=0).then(||"new-path".into()),target_mode:(flags&4!=0).then_some(OpcTargetMode::External)}});
 let diff=OpcDiff{owner:"sheet".into(),edit};let d=RetainedCloneRef{data:&diff,id:(1,0,0,0)};let b=RetainedCloneRef{data:&base,id:(2,0,0,0)};let p=RetainedCloneRef{data:&post,id:(3,0,0,0)};
 let mut scan=OpcRelationshipPreflight::begin(d,b,&mut fx(1)).result.unwrap().unwrap();while !scan.ready(){scan.advance(d,b,16,&mut fx(17)).result.unwrap();}
 let mut verifier=None;loop{if matches!(relationship_post::OpcRelationshipPostCheck::advance(&mut verifier,&scan,d,b,p,16,&mut fx(17)).unwrap(),RetainedCloneStep::Complete(_)){break}}
 let(_,w)=relationship_authored::authored_relationship_quote::<OpcDiff>().unwrap();let(src,_)=relationship_authored::project_authored_relationship(&scan,d,b,&mut fx(w)).result.unwrap().unwrap();
 let mut draft=None;relationship_authored::OpcRelationshipRowDraft::receive(&src,&mut draft,&mut fx(1)).unwrap();while !draft.as_ref().unwrap().ready(){draft.as_mut().unwrap().advance(&src,&mut fx(1)).unwrap();}
 let mut stage=None;relationship_authored::OpcRelationshipRowDraft::take(&mut draft,&src,&mut stage,&mut fx(1)).unwrap();
 let mut denied=fx(0);assert!(relationship_modify::OpcRelationshipModify::begin(&scan,verifier.as_ref().unwrap(),d,b,&post,&src,&mut stage,&mut denied).result.unwrap().is_none());assert!(stage.is_some());
 let mut physical=relationship_modify::OpcRelationshipModify::begin(&scan,verifier.as_ref().unwrap(),d,b,&post,&src,&mut stage,&mut fx(1)).result.unwrap().unwrap();
 assert!(stage.is_none());assert!(physical.final_write());assert!(!physical.applied());let mut wrong=fx(1);wrong.issuer=2;assert!(physical.advance(&mut post,&mut wrong).result.is_err());
 if cancel{assert_eq!(post.0[0].1[0].id.as_ptr(),ptr.0);physical.close(&mut fx(1)).unwrap();return}
 let mut receipt=tracked_post::TrackedPost::default();let mut turn=fx(2);turn.stamp=Some(4);let identity=receipt.reserve(&mut turn).unwrap().unwrap();
 physical.advance(&mut post,&mut turn).result.unwrap();receipt.record(identity);assert!(physical.applied());physical.check_applied(&post,&fx(1)).unwrap();
 let row=&post.0[0].1[0];assert_eq!(row.id.as_ptr(),ptr.0);if flags&1==0{assert_eq!(row.rel_type.as_ptr(),ptr.1)}if flags&2==0{assert_eq!(row.target.as_ptr(),ptr.2)}
 assert_eq!(row.rel_type,if flags&1!=0{"new-type"}else{"old-type"});assert_eq!(row.target,if flags&2!=0{"new-path"}else{"old-path"});assert_eq!(row.target_mode,if flags&4!=0{OpcTargetMode::External}else{OpcTargetMode::Internal});
 let foreign=post.clone();assert!(physical.check_applied(&foreign,&fx(1)).is_err());
 let status=if accepted{OriginalConstructionAcceptStatus::Accepted}else{OriginalConstructionAcceptStatus::Refused};let wrong=native_decoding::OriginalConstructionPostProof(4,1,6,status,Default::default());assert!(receipt.acknowledge(&wrong,&mut fx(2),false,|e|physical.check_applied(&post,e)).is_err());let proof=native_decoding::OriginalConstructionPostProof(4,1,5,status,Default::default());receipt.acknowledge(&proof,&mut fx(2),false,|e|physical.check_applied(&post,e)).unwrap();let mut denied=fx(1);denied.grant=0;physical.close(&mut denied).unwrap();assert!(physical.close_demand().unwrap().is_some());physical.close(&mut fx(1)).unwrap();assert!(physical.close_demand().unwrap().is_none());
}
"""
for key,p in [('SOURCE',source.with_name('relationship-preflight.rs')),('POST',source.with_name('relationship-post.rs')),('MODIFY',root/'relationship-modify.rs'),('TRACKED',root/'tracked-post.rs')]:s=s.replace(key,json.dumps(str(p),ensure_ascii=False))
generated=ticket/'🗑️generated';generated.mkdir(exist_ok=True)
path=generated/'relationship-modify-law.rs';path.write_text(s);exe=generated/'relationship-modify-law'
subprocess.run(['rustc','--edition=2021','-Awarnings',str(path),'-o',str(exe)],check=True);subprocess.run([str(exe)],check=True)
print('relationship Modify real staging and physical exchange: sparse fields and cancellation passed')
