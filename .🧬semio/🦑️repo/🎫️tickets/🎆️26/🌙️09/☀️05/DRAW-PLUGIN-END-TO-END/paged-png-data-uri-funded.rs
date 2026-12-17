//! 🎟️ One original-source effect advances one paged PNG data URI operation.
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneProgress,RetainedWorkOutcome,RetirementDemand,ValueError,ValueRefusalKind,paged::PagedBytes,retained_clone::retained_clone_grant_admits};
use super::reader::{Demand,PagedPngDataUriReader};
pub struct FundedPngUri<'a,const INPUT:usize,const OUTPUT:usize>{source:&'a PagedBytes<INPUT>,start:usize,reader:PagedPngDataUriReader,output:&'a mut PagedBytes<OUTPUT>}
fn invalid(message:&'static str)->ValueError{ValueError::literal(ValueRefusalKind::InvalidValue,message)}
impl<'a,const INPUT:usize,const OUTPUT:usize> FundedPngUri<'a,INPUT,OUTPUT>{
 pub fn new(source:&'a PagedBytes<INPUT>,start:usize,length:usize,limit:usize,output:&'a mut PagedBytes<OUTPUT>)->Result<Self,ValueError>{
  if start.checked_add(length).is_none_or(|end|end>source.len()){return Err(invalid("PNG URI source range refused"))}
  if !output.is_empty(){return Err(invalid("PNG URI output is not empty"))}
  let reader=PagedPngDataUriReader::new(length,limit).map_err(|_|invalid("PNG URI length refused"))?;
  Ok(Self{source,start,reader,output})
 }
 pub fn step(&mut self,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<(bool,RetainedCloneProgress),ValueError>{
  let before=effect.performed_work();
  let result=(||{
   if effect.work_source_turn().is_none(){return Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner,"PNG URI requires its original source turn"))}
   let grant=effect.grant();let demand=self.reader.demand().map_err(|_|invalid("PNG URI refused"))?;
   if demand==Demand::Complete{return Ok((true,RetainedCloneProgress::default()))}
   let mut quote=RetirementDemand{copy_bytes:1,depth:1,..Default::default()};
   let backing=matches!(demand,Demand::Write(_))&&self.output.cold_free_slots()==0;
   if backing{quote=self.output.byte_backing_demand()?;}
   if !retained_clone_grant_admits(grant,quote){return Ok((false,RetainedCloneProgress::default()))}
   let work=if let Demand::Read(index)=demand{self.source.retained_bytes().get_source_work_demand(self.start+index).map_err(|_|invalid("PNG URI source lookup refused"))?}else{1};
   if effect.remaining_work_units()?<work{return Ok((false,RetainedCloneProgress::default()))}
   if !effect.performed(work)?{return Err(invalid("PNG URI work refused"))}
   if backing{return Ok((false,self.output.reserve_byte_backing(grant)?))}
   match demand{
    Demand::Read(index)=>{let item=self.source.retained_bytes().get_source_step(self.start+index,work);if item.work!=u128::from(work){return Err(invalid("PNG URI source quote changed"))}let byte=*item.result.map_err(|_|invalid("PNG URI source lookup failed"))?.ok_or_else(||invalid("PNG URI source disappeared"))?;self.reader.accept_byte(byte).map_err(|_|invalid("PNG URI content refused"))?;},
    Demand::Write(byte)=>{self.output.push_reserved_byte(byte)?;self.reader.accept_write().map_err(|_|invalid("PNG URI output state changed"))?;},
    Demand::Complete=>unreachable!(),
   }
   Ok((false,RetainedCloneProgress{copied_items:1,copied_bytes:1,..Default::default()}))
  })();RetainedWorkOutcome{result,work:effect.performed_work()-before}
 }
 pub fn output(&self)->&PagedBytes<OUTPUT>{&self.output}
}
