//! 🛂️ Advances one mounted raster rebuild from an exact verifier-owned session page.
use semio_framework_job::{OriginalTurnFailure,StepContext,receive_original_retained_work};
use semio_framework_value::{ValueError,ValueRefusalKind};
use semio_os_kernel::channel::archive_ingress::folder_archive_load::FolderArchiveLoadKey;
use semio_plugin::SessionVerifiedBlobPage;
use crate::authenticated_raster_cache::RasterCacheBuilder;

fn invalid()->ValueError{ValueError::literal(ValueRefusalKind::InvalidValue,"drawing.raster-page-session-mismatch")}

/// 🔐️ The caller retains the verified page until this function reports its page fully consumed.
pub(crate) fn advance_verified_raster_page(
 builder:&mut RasterCacheBuilder,load:FolderArchiveLoadKey,source_owner:usize,generation:u64,
 witness:&SessionVerifiedBlobPage<'_>,cx:&mut StepContext<'_>,
)->Result<bool,OriginalTurnFailure>{
 let turn=cx.original_source_turn_identity().ok_or_else(invalid)?;
 if witness.key()!=load||witness.generation()!=generation||cx.generation().0!=generation
  ||witness.source()!=source_owner||cx.original_source_parent()?.source_identity()?!=source_owner
  ||witness.turn()!=turn{return Err(invalid().into())}
 let Some((reference,index,digest))=builder.pending_page()else{return Err(invalid().into())};
 let loan=witness.page().loan();
 if loan.root!=reference.blob.root||loan.size!=reference.blob.size||loan.pages!=reference.blob.pages||loan.index!=index||loan.digest!=digest{return Err(invalid().into())}
 if cx.should_yield(){return Ok(false)}
 let grant=cx.retained_grant();
 let Some((result,performed))=cx.with_original_effect(grant,|_,effect|builder.step(load,witness.page(),effect))?else{return Ok(false)};
 if performed>result.work{return Err(invalid().into())}
 receive_original_retained_work(cx,result)?;
 Ok(builder.page_done(index))
}
