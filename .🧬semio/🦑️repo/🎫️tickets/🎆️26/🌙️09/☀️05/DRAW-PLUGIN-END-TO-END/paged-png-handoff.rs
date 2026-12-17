//! 🫴️ Shared original-effect handoffs between paid encoded pages and paged PNG samples.
use semio_framework_pixels::{PagedRaster,png_decoding::{PngDecodeJob,PngDecodeLimits}};
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneProgress,RetainedWorkOutcome,ValueError,ValueRefusalKind,paged::PagedBytes,retirement::controlled::ControlledRetirement};
fn invalid()->ValueError{ValueError::literal(ValueRefusalKind::InvalidValue,"Paged PNG handoff refused")}
pub fn admit<const N:usize>(encoded:&mut ControlledRetirement<PagedBytes<N>>,decoder:&mut Option<PngDecodeJob<PagedBytes<N>>>,limits:PngDecodeLimits,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedCloneProgress,ValueError>{
 let before=effect.performed_work();let result=(||{if decoder.is_some(){return Err(invalid())}let Some((value,receipt))=PngDecodeJob::admit_paged_raster(encoded,limits,effect).map_err(|_|invalid())? else{return Ok(Default::default())};*decoder=Some(value);Ok(receipt)})();RetainedWorkOutcome{result,work:effect.performed_work()-before}
}
pub fn take<const N:usize>(decoder:&mut PngDecodeJob<PagedBytes<N>>,output:&mut Option<PagedRaster>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedCloneProgress,ValueError>{
 let before=effect.performed_work();let result=(||{if output.is_some(){return Err(invalid())}let grant=effect.grant();if grant.maximum_items==0||grant.maximum_depth==0||grant.maximum_copy_bytes<std::mem::size_of::<PagedRaster>()||effect.remaining_work_units()?<1{return Ok(Default::default())}if !effect.performed(1)?{return Err(invalid())}let Some((raster,receipt))=decoder.take_paged_result(grant).map_err(|_|invalid())? else{return Ok(Default::default())};*output=Some(raster);Ok(receipt)})();RetainedWorkOutcome{result,work:effect.performed_work()-before}
}
