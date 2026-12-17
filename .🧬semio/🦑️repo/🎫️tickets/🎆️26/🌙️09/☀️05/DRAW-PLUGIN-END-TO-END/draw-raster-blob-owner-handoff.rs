//! 🖼️ Moves a completed paid raster rebuild into Draw or pixel ownership.
use semio_framework_value::{PagedList,RetainedAllocationEffect,RetainedCloneProgress,RetainedWorkOutcome,RetirementDemand,ValueError,ValueRefusalKind,retained_clone::retained_clone_grant_admits};
use semio_s_artifact_draw_drawing_model::DrawingImageAsset;
use semio_framework_pixels::PagedRaster;
use super::rebuild::RasterRebuild;
fn invalid()->ValueError{ValueError::literal(ValueRefusalKind::InvalidValue,"Draw raster owner handoff refused")}
pub enum RasterOwner { Asset(DrawingImageAsset), Raster(PagedRaster) }
pub fn transfer(rebuild:&mut RasterRebuild<'_>,output:&mut Option<RasterOwner>,as_asset:bool,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedCloneProgress,ValueError>{
 let before=effect.performed_work();let result=(||{
  let r=rebuild.reference();if effect.work_source_turn()!=Some(rebuild.source())||!rebuild.completed()||output.is_some()||rebuild.samples().is_none_or(|s|s.len() as u64!=r.blob.size/4){return Err(invalid())}
  let d=RetirementDemand{copy_bytes:std::mem::size_of::<Option<PagedList<[u8;4],{usize::MAX}>>>()+std::mem::size_of::<Option<RasterOwner>>(),depth:1,..Default::default()};
  if !retained_clone_grant_admits(effect.grant(),d)||effect.remaining_work_units()?<1{return Ok(Default::default())}if !effect.performed(1)?{return Err(invalid())}
  let samples=rebuild.take_samples().ok_or_else(invalid)?;*output=Some(if as_asset{RasterOwner::Asset(DrawingImageAsset{width:r.width,height:r.height,samples})}else{RasterOwner::Raster(PagedRaster{width:r.width,height:r.height,samples})});Ok(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()})
 })();RetainedWorkOutcome{result,work:effect.performed_work()-before}
}
