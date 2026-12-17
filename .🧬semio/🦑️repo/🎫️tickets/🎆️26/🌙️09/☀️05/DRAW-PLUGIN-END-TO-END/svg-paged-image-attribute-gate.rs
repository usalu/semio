//! 🎟️ Retains a resolved image href range until its paged consumer settles.
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneProgress,RetainedWorkOutcome,RetirementDemand,ValueError,ValueRefusalKind,retained_clone::retained_clone_grant_admits};
use super::XmlTagItem;
use semio_framework_value_control_contract::OriginalSourceTurnIdentity;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ResolvedAttribute{UnqualifiedHref,XlinkHref,Other}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct ImageHrefRange{pub start:usize,pub end:usize}
#[derive(Default)]
pub struct ImageHrefGate{range:Option<ImageHrefRange>,consumed:bool,source:Option<OriginalSourceTurnIdentity>}
fn invalid(reason:&'static str)->ValueError{ValueError::literal(ValueRefusalKind::InvalidValue,reason)}
impl ImageHrefGate{
 pub fn offer(&mut self,item:XmlTagItem,resolved:ResolvedAttribute,source_len:usize,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<(bool,RetainedCloneProgress),ValueError>{
  let before=effect.performed_work();let result=(||{
   if resolved==ResolvedAttribute::Other{return Ok((false,Default::default()))}
   let XmlTagItem::Attribute{value_start,value_end,..}=item else{return Err(invalid("image href must be an XML attribute"))};
   if self.range.is_some()||self.consumed{return Err(invalid("image href is repeated or already consumed"))}
   if value_start>value_end||value_end>source_len{return Err(invalid("image href range exceeds XML source"))}
   let quote=RetirementDemand{copy_bytes:std::mem::size_of::<Option<ImageHrefRange>>()+std::mem::size_of::<Option<OriginalSourceTurnIdentity>>(),depth:1,..Default::default()};
   let source=effect.work_source_turn().ok_or_else(||ValueError::literal(ValueRefusalKind::UnsupportedOwner,"image href requires its original source turn"))?;if self.source.is_some_and(|expected|expected!=source){return Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner,"image href changed its original source turn"))}
   if !retained_clone_grant_admits(effect.grant(),quote)||effect.remaining_work_units()?<1{return Ok((false,Default::default()))}
   if !effect.performed(1)?{return Err(invalid("image href offer work refused"))}
   self.source=Some(source);self.range=Some(ImageHrefRange{start:value_start,end:value_end});Ok((true,RetainedCloneProgress{copied_items:1,copied_bytes:quote.copy_bytes,..Default::default()}))
  })();RetainedWorkOutcome{result,work:effect.performed_work()-before}
 }
 pub fn range(&self)->Option<ImageHrefRange>{self.range}
 pub fn finish<const I:usize,const O:usize>(&mut self,consumer:&super::consumer::XmlPagedPngConsumer<'_,I,O>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedCloneProgress,ValueError>{
  let before=effect.performed_work();let result=(||{let range=self.range.ok_or_else(||invalid("image href is not retained"))?;if self.consumed||consumer.range()!=(range.start,range.end)||!consumer.is_complete(){return Err(invalid("image href consumer has not completed its retained range"))}let quote=RetirementDemand{copy_bytes:std::mem::size_of::<Option<ImageHrefRange>>()+std::mem::size_of::<Option<OriginalSourceTurnIdentity>>()+1,depth:1,..Default::default()};if self.source.is_none()||effect.work_source_turn()!=self.source{return Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner,"image href changed its original source turn"))}if !retained_clone_grant_admits(effect.grant(),quote)||effect.remaining_work_units()?<1{return Ok(Default::default())}if !effect.performed(1)?{return Err(invalid("image href finish work refused"))}self.range=None;self.source=None;self.consumed=true;Ok(RetainedCloneProgress{copied_items:1,copied_bytes:quote.copy_bytes,..Default::default()})})();RetainedWorkOutcome{result,work:effect.performed_work()-before}
 }
}
