"""🧪 Exercise actual whole-owner removal, reversal and paid nested disposal."""
from pathlib import Path
import subprocess,json
ticket=Path(__file__).parent
fixture=ticket/'audit-zip-relationship-owner-preflight.py';scope={'__file__':str(fixture)}
exec(compile(fixture.read_text().split('s+=r"""',1)[0],str(fixture),'exec'),scope)
s=scope['s'];s=s.replace('extern crate self as semio_framework_value;', 'extern crate self as semio_framework_value; extern crate self as semio_os_kernel;')
s=s.replace('pub enum RetainedCloneStep', '#[derive(Clone,Copy)] pub struct ApplyCapability;\npub enum RetainedCloneStep')
s=s.replace('copy_bytes:usize, depth:usize }','copy_bytes:usize, depth:usize, release_bytes:usize }').replace('copied_items:usize, copied_bytes:usize }','copied_items:usize, copied_bytes:usize, released_bytes:usize }').replace('g>=d.copy_bytes','g>=d.copy_bytes && g>=d.release_bytes')
s=s.replace('impl OpcRelationshipOwners {pub fn owner_count', '''impl OpcRelationshipOwners {
 pub fn owner_capacity(&self)->usize{self.0.capacity()}
 pub fn as_rows(&self)->&[(String,Vec<Rel>)]{&self.0}
 pub fn swap_adjacent_for_apply(&mut self,lower:usize,_:crate::ApplyCapability)->bool{if lower+1>=self.0.len(){return false}self.0.swap(lower,lower+1);true}
 pub fn pop_owner_for_apply(&mut self,_:crate::ApplyCapability)->Option<(String,Vec<Rel>)>{self.0.pop()}
 pub fn push_owner_for_apply(&mut self,row:(String,Vec<Rel>),_:crate::ApplyCapability)->Result<(),(String,Vec<Rel>)>{if self.0.len()==self.0.capacity(){return Err(row)}self.0.push(row);Ok(())}
 pub fn owner_count''')
s=s.replace(' OWNER_CASES',' for cut in 0..5 { remove_case(cut,false); } remove_case(100,true);')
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
fn fx(work:u64)->RetainedAllocationEffect<'static>{RetainedAllocationEffect{grant:usize::MAX,remaining:work,done:0,issuer:1,phantom:std::marker::PhantomData}}
fn owner_ids(o:&OpcRelationshipOwners)->Vec<(usize,usize,Vec<usize>)>{o.0.iter().map(|(k,r)|(k.as_ptr() as usize,r.as_ptr() as usize,r.iter().map(|x|x.id.as_ptr() as usize).collect())).collect()}
fn remove_case(cut:usize,dispose:bool){
 let base=OpcRelationshipOwners((0..4).map(|i|(format!("owner{i}"),(0..2).map(|j|Rel{id:format!("r{i}{j}"),rel_type:"type".into(),target:"path".into(),target_mode:0}).collect())).collect());let mut post=base.clone();
 let original=owner_ids(&post);let backing=post.as_rows().as_ptr() as usize;
 let diff=OpcDiff{owner:String::new(),edit:Owned::Modify(Modify{id:String::new()}),structural:Some(OwnerOwned::Remove(OwnerRemove{id:"owner0".into(),index:0}))};
 let d=RetainedCloneRef{data:&diff,id:(1,0,0,0)};let b=RetainedCloneRef{data:&base,id:(2,0,0,0)};let p=RetainedCloneRef{data:&post,id:(3,0,0,0)};
 let mut scan=relationship_owner_preflight::OpcRelationshipOwnerPreflight::begin(d,b,&mut fx(1)).result.unwrap().unwrap();while !scan.ready(){scan.advance(d,b,4,&mut fx(5)).result.unwrap();}
 let mut proof=None;loop{if matches!(relationship_owner_post::OpcRelationshipOwnerPostCheck::advance(&mut proof,&scan,d,b,p,4,&mut fx(5)).unwrap(),RetainedCloneStep::Complete(_)){break}}
 let mut edit=relationship_owner_remove::OpcRelationshipOwnerRemove::begin(&scan,proof.as_ref().unwrap(),d,b,&post,&mut fx(1)).result.unwrap().unwrap();
 let mut foreign=fx(2);foreign.issuer=2;assert!(edit.advance(&mut post,false,ApplyCapability,&mut foreign).result.is_err());
 let mut denied=fx(0);edit.advance(&mut post,false,ApplyCapability,&mut denied).result.unwrap();assert_eq!(denied.done,0);assert_eq!(owner_ids(&post),original);
 let mut final_count=0;for _ in 0..cut{if edit.applied(){break}if edit.final_write(){final_count+=1}edit.advance(&mut post,false,ApplyCapability,&mut fx(2)).result.unwrap();}
 if dispose{assert!(edit.applied());assert_eq!(final_count,1);edit.check_applied(&post,&fx(1)).unwrap();assert_eq!(post.as_rows().as_ptr() as usize,backing);assert_eq!(owner_ids(&post),original[1..]);
  let mut wrong=fx(1);wrong.issuer=2;assert!(edit.release(&mut wrong).is_err());let mut steps=0;while edit.release_demand().unwrap().is_some(){let mut no=fx(1);no.grant=0;edit.release(&mut no).unwrap();assert_eq!(no.done,0);edit.release(&mut fx(1)).unwrap();steps+=1}assert_eq!(steps,3);return}
 loop{if matches!(edit.advance(&mut post,true,ApplyCapability,&mut fx(2)).result.unwrap(),RetainedCloneStep::Complete(_)){break}}
 assert_eq!(owner_ids(&post),original);assert_eq!(post.as_rows().as_ptr() as usize,backing);
}
"""
root=Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎒️zip/📦️opc/🔺️diff/🧳️retained').resolve()
for k,p in [('OWNERPOST',root.parent/'🧳️owner-retained'/'relationship-owner-post.rs'),('OWNER',root.parent/'🧳️owner-retained'/'relationship-owner-preflight.rs'),('REMOVE',root.parent/'🧳️owner-retained'/'relationship-owner-remove.rs'),('SOURCE',root/'relationship-preflight.rs'),('POST',root/'relationship-post.rs')]:s=s.replace(k,json.dumps(str(p),ensure_ascii=False))
generated=ticket/'🗑️generated';generated.mkdir(exist_ok=True);path=generated/'relationship-owner-remove-law.rs';path.write_text(s);exe=generated/'relationship-owner-remove-law'
subprocess.run(['rustc','--edition=2021','-Awarnings',str(path),'-o',str(exe)],check=True);subprocess.run([str(exe)],check=True)
print('whole relationship owner removal: reversal, tracked final selector and paid nested disposal passed')
