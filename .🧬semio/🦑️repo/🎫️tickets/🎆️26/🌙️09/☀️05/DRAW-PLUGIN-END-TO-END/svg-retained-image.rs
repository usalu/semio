//! 🖼️ Paid SVG-specific embedded PNG source and placement handoff.
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneProgress,RetainedWorkOutcome,RetirementDemand,ValueError,ValueRefusalKind,paged::PagedBytes,retained_clone::retained_clone_grant_admits,retirement::controlled::ControlledRetirement};
use semio_framework_value_control_contract::OriginalSourceTurnIdentity;
use super::bound::BoundXmlPagedPng;
#[derive(Clone,Copy,Debug,semio_framework_value::RetireOwned)]
pub struct ImagePlacement{pub x:f64,pub y:f64,pub width:f64,pub height:f64,pub transform:[f64;6]}
#[derive(semio_framework_value::RetireOwned)]
pub struct SvgRetainedImage<const N:usize>{pub asset_id:String,pub placement:ImagePlacement,pub encoded_png:PagedBytes<N>}
#[derive(semio_framework_value::RetireOwned)]
pub struct SvgImageMetadata{pub asset_id:String,pub placement:ImagePlacement}
pub struct BoundSvgImage<const N:usize>{source:OriginalSourceTurnIdentity,owner:ControlledRetirement<SvgRetainedImage<N>>}
fn invalid(reason:&'static str)->ValueError{ValueError::literal(ValueRefusalKind::InvalidValue,reason)}
impl<const N:usize> BoundSvgImage<N>{
 pub fn matches_source(&self,effect:&RetainedAllocationEffect<'_>)->bool{effect.work_source_turn()==Some(self.source)}
 pub fn view(&self)->Option<&SvgRetainedImage<N>>{self.owner.original()}
 pub fn terminal_is_empty(&self)->bool{self.owner.terminal_is_empty()}
 pub fn close_step(&mut self,body:usize,effect:&mut RetainedAllocationEffect<'_>)->semio_framework_value::OriginalRetirementPoll{
  if effect.work_source_turn()!=Some(self.source){return semio_framework_value::RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner,"SVG image retirement changed source").into()),work:0})}
  self.owner.step(body,effect)
 }
 pub fn split(&mut self,png:&mut Option<ControlledRetirement<PagedBytes<N>>>,metadata:&mut Option<SvgImageMetadata>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedCloneProgress,ValueError>{
  let before=effect.performed_work();let result=(||{
   if effect.work_source_turn()!=Some(self.source){return Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner,"SVG image split changed source"))}
   if png.is_some()||metadata.is_some()||self.owner.original().is_none(){return Err(invalid("SVG image split owner unavailable"))}
   let d=RetirementDemand{copy_bytes:std::mem::size_of::<SvgRetainedImage<N>>()+std::mem::size_of::<Option<ControlledRetirement<PagedBytes<N>>>>()+std::mem::size_of::<Option<SvgImageMetadata>>(),depth:1,..Default::default()};
   if !retained_clone_grant_admits(effect.grant(),d)||effect.remaining_work_units()?<1{return Ok(Default::default())}if !effect.performed(1)?{return Err(invalid("SVG image split work refused"))}
   let image=self.owner.take_original().ok_or_else(||invalid("SVG image split already retired"))?;
   let SvgRetainedImage{asset_id,placement,encoded_png}=image;
   match ControlledRetirement::new(encoded_png){Ok(value)=>{*png=Some(value);*metadata=Some(SvgImageMetadata{asset_id,placement});},Err((error,encoded_png))=>{self.owner=ControlledRetirement::retain(SvgRetainedImage{asset_id,placement,encoded_png});return Err(error)}}
   Ok(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()})
  })();RetainedWorkOutcome{result,work:effect.performed_work()-before}
 }
}
pub fn admit<const I:usize,const N:usize>(consumer:&mut BoundXmlPagedPng<'_,I,N>,id:&mut Option<String>,placement:ImagePlacement,output:&mut Option<BoundSvgImage<N>>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedCloneProgress,ValueError>{
 let before=effect.performed_work();let result=(||{
  if !consumer.matches_source(effect){return Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner,"SVG image changed its original source"))}
  if output.is_some()||!consumer.completed()||consumer.progress().1<8{return Err(invalid("SVG image PNG owner is not complete"))}
  if !id.as_ref().is_some_and(|id|!id.is_empty()&&id.len()<=1024){return Err(invalid("SVG image identity refused"))}
  if ![placement.x,placement.y,placement.width,placement.height].iter().chain(placement.transform.iter()).all(|n|n.is_finite())||placement.width<=0.0||placement.height<=0.0{return Err(invalid("SVG image placement refused"))}
  let d=RetirementDemand{copy_bytes:std::mem::size_of::<BoundSvgImage<N>>()+std::mem::size_of::<Option<String>>()+std::mem::size_of::<PagedBytes<N>>()+std::mem::size_of::<Option<BoundSvgImage<N>>>(),depth:1,..Default::default()};
  if !retained_clone_grant_admits(effect.grant(),d)||effect.remaining_work_units()?<1{return Ok(Default::default())}if !effect.performed(1)?{return Err(invalid("SVG image handoff work refused"))}
  let encoded_png=consumer.take_completed().ok_or_else(||invalid("SVG image PNG was already transferred"))?;
  let image=SvgRetainedImage{asset_id:id.take().unwrap(),placement,encoded_png};
  *output=Some(BoundSvgImage{source:effect.work_source_turn().unwrap(),owner:ControlledRetirement::retain(image)});
  Ok(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()})
 })();RetainedWorkOutcome{result,work:effect.performed_work()-before}
}
