use std::num::NonZeroU32;
#[path="__CANDIDATE__"] mod transaction;
use transaction::{Paid,PaidArena,InsertChild,InsertStep};
#[derive(Default)] struct Mock{nodes:Vec<[Option<NonZeroU32>;16]>,allowed:bool,reserved:bool}
impl PaidArena for Mock {
 type Error=&'static str;
 fn child(&mut self,p:u32,e:usize)->Result<Paid<Option<NonZeroU32>>,Self::Error>{if !self.allowed{return Ok(Paid::Pending)}Ok(Paid::Ready(self.nodes.get(p as usize).ok_or("parent")?[e]))}
 fn reserve(&mut self)->Result<Paid<()>,Self::Error>{if !self.allowed{return Ok(Paid::Pending)}self.reserved=true;Ok(Paid::Ready(()))}
 fn append_empty(&mut self)->Result<Paid<NonZeroU32>,Self::Error>{if !self.allowed{return Ok(Paid::Pending)}if !self.reserved{return Err("unreserved")}let n=u32::try_from(self.nodes.len()).map_err(|_|"overflow")?;let id=NonZeroU32::new(n).ok_or("zero")?;self.nodes.push([None;16]);self.reserved=false;Ok(Paid::Ready(id))}
 fn link_if_empty(&mut self,p:u32,e:usize,c:NonZeroU32)->Result<Paid<bool>,Self::Error>{if !self.allowed{return Ok(Paid::Pending)}let slot=&mut self.nodes.get_mut(p as usize).ok_or("parent")?[e];if slot.is_some(){return Ok(Paid::Ready(false))}*slot=Some(c);Ok(Paid::Ready(true))}
 fn rollback_tail(&mut self,c:NonZeroU32)->Result<Paid<()>,Self::Error>{if !self.allowed{return Ok(Paid::Pending)}if c.get() as usize+1!=self.nodes.len(){return Err("not tail")}self.nodes.pop();Ok(Paid::Ready(()))}
}
fn main(){
 let mut a=Mock{nodes:vec![[None;16]],..Default::default()};let mut t=InsertChild::new(0,3).unwrap();
 assert_eq!(t.advance(&mut a).unwrap(),InsertStep::Pending);assert_eq!(a.nodes.len(),1);
 a.allowed=true;for _ in 0..3{assert_eq!(t.advance(&mut a).unwrap(),InsertStep::Pending)}
 assert_eq!(a.nodes.len(),2);assert!(a.nodes[0][3].is_none());
 a.allowed=false;assert_eq!(t.advance(&mut a).unwrap(),InsertStep::Pending);assert!(a.nodes[0][3].is_none());
 a.allowed=true;assert_eq!(t.advance(&mut a).unwrap(),InsertStep::Complete(NonZeroU32::new(1).unwrap()));
 let mut again=InsertChild::new(0,3).unwrap();assert_eq!(again.advance(&mut a).unwrap(),InsertStep::Complete(NonZeroU32::new(1).unwrap()));assert_eq!(a.nodes.len(),2);
 let mut c=InsertChild::new(0,4).unwrap();for _ in 0..3{assert_eq!(c.advance(&mut a).unwrap(),InsertStep::Pending)}
 a.allowed=false;assert_eq!(c.abort(&mut a).unwrap(),Paid::Pending);assert_eq!(a.nodes.len(),3);
 a.allowed=true;assert_eq!(c.abort(&mut a).unwrap(),Paid::Ready(()));assert_eq!(a.nodes.len(),2);assert!(a.nodes[0][4].is_none());
 assert!(InsertChild::new(0,16).is_none());
 println!("modeled paid arena: denied stages, link commit, idempotent existing edge and tail rollback passed");
}
