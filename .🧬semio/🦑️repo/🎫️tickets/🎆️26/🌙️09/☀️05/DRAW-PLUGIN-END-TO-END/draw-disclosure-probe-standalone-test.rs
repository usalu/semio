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
#[path="draw-disclosure-probe.DRAFT.rs"]mod disclosure;
#[cfg(test)]mod tests{
 use super::*;use disclosure::{DisclosureProbe,DisclosureStep};
 fn effect(work:u64)->RetainedAllocationEffect<'static>{RetainedAllocationEffect{g:Grant{maximum_items:1,maximum_copy_bytes:100,maximum_depth:1},remaining:work,work:0,p:std::marker::PhantomData}}
 #[test]fn exact_match_and_missing_default(){let entries=[("root␟g",false),("root␟z",true)];let rows=command::ExpansionRows{entries:&entries};let mut p=DisclosureProbe::default();let mut e=effect(1000);for _ in 0..2{assert_eq!(p.advance(&rows,&mut e,|key,_|Ok(Some(key=="root␟g"))).unwrap().step,DisclosureStep::Progress)}assert_eq!(p.advance(&rows,&mut e,|_,_|panic!()).unwrap().step,DisclosureStep::Complete(false));let mut p=DisclosureProbe::default();for _ in 0..2{p.advance(&rows,&mut e,|_,_|Ok(Some(false))).unwrap();}assert_eq!(p.advance(&rows,&mut e,|_,_|panic!()).unwrap().step,DisclosureStep::Complete(true));}
 #[test]fn late_invalid_after_match_never_completes(){let entries=[("z",false),("a",true)];let rows=command::ExpansionRows{entries:&entries};let mut p=DisclosureProbe::default();let mut e=effect(1000);assert_eq!(p.advance(&rows,&mut e,|_,_|Ok(Some(true))).unwrap().step,DisclosureStep::Progress);assert_eq!(p.advance(&rows,&mut e,|_,_|panic!()).unwrap().step,DisclosureStep::Invalid(command::DrawRangeCommandError::Record));}
 #[test]fn budget_and_comparator_retry_do_not_skip_entry(){let entries=[("a",false)];let rows=command::ExpansionRows{entries:&entries};let mut p=DisclosureProbe::default();let mut e=effect(0);assert_eq!(p.advance(&rows,&mut e,|_,_|panic!()).unwrap().step,DisclosureStep::Pending);assert_eq!(e.work,0);let mut e=effect(100);assert_eq!(p.advance(&rows,&mut e,|_,_|Ok(None)).unwrap().step,DisclosureStep::Pending);assert_eq!(p.advance(&rows,&mut e,|key,_|{assert_eq!(key,"a");Ok(Some(true))}).unwrap().step,DisclosureStep::Progress);assert_eq!(p.advance(&rows,&mut e,|_,_|panic!()).unwrap().step,DisclosureStep::Complete(false));}
}
