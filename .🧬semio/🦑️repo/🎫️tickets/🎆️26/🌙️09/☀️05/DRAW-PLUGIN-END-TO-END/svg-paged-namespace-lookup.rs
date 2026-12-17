//! 🌐️ Pays one namespace lookup over caller-owned scoped declarations.
use semio_framework_value::{PagedList,RetainedAllocationEffect,RetainedCloneProgress,RetainedWorkOutcome,RetirementDemand,ValueError,ValueRefusalKind,retained_clone::retained_clone_grant_admits};
use semio_framework_value_control_contract::OriginalSourceTurnIdentity;
#[derive(Debug,semio_framework_value::RetireOwned)]
pub struct NamespaceDecl{pub prefix:String,pub uri:String}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum NamespaceTarget{Svg,Xlink}
impl NamespaceTarget{fn uri(self)->&'static [u8]{match self{Self::Svg=>b"http://www.w3.org/2000/svg",Self::Xlink=>b"http://www.w3.org/1999/xlink"}}}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum NamespaceTurn{Pending,Resolved(bool)}
pub struct NamespaceLookup<'a,const N:usize>{bindings:&'a PagedList<NamespaceDecl,N>,prefix:&'a str,target:NamespaceTarget,index:usize,offset:usize,uri:bool,done:Option<bool>,source:Option<OriginalSourceTurnIdentity>}
fn invalid()->ValueError{ValueError::literal(ValueRefusalKind::UnsupportedOwner,"namespace lookup requires its same original source")}
impl<'a,const N:usize> NamespaceLookup<'a,N>{
 pub fn new(bindings:&'a PagedList<NamespaceDecl,N>,prefix:&'a str,target:NamespaceTarget)->Self{Self{bindings,prefix,target,index:bindings.len(),offset:0,uri:false,done:None,source:None}}
 pub fn matches_source(&self,effect:&RetainedAllocationEffect<'_>)->bool{self.source.is_some_and(|source|effect.work_source_turn()==Some(source))}
 pub fn witness(&self)->(&str,NamespaceTarget,Option<bool>){(self.prefix,self.target,self.done)}
 pub fn step(&mut self,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<(NamespaceTurn,RetainedCloneProgress),ValueError>{
  let before=effect.performed_work();let result=(||{
   let source=effect.work_source_turn().ok_or_else(invalid)?;if self.source.is_some_and(|s|s!=source){return Err(invalid())}
   if let Some(done)=self.done{return Ok((NamespaceTurn::Resolved(done),Default::default()))}
   let quote=RetirementDemand{copy_bytes:std::mem::size_of::<Self>(),depth:1,..Default::default()};if !retained_clone_grant_admits(effect.grant(),quote){return Ok((NamespaceTurn::Pending,Default::default()))}
   let work=if self.index==0{1}else{self.bindings.get_source_work_demand(self.index-1).map_err(|_|invalid())?.checked_add(1).ok_or_else(invalid)?};if effect.remaining_work_units()?<work{return Ok((NamespaceTurn::Pending,Default::default()))}
   if !effect.performed(work)?{return Err(invalid())}self.source=Some(source);
   let turn=if self.index==0{self.done=Some(false);NamespaceTurn::Resolved(false)}else{
    let item=self.bindings.get_source_step(self.index-1,work-1);if item.work!=u128::from(work-1){return Err(invalid())}let entry=item.result.map_err(|_|invalid())?.ok_or_else(invalid)?;
    let (a,b)=if self.uri{(entry.uri.as_bytes(),self.target.uri())}else{(entry.prefix.as_bytes(),self.prefix.as_bytes())};
    if a.len()!=b.len()||self.offset<a.len()&&a[self.offset]!=b[self.offset]{
     if self.uri{self.done=Some(false);NamespaceTurn::Resolved(false)}else{self.index-=1;self.offset=0;NamespaceTurn::Pending}
    }else if self.offset<a.len(){self.offset+=1;NamespaceTurn::Pending}
    else if self.uri{self.done=Some(true);NamespaceTurn::Resolved(true)}else{self.uri=true;self.offset=0;NamespaceTurn::Pending}
   };Ok((turn,RetainedCloneProgress{copied_items:1,copied_bytes:quote.copy_bytes,..Default::default()}))
  })();RetainedWorkOutcome{result,work:effect.performed_work()-before}
 }
}
