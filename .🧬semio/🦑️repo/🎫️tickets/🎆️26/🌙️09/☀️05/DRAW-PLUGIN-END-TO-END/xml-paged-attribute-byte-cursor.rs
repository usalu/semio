//! 🏷️ Paid literal-URI byte reads over the original UTF-8-aligned XML page owner.
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneProgress,RetainedWorkOutcome,RetirementDemand,ValueError,ValueRefusalKind,retained_clone::retained_clone_grant_admits};
use semio_framework_value::PagedList;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum AttributeTurn{Advanced,Byte(u8),Complete}
pub struct LiteralAttributeCursor<'a,const N:usize>{pages:&'a PagedList<String,N>,source_len:usize,start:usize,end:usize,page:usize,page_start:usize,position:usize}
fn invalid(reason:&'static str)->ValueError{ValueError::literal(ValueRefusalKind::InvalidValue,reason)}
impl<'a,const N:usize> LiteralAttributeCursor<'a,N>{
 pub fn new(pages:&'a PagedList<String,N>,source_len:usize,start:usize,end:usize)->Result<Self,ValueError>{
  if start>end||end>source_len{return Err(invalid("XML attribute range is outside its original source"))}
  Ok(Self{pages,source_len,start,end,page:0,page_start:0,position:0})
 }
 pub fn step(&mut self,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<(AttributeTurn,RetainedCloneProgress),ValueError>{
  let before=effect.performed_work();let result=(||{
   if effect.work_source_turn().is_none(){return Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner,"XML attribute cursor requires its original source turn"))}
   if self.position>=self.end{return Ok((AttributeTurn::Complete,Default::default()))}
   let grant=effect.grant();let quote=RetirementDemand{copy_bytes:3*std::mem::size_of::<usize>()+1,depth:1,..Default::default()};
   if !retained_clone_grant_admits(grant,quote){return Ok((AttributeTurn::Advanced,Default::default()))}
   if self.page>=self.pages.len(){return Err(invalid("XML source pages end before the attribute"))}
   let work=self.pages.get_source_work_demand(self.page).map_err(|_|invalid("XML page lookup refused"))?;
   if effect.remaining_work_units()?<work{return Ok((AttributeTurn::Advanced,Default::default()))}
   if !effect.performed(work)?{return Err(invalid("XML page lookup work refused"))}
   let lookup=self.pages.get_source_step(self.page,work);if lookup.work!=u128::from(work){return Err(invalid("XML page lookup quote changed"))}
   let page=lookup.result.map_err(|_|invalid("XML page lookup failed"))?.ok_or_else(||invalid("XML source page disappeared"))?;
   let page_end=self.page_start.checked_add(page.len()).filter(|end|*end<=self.source_len).ok_or_else(||invalid("XML source page exceeds its original length"))?;
   let turn=if page_end<=self.start||self.position>=page_end{self.page+=1;self.page_start=page_end;self.position=page_end;AttributeTurn::Advanced}else{
    let at=self.position.max(self.start);if !page.is_char_boundary(at-self.page_start){return Err(invalid("XML attribute starts within a UTF-8 scalar"))}
    let byte=page.as_bytes()[at-self.page_start];if byte==b'&'{return Err(invalid("XML entities are not admitted in literal PNG data URIs"))}if !byte.is_ascii()||byte==b'<'{return Err(invalid("XML PNG URI requires literal ASCII"))}
    self.position=at+1;AttributeTurn::Byte(byte)
   };
   Ok((turn,RetainedCloneProgress{copied_items:1,copied_bytes:quote.copy_bytes,..Default::default()}))
  })();RetainedWorkOutcome{result,work:effect.performed_work()-before}
 }
}
