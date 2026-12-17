//! 🧪️ Stand-in expansion and work authority for disclosure scan.
extern crate self as semio_framework_value;
#[derive(Clone,Copy,Default)]pub struct RetirementDemand{pub copy_bytes:usize,pub depth:usize}
#[derive(Clone,Copy,Default)]pub struct RetainedCloneProgress{pub copied_items:usize,pub copied_bytes:usize}
#[derive(Clone,Copy)]pub struct Grant{pub maximum_items:usize,pub maximum_copy_bytes:usize,pub maximum_depth:usize}
pub mod retained_clone{use super::*;pub fn retained_clone_grant_admits(g:Grant,d:RetirementDemand)->bool{g.maximum_items>0&&g.maximum_copy_bytes>=d.copy_bytes&&g.maximum_depth>=d.depth}}
#[derive(Debug)]pub struct ValueError;impl ValueError{pub fn invariant(_: &str)->Self{Self}}
pub struct RetainedAllocationEffect<'a>{g:Grant,remaining:u64,work:u64,p:std::marker::PhantomData<&'a ()>}
impl RetainedAllocationEffect<'_>{pub fn grant(&self)->Grant{self.g}pub fn remaining_work_units(&self)->Result<u64,ValueError>{Ok(self.remaining)}pub fn performed(&mut self,n:u64)->Result<bool,ValueError>{if n>self.remaining{return Ok(false)}self.remaining-=n;self.work+=n;Ok(true)}}
pub mod command{
 #[derive(Debug,PartialEq,Eq)]pub enum DrawRangeCommandError{Record}
 pub struct ExpansionRows<'a>{pub entries:&'a [(&'a str,bool)]}
 impl<'a> ExpansionRows<'a>{pub fn len(&self)->usize{self.entries.len()}pub fn row_work(&self,index:usize)->Option<usize>{self.entries.get(index).map(|(key,_)|1+3*key.len()+index.checked_sub(1).map_or(0,|i|self.entries[i].0.len()))}pub fn row(&self,i:usize)->Result<Option<(&'a str,bool)>,DrawRangeCommandError>{if i>=self.len(){return Ok(None)}if i>0&&self.entries[i-1].0>=self.entries[i].0{return Err(DrawRangeCommandError::Record)}Ok(Some(self.entries[i]))}}
}
#[path="draw-disclosure-index.DRAFT.rs"]mod index;
#[cfg(test)]mod tests{
 use super::*;use index::{ValidatedExpansion,Step};
 fn effect(work:u64)->RetainedAllocationEffect<'static>{RetainedAllocationEffect{g:Grant{maximum_items:1,maximum_copy_bytes:100,maximum_depth:1},remaining:work,work:0,p:std::marker::PhantomData}}
 #[test]fn validates_then_searches_logarithmically_and_default_open(){let data:Vec<_>=(0..128).map(|i|(format!("root␟{i:03}"),i%2==0)).collect();let entries:Vec<_>=data.iter().map(|(k,v)|(k.as_str(),*v)).collect();let rows=command::ExpansionRows{entries:&entries};let mut e=effect(100000);let mut index=ValidatedExpansion::default();assert!(index.search(&rows).is_none());for _ in 0..128{assert_eq!(index.advance(&rows,&mut e).unwrap().step,Step::Progress)}assert_eq!(index.advance(&rows,&mut e).unwrap().step,Step::Valid);for (target,expected) in [("root␟071",false),("root␟zz",true),("root␟000",true)]{let mut search=index.search(&rows).unwrap();let mut compares=0;loop{let r=search.advance(&rows,&mut e,|key,_|{compares+=1;Ok(Some(key.as_bytes().cmp(target.as_bytes())))}).unwrap();if let Step::Complete(open)=r.step{assert_eq!(open,expected);break}assert_eq!(r.step,Step::Progress)}assert!(compares<=8);}}
 #[test]fn refuses_unsorted_and_retries_same_midpoint(){let invalid=[("z",false),("a",true)];let rows=command::ExpansionRows{entries:&invalid};let mut e=effect(1000);let mut index=ValidatedExpansion::default();assert_eq!(index.advance(&rows,&mut e).unwrap().step,Step::Progress);assert_eq!(index.advance(&rows,&mut e).unwrap().step,Step::Invalid(command::DrawRangeCommandError::Record));assert!(index.search(&rows).is_none());let valid=[("a",false),("b",true)];let rows=command::ExpansionRows{entries:&valid};let mut index=ValidatedExpansion::default();for _ in 0..3{index.advance(&rows,&mut e).unwrap();}let mut s=index.search(&rows).unwrap();let mut zero=effect(0);assert_eq!(s.advance(&rows,&mut zero,|_,_|panic!()).unwrap().step,Step::Pending);let mut seen=Vec::new();assert_eq!(s.advance(&rows,&mut e,|k,_|{seen.push(k.to_owned());Ok(None)}).unwrap().step,Step::Pending);assert_eq!(s.advance(&rows,&mut e,|k,_|{seen.push(k.to_owned());Ok(Some(std::cmp::Ordering::Equal))}).unwrap().step,Step::Complete(true));assert_eq!(seen,vec!["b","b"]);}
}
