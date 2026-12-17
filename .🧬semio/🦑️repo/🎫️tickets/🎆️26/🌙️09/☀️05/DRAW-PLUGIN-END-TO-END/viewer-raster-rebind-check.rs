//! 🧪️ Isolated executable check of the staged URI rebind predicate and accounting.
use std::sync::Arc;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
struct Identity{instance:u32,base:u64,generation:u64,revision:u8}
struct Asset{id:String,image:Arc<[u8;4]>}
struct Uri{identity:Identity,index:usize,address:usize,bytes:Vec<u8>}
#[derive(Clone,Copy)]
struct Grant{items:usize,copy:usize,depth:usize}
#[derive(Debug,PartialEq,Eq)]
enum Outcome{Refused,Denied,Complete{items:usize,bytes:usize}}
impl Uri{
 fn rebind(&mut self,old:Identity,old_index:usize,old_asset:&Asset,next:Identity,next_index:usize,next_asset:&Asset,grant:Grant)->Outcome{
  let bytes=std::mem::size_of::<Identity>()+std::mem::size_of::<usize>();
  if self.identity!=old||self.index!=old_index||old.instance!=next.instance||old.base!=next.base||old_asset.id!=next_asset.id||!Arc::ptr_eq(&old_asset.image,&next_asset.image)||std::ptr::from_ref(old_asset.image.as_ref()) as usize!=self.address{return Outcome::Refused}
  if grant.items==0||grant.copy<bytes||grant.depth==0{return Outcome::Denied}
  self.identity=next;self.index=next_index;Outcome::Complete{items:1,bytes}
 }
}
#[test]
fn denial_and_same_id_replacement_preserve_the_old_owner(){
 let image=Arc::new([255,0,0,255]);let asset=Asset{id:"same-image".into(),image};let shared=Asset{id:asset.id.clone(),image:asset.image.clone()};let replacement=Asset{id:asset.id.clone(),image:Arc::new([0,0,255,255])};
 let old=Identity{instance:7,base:11,generation:2,revision:17};let next=Identity{generation:3,revision:18,..old};let mut uri=Uri{identity:old,index:0,address:std::ptr::from_ref(asset.image.as_ref()) as usize,bytes:vec![1,2,3]};
 let full=Grant{items:1,copy:std::mem::size_of::<Identity>()+std::mem::size_of::<usize>(),depth:1};
 assert_eq!(uri.rebind(old,0,&asset,next,0,&shared,Grant{items:0,..full}),Outcome::Denied);
 assert_eq!(uri.rebind(old,0,&asset,next,0,&shared,Grant{copy:full.copy-1,..full}),Outcome::Denied);
 assert_eq!(uri.rebind(old,0,&asset,next,0,&replacement,full),Outcome::Refused);
 assert_eq!(uri.rebind(old,0,&asset,Identity{instance:8,..next},0,&shared,full),Outcome::Refused);
 assert_eq!(uri.identity,old);assert_eq!(uri.index,0);assert_eq!(uri.bytes,vec![1,2,3]);
 assert_eq!(uri.rebind(old,0,&asset,next,0,&shared,full),Outcome::Complete{items:1,bytes:full.copy});
 assert_eq!(uri.identity,next);assert_eq!(uri.bytes,vec![1,2,3]);
}
