"""🧪 Exercise actual relationship growth, proof rebind and paid storage cleanup."""
from pathlib import Path
import subprocess,json
ticket=Path(__file__).parent
fixture=ticket/'audit-zip-relationship-modify.py';scope={'__file__':str(fixture)}
exec(compile(fixture.read_text().split('s+=r"""',1)[0],str(fixture),'exec'),scope)
s=scope['s'];source=scope['source'];root=source.parent
s=s.replace(' for flags in 1..8 { for accepted in [false,true] { modify_case(flags,false,accepted); } modify_case(flags,true,true); }',' for cut in 0..7 { growth_case(cut,false); } growth_case(100,true);')
s+=r"""
#[derive(Clone,Copy)] pub enum OriginalConstructionAcceptStatus { Accepted,Refused }
mod native_decoding {
 pub fn allocate_empty_vec<T>(count:usize,actual:&mut Option<usize>)->Result<Vec<T>,crate::ValueError>{
  if actual.is_some(){return Err(crate::ValueError)}let mut v=Vec::<T>::new();v.try_reserve_exact(count).map_err(|_|crate::ValueError)?;*actual=Some(v.capacity()*std::mem::size_of::<T>());Ok(v)
 }
}
fn fx(work:u64)->RetainedAllocationEffect<'static>{RetainedAllocationEffect{actual:None,grant:usize::MAX,remaining:work,done:0,issuer:1,stamp:None,phantom:std::marker::PhantomData}}
fn growth_case(cut:usize,discard:bool){
 let before=OpcRelationshipOwners(vec![("sheet".into(),(0..3).map(|i|Rel{id:format!("rId{i}"),rel_type:format!("type{i}"),target:format!("path{i}"),target_mode:OpcTargetMode::Internal}).collect())]);
 let mut post=before.clone();post.0[0].1=std::mem::take(&mut post.0[0].1).into_boxed_slice().into_vec();assert_eq!(post.0[0].1.len(),post.0[0].1.capacity());
 let oldback=post.0[0].1.as_ptr() as usize;let ownerptr=post.0[0].0.as_ptr();let oldids:Vec<_>=post.0[0].1.iter().map(|r|r.id.as_ptr()).collect();
 let diff=OpcDiff{owner:"sheet".into(),edit:Owned::Insert(Insert{index:1,row:Rel{id:"new".into(),..Default::default()}})};
 let d=RetainedCloneRef{data:&diff,id:(1,0,0,0)};let b=RetainedCloneRef{data:&before,id:(2,0,0,0)};let p=RetainedCloneRef{data:&post,id:(3,0,0,0)};
 let mut scan=OpcRelationshipPreflight::begin(d,b,&mut fx(1)).result.unwrap().unwrap();while !scan.ready(){scan.advance(d,b,16,&mut fx(17)).result.unwrap();}
 let mut proof=None;loop{if matches!(relationship_post::OpcRelationshipPostCheck::advance(&mut proof,&scan,d,b,p,16,&mut fx(17)).unwrap(),RetainedCloneStep::Complete(_)){break}}
 let mut growth=None;let mut denied=fx(0);relationship_growth::OpcRelationshipGrowth::begin(proof.as_ref().unwrap(),&scan,d,b,&post,&mut growth,&mut denied).unwrap();assert!(growth.is_none());
 relationship_growth::OpcRelationshipGrowth::begin(proof.as_ref().unwrap(),&scan,d,b,&post,&mut growth,&mut fx(1)).unwrap();let mut growth=growth.unwrap();
 assert!(proof.as_mut().unwrap().rebind_growth(&growth,&post,&mut fx(1)).is_err());
 let mut foreign=fx(1);foreign.issuer=2;assert!(growth.advance(&mut post,&mut foreign).is_err());
 let(q,_)=growth.quote().unwrap();let mut denied=fx(1);denied.grant=q.capacity_bytes.saturating_sub(1);growth.advance(&mut post,&mut denied).unwrap();assert_eq!(denied.done,0);assert_eq!(post.0[0].1.as_ptr() as usize,oldback);
 for _ in 0..cut {if growth.installed(){break}growth.advance(&mut post,&mut fx(1)).unwrap();}
 if growth.installed(){
  assert_eq!(post.0[0].0.as_ptr(),ownerptr);assert_ne!(post.0[0].1.as_ptr() as usize,oldback);assert_eq!(post.0[0].1.iter().map(|r|r.id.as_ptr()).collect::<Vec<_>>(),oldids);
  assert!(proof.as_ref().unwrap().check_candidate(&scan,d,b,&post,&fx(1)).is_err());
  let mut no=fx(0);assert!(proof.as_mut().unwrap().rebind_growth(&growth,&post,&mut no).unwrap().is_none());
  let foreign=post.clone();assert!(proof.as_mut().unwrap().rebind_growth(&growth,&foreign,&mut fx(1)).is_err());
  proof.as_mut().unwrap().rebind_growth(&growth,&post,&mut fx(1)).unwrap().unwrap();proof.as_ref().unwrap().check_candidate(&scan,d,b,&post,&fx(1)).unwrap();
 }
 if discard {while growth.discard_quote().unwrap().1!=0 {let mut no=fx(0);growth.discard(&mut no).unwrap();assert_eq!(no.done,0);growth.discard(&mut fx(1)).unwrap();}return}
 while growth.reverse_quote().unwrap().1!=0{growth.reverse(&mut post,&mut fx(1)).unwrap();}
 assert_eq!(post.0[0].1.as_ptr() as usize,oldback);assert_eq!(post.0[0].0.as_ptr(),ownerptr);assert_eq!(post.0[0].1.iter().map(|r|r.id.as_ptr()).collect::<Vec<_>>(),oldids);
}
"""
for key,p in [('SOURCE',source.with_name('relationship-preflight.rs')),('POST',source.with_name('relationship-post.rs')),('GROWTH',root/'relationship-growth.rs'),('STORAGE',root/'row-storage-growth.rs')]:s=s.replace(key,json.dumps(str(p),ensure_ascii=False))
generated=ticket/'🗑️generated';generated.mkdir(exist_ok=True)
path=generated/'relationship-growth-law.rs';path.write_text(s);exe=generated/'relationship-growth-law'
subprocess.run(['rustc','--edition=2021','-Awarnings',str(path),'-o',str(exe)],check=True);subprocess.run([str(exe)],check=True)
print('relationship growth actual-source paid rebind, reversal and source-free disposal passed')
