//! 🖼️ Couples the literal XML attribute cursor to a paid paged PNG byte sink.
use semio_framework_value::{PagedList,RetainedAllocationEffect,RetainedCloneProgress,RetainedWorkOutcome,RetirementDemand,ValueError,ValueRefusalKind,paged::PagedBytes,retained_clone::retained_clone_grant_admits};
use super::cursor::{AttributeTurn,LiteralAttributeCursor};
use super::reader::{Demand,PagedPngDataUriReader};
pub struct XmlPagedPngConsumer<'a,const INPUT:usize,const OUTPUT:usize>{cursor:LiteralAttributeCursor<'a,INPUT>,reader:PagedPngDataUriReader,output:&'a mut PagedBytes<OUTPUT>,read:usize,start:usize,end:usize,transferred:bool}
fn invalid(reason:&'static str)->ValueError{ValueError::literal(ValueRefusalKind::InvalidValue,reason)}
impl<'a,const INPUT:usize,const OUTPUT:usize> XmlPagedPngConsumer<'a,INPUT,OUTPUT>{
 pub fn new(source:&'a PagedList<String,INPUT>,source_len:usize,start:usize,end:usize,limit:usize,output:&'a mut PagedBytes<OUTPUT>)->Result<Self,ValueError>{
  if !output.is_empty(){return Err(invalid("PNG URI output is not empty"))}let length=end.checked_sub(start).ok_or_else(||invalid("XML attribute range reversed"))?;Ok(Self{cursor:LiteralAttributeCursor::new(source,source_len,start,end)?,reader:PagedPngDataUriReader::new(length,limit).map_err(|_|invalid("PNG URI length refused"))?,output,read:0,start,end,transferred:false})
 }
 pub(crate) fn take_completed(&mut self)->Option<PagedBytes<OUTPUT>>{if self.transferred||!self.is_complete(){return None}self.transferred=true;Some(std::mem::take(self.output))}
 pub fn range(&self)->(usize,usize){(self.start,self.end)}
 pub fn progress(&self)->(usize,usize){(self.read,self.output.len())}
 pub fn is_complete(&self)->bool{matches!(self.reader.demand(),Ok(Demand::Complete))}
 pub fn step(&mut self,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<(bool,RetainedCloneProgress),ValueError>{
  let before=effect.performed_work();let result=(||match self.reader.demand().map_err(|_|invalid("PNG URI refused"))?{
   Demand::Complete=>Ok((true,Default::default())),
   Demand::Read(index)=>{
    if index!=self.read{return Err(invalid("PNG URI reader changed its original position"))}
    let turn=self.cursor.step(effect);let (value,receipt)=turn.result?;
    match value{AttributeTurn::Advanced=>{},AttributeTurn::Complete=>return Err(invalid("XML attribute ended before PNG URI")),AttributeTurn::Byte(byte)=>{self.reader.accept_byte(byte).map_err(|_|invalid("PNG URI content refused").with_retained_progress(receipt))?;self.read+=1;}}
    Ok((false,receipt))
   },
   Demand::Write(byte)=>{
    if effect.work_source_turn().is_none(){return Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner,"PNG URI output requires its original source turn"))}
    let grant=effect.grant();let backing=self.output.cold_free_slots()==0;let quote=if backing{self.output.byte_backing_demand()?}else{RetirementDemand{copy_bytes:1,depth:1,..Default::default()}};
    if !retained_clone_grant_admits(grant,quote)||effect.remaining_work_units()?<1{return Ok((false,Default::default()))}
    if !effect.performed(1)?{return Err(invalid("PNG URI output work refused"))}
    if backing{return Ok((false,self.output.reserve_byte_backing(grant)?))}
    self.output.push_reserved_byte(byte)?;self.reader.accept_write().map_err(|_|invalid("PNG URI output state changed"))?;Ok((false,RetainedCloneProgress{copied_items:1,copied_bytes:1,..Default::default()}))
   }
  })();RetainedWorkOutcome{result,work:effect.performed_work()-before}
 }
}
