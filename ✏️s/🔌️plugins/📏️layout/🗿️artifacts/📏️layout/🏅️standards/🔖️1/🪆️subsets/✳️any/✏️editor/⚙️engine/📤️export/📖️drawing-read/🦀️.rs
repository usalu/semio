//! 📖️ The outer original retained owner lends one Drawing read to one publication-free export work turn.
use super::*;
use semio_framework_io_ports::ChildAdmissionRead;
use semio_framework_value::{RetirementDemand,ValueError,ValueRefusalKind};
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub enum LayoutExportWorkTurn{Pending,Progress,Ready}
semio_framework_value::artifact_retire_leaf!(LayoutExportWorkTurn);
pub(super) fn require_original_drawing_read<'a,T>(source:Option<DrawingSourceAddress>,read:Option<&'a T>)->Result<Option<&'a T>,ValueError>{if source.is_some()&&read.is_none(){return Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner,"Layout export requires the original qualified Drawing child read"))}Ok(read)}
impl LayoutExportJob{
 /// 🧭️ Returns only the active numeric address; lookup, qualification and source custody belong to the actual outer owner.
 pub fn required_drawing_source(&self)->Option<DrawingSourceAddress>{
  if self.closing{return None;}
  if self.stage==ExportStage::Plan&&self.drawing.as_ref().is_some_and(DrawingCompositionState::has_active){return self.drawing_source;}
  if self.stage==ExportStage::Encode{return self.required_step_drawing();}
  None
 }
 pub(super) fn required_step_drawing(&self)->Option<DrawingSourceAddress>{
  self.interchange_session.as_ref()?.required_step_drawing(&self.request.as_ref()?.snapshot)
 }
 /// ♻️ Original parent and child custody may close after every retained Drawing consumer and retirement has returned.
 pub fn drawing_consumers_terminal_is_empty(&self)->bool{self.drawing.is_none()&&self.drawing_retirement.is_none()}
 /// 📏️ Quotes the last selected original plan event and the same work milestone metadata.
 pub fn original_work_demand(&self)->Result<RetirementDemand,ValueError>{
  self.work_demand_with_assets(None, None)
 }
 /// 📦️ Quotes one original Package step with the existing retained asset owner.
 pub fn original_package_work_demand(&self, assets: &dyn Fn(&ChunkRope) -> Result<RetirementDemand, ValueError>, lookup: &dyn Fn(()) -> Result<RetirementDemand, ValueError>) -> Result<RetirementDemand, ValueError> {
  self.work_demand_with_assets(Some(assets), Some(lookup))
 }
 fn work_demand_with_assets(&self, assets: Option<&dyn Fn(&ChunkRope) -> Result<RetirementDemand, ValueError>>, lookup: Option<&dyn Fn(()) -> Result<RetirementDemand, ValueError>>) -> Result<RetirementDemand, ValueError> {
  let step_read=if self.stage==ExportStage::Encode&&self.required_step_drawing().is_some(){
   size_of::<semio_framework_io_ports::VectorGraphAdvance<'static>>()*2+size_of::<semio_framework_io_ports::ChildAdmissionSource<'static>>()
  }else{0};
  let own=RetirementDemand{copy_bytes:size_of::<u64>()*2+if self.restore_target.is_some(){size_of::<Option<LayoutExportCheckpoint>>()}else{0},depth:1,..Default::default()};
  let raster = match (self.stage, self.fidelity.as_ref()) {
   (ExportStage::Encode, _) if self.discarded.is_some() || self.discarded_retirement.is_some() => Some(super::plan_storage::owner_close_demand(&self.discarded, &self.discarded_retirement)?),
   (ExportStage::Encode, Some(state)) => match state.paged_raster_demand(&self.pdf_items)? {
    Some(demand) => Some(demand),
    None => match self.request.as_ref() { Some(request) => state.reduction_demand(&self.pdf_items, request.kind, self.planned_images)?, None => None },
   },
   _ => None,
  };
  let mut child = if let Some(raster) = raster { raster } else { match (self.stage, self.package_section, assets) {
   (ExportStage::Encode, PackageSection::Assets, Some(assets)) => assets(&self.output)?,
   (ExportStage::Plan, _, _) => self.plan_work_demand,
   (ExportStage::BeginEncode | ExportStage::Encode, _, _) => self.output_work_demand(false)?,
   (ExportStage::Base64, _, _) => self.output_work_demand(true)?,
   _ => Default::default(),
  }};
  if self.stage == ExportStage::Encode && matches!(self.package_section, PackageSection::Manifest | PackageSection::CentralDirectory) {
    if let Some(lookup) = lookup { let read = lookup(())?; child.copy_bytes = child.copy_bytes.checked_add(read.copy_bytes).ok_or_else(|| ValueError::literal(ValueRefusalKind::OwnershipLimit, "Layout export package lookup quote overflow"))?; child.depth = child.depth.max(read.depth); }
   }
   Ok(RetirementDemand{copy_bytes:own.copy_bytes.checked_add(child.copy_bytes).and_then(|bytes|bytes.checked_add(step_read)).ok_or_else(||ValueError::literal(ValueRefusalKind::OwnershipLimit,"Layout export original work quote overflow"))?,depth:own.depth.max(child.depth),..child})
 }
 /// 🧵️ Advances one actual unit and its original milestone without minting a second owner's publications.
 pub fn advance_original_work(&mut self,context:&mut StepContext<'_>,read:Option<&ChildAdmissionRead<'_>>)->Result<LayoutExportWorkTurn,semio_framework_job::OriginalTurnFailure>{
  self.advance_original_with_assets(context, read, None)
 }
 /// 📦️ Advances one original Package step with the same retained asset owner for the archive lifetime.
 pub fn advance_original_package(&mut self, context: &mut StepContext<'_>, assets: &mut dyn LayoutPackageAssets) -> Result<LayoutExportWorkTurn, semio_framework_job::OriginalTurnFailure> {
  if self.request.as_ref().is_none_or(|request| request.kind != LayoutExportKind::Package) {
   return Err(ValueError::invariant("original Package work requires a Package request").into());
  }
  self.advance_original_with_assets(context, None, Some(assets))
 }
 fn advance_original_with_assets(
  &mut self,
  context: &mut StepContext<'_>,
  read: Option<&ChildAdmissionRead<'_>>,
  assets: Option<&mut dyn LayoutPackageAssets>,
 ) -> Result<LayoutExportWorkTurn, semio_framework_job::OriginalTurnFailure> {
  if self.closing{return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"Layout export original work is closing").into())}
  if self.slot.publication.is_some()||self.slot.delivered{return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"Layout export original work cannot consume another publication owner's slot").into())}
  if context.is_cancelled()||context.should_yield(){return Ok(LayoutExportWorkTurn::Pending)}
  if (context.operation(),context.generation())!=self.source_identity{return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"Layout export original work requires its initiating operation").into())}
  if self.stage==ExportStage::Complete{return Ok(LayoutExportWorkTurn::Ready)}
  let grant=context.retained_grant();let restoring=self.restore_target.is_some();let own_items=2+usize::from(restoring);let own_copy=size_of::<u64>()*2+if restoring{size_of::<Option<LayoutExportCheckpoint>>()}else{0};if grant.maximum_items<own_items||grant.maximum_copy_bytes<own_copy||grant.maximum_depth==0{return Ok(LayoutExportWorkTurn::Pending)}
  context.set_stage(self.stage_name());let fuel_before=context.fuel_remaining();let before=self.milestone();context.with_retained_loan(semio_framework_value::RetainedCloneGrant{maximum_items:grant.maximum_items-own_items,maximum_copy_bytes:grant.maximum_copy_bytes-own_copy,..grant},|same|self.advance_one(same,read,assets))?;let committed=checkpoint::committed_milestone(before,self.milestone());self.commit_work_turn(committed,context)?;if context.fuel_remaining()==fuel_before{context.consume_fuel(1);}
  Ok(if self.stage==ExportStage::Complete{LayoutExportWorkTurn::Ready}else{LayoutExportWorkTurn::Progress})
 }
}
#[cfg(test)]#[path="🧪️tests.rs"]mod tests;
