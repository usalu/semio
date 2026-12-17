//! 🗃️ Stages exact-revision raster leases and publishes only a completed immutable set.
use std::{mem::{size_of,ManuallyDrop}, sync::Arc};
use semio_framework_pixels::{PagedRaster,retirement::PagedRasterLease};
use semio_framework_value::{PagedList,RetainedAllocationEffect,ValueError,ValueRefusalKind};
use semio_framework_value::retirement::RetireOwned;
use semio_framework_value_persistent::work::RetainedWorkLedger;
use semio_framework_value_control_contract::OriginalSourceTurnIdentity;
use semio_s_artifact_draw_drawing_model::{snapshot::DrawingSnapshot,raster_blob::{RasterReference},raster_blob_wire::DrawingRasterBlobReference};
use store::os_store::snapshot_read::SnapshotRead;
use super::preparation::{DrawingSceneSource,SnapshotRasterLookup,SnapshotRasterRevision};
use super::rebuild::RasterRebuild;
use super::archive_page::ArchiveRasterPage;

fn invalid()->ValueError{ValueError::literal(ValueRefusalKind::InvalidValue,"Raster cache authority refused")}

struct Entry{reference:RasterReference,image:PagedRasterLease}
impl RetireOwned for Entry{
 type RetirementCursor=<PagedRasterLease as RetireOwned>::RetirementCursor;
 fn retirement_seed(self)->Self::RetirementCursor{self.image.retirement_seed()}
 fn retirement_birth_bytes(&self)->Option<usize>{self.image.retirement_birth_bytes()}
 fn controlled_retirement_supported()->bool{true}
}
#[derive(semio_framework_value::RetireOwned)]
#[doc(hidden)]
pub struct Roots{entries:Vec<Entry>,pending:Option<PagedRaster>,rejected:Option<PagedRasterLease>}

/// 🧱 A private builder retains its exact snapshot until every asset is scanned.
pub(crate) struct RasterCacheBuilder<'a>{
 read:&'a SnapshotRead<DrawingSnapshot>,revision:SnapshotRasterRevision,source:OriginalSourceTurnIdentity,
 at:usize,active:Option<RasterRebuild<'a>>,roots:ManuallyDrop<Roots>,cancelled:bool,
}
impl<'a> RasterCacheBuilder<'a>{
 pub(crate) fn new(read:&'a SnapshotRead<DrawingSnapshot>,revision:SnapshotRasterRevision,source:OriginalSourceTurnIdentity)->Result<Self,ValueError>{
  if read.lease_identity().is_none_or(|(issuer,_,_)|issuer!=revision.issuer)||!read.commit_authority_matches(revision.generation,revision.canonical){return Err(invalid())}
  Ok(Self{read,revision,source,at:0,active:None,roots:ManuallyDrop::new(Roots{entries:Vec::new(),pending:None,rejected:None}),cancelled:false})
 }
 fn asset(&self)->Option<&semio_s_artifact_draw_drawing_model::DrawingImageAsset>{self.read.get().asset_at(self.at).map(|(_,a)|a)}
 pub(crate) fn begin(&mut self,slot:&'a mut Option<PagedList<[u8;4],{usize::MAX}>>,work:&mut RetainedWorkLedger)->Result<bool,ValueError>{
  if self.cancelled||self.active.is_some()||self.roots.pending.is_some()||self.roots.rejected.is_some(){return Err(invalid())}
  let Some(asset)=self.asset()else{return if self.at==self.read.get().asset_count(){Ok(false)}else{Err(invalid())}};
  if !asset.valid_storage(){return Err(invalid())}
  let Some(reference)=asset.blob.as_ref()else{if !work.can_step(){return Ok(false)}self.at+=1;return Ok(true)};
  let reference=reference.checked().map_err(|_|invalid())?;
  if !work.copy_bytes(size_of::<RasterRebuild<'a>>()){return Ok(false)}
  self.active=Some(RasterRebuild::new(self.source,reference,slot)?);Ok(true)
 }
 pub(crate) fn step(&mut self,page:&ArchiveRasterPage<'_,'_>,effect:&mut RetainedAllocationEffect<'_>)->semio_framework_value::RetainedWorkOutcome<semio_framework_value::RetainedCloneProgress,ValueError>{
  if self.cancelled||effect.work_source_turn()!=Some(self.source){return semio_framework_value::RetainedWorkOutcome{result:Err(invalid()),work:0}}
  match self.active.as_mut(){Some(rebuild)=>rebuild.step(page,effect),None=>semio_framework_value::RetainedWorkOutcome{result:Err(invalid()),work:0}}
 }
 pub(crate) fn stage(&mut self,work:&mut RetainedWorkLedger,effect:&mut RetainedAllocationEffect<'_>)->Result<bool,ValueError>{
  if self.cancelled||effect.work_source_turn()!=Some(self.source)||self.roots.rejected.is_some(){return Err(invalid())}
  let rebuild=self.active.as_mut().ok_or_else(invalid)?;if !rebuild.completed(){return Ok(false)}
  let reference=rebuild.reference();
  if self.roots.entries.len()==self.roots.entries.capacity(){
   let target=self.roots.entries.len().checked_add(1).and_then(usize::checked_next_power_of_two).ok_or_else(invalid)?;
   if !work.reserve_vec(&mut self.roots.entries,target,effect.actual()).map_err(|_|invalid())?{return Ok(false)}
  }
  if !work.vec_slot(&mut self.roots.entries).map_err(|_|invalid())?||!work.copy_bytes(size_of::<Option<PagedRaster>>())||!work.arc_ready::<PagedRaster>().map_err(|_|invalid())? {return Ok(false)}
  let raster=match self.roots.pending.take(){Some(raster)=>raster,None=>PagedRaster{width:reference.width,height:reference.height,samples:rebuild.take_samples().ok_or_else(invalid)?}};
  let image=match work.arc_new(raster,effect.actual()){Ok(image)=>image,Err((_,raster))=>{self.roots.pending=Some(raster);return Err(invalid())}};
  if let Err((_,entry))=work.vec_push(&mut self.roots.entries,Entry{reference,image:PagedRasterLease(image)}){self.roots.rejected=Some(entry.image);return Err(invalid())}
  self.active=None;self.at+=1;Ok(true)
 }
 pub(crate) fn complete(&self)->bool{!self.cancelled&&self.active.is_none()&&self.roots.pending.is_none()&&self.roots.rejected.is_none()&&self.at==self.read.get().asset_count()}
 pub(crate) fn cancel(&mut self){self.cancelled=true;if let Some(active)=self.active.as_mut(){active.cancel()}}
 /// 🏁 The caller pays the transfer and retains the returned cache under funded retirement.
 pub(crate) fn publish(mut self,work:&mut RetainedWorkLedger)->Result<AuthenticatedRasterCache,Self>{
  if !self.complete()||!work.copy_bytes(size_of::<Roots>()+size_of::<SnapshotRasterRevision>()){return Err(self)}
  let roots=unsafe{ManuallyDrop::take(&mut self.roots)};self.roots=ManuallyDrop::new(Roots{entries:Vec::new(),pending:None,rejected:None});
  Ok(AuthenticatedRasterCache{revision:self.revision,roots:ManuallyDrop::new(roots)})
 }
 /// ♻️ Returns private partial owners for the caller's controlled retirement; external sample slot remains with its original owner.
 pub(crate) fn into_roots(mut self)->Roots{if let Some(active)=self.active.as_mut(){active.cancel()}self.active=None;let roots=unsafe{ManuallyDrop::take(&mut self.roots)};self.roots=ManuallyDrop::new(Roots{entries:Vec::new(),pending:None,rejected:None});roots}
}

/// 🔒️ Only a completed cache builder can create an immutable raster publication.
pub struct AuthenticatedRasterCache{revision:SnapshotRasterRevision,roots:ManuallyDrop<Roots>}
impl AuthenticatedRasterCache{
 /// 🪪️ Returns the captured immutable revision used by every cache lookup.
 pub fn revision(&self)->SnapshotRasterRevision{self.revision}
}
impl SnapshotRasterLookup for AuthenticatedRasterCache{
 fn raster(&self,revision:SnapshotRasterRevision,reference:&DrawingRasterBlobReference)->Option<&Arc<PagedRaster>>{
  if revision!=self.revision{return None}let reference=reference.checked().ok()?;
  self.roots.entries.iter().find(|entry|entry.reference==reference).map(|entry|&entry.image.0)
 }
}
impl RetireOwned for AuthenticatedRasterCache{
 type RetirementCursor=<Roots as RetireOwned>::RetirementCursor;
 fn retirement_seed(mut self)->Self::RetirementCursor{let roots=unsafe{ManuallyDrop::take(&mut self.roots)};self.roots=ManuallyDrop::new(Roots{entries:Vec::new(),pending:None,rejected:None});roots.retirement_seed()}
 fn retirement_birth_bytes(&self)->Option<usize>{self.roots.retirement_birth_bytes()}
 fn controlled_retirement_supported()->bool{true}
}

impl Drop for RasterCacheBuilder<'_>{fn drop(&mut self){assert!(std::thread::panicking()||self.active.is_none(),"active raster rebuild requires cancellation");assert!(std::thread::panicking()||self.roots.entries.is_empty()&&self.roots.entries.capacity()==0&&self.roots.pending.is_none()&&self.roots.rejected.is_none(),"raster cache builder requires funded close");if self.roots.entries.is_empty()&&self.roots.entries.capacity()==0&&self.roots.pending.is_none()&&self.roots.rejected.is_none(){unsafe{ManuallyDrop::drop(&mut self.roots)}}}}
impl Drop for AuthenticatedRasterCache{fn drop(&mut self){assert!(std::thread::panicking()||self.roots.entries.is_empty()&&self.roots.entries.capacity()==0&&self.roots.pending.is_none()&&self.roots.rejected.is_none(),"raster cache requires funded close");if self.roots.entries.is_empty()&&self.roots.entries.capacity()==0&&self.roots.pending.is_none()&&self.roots.rejected.is_none(){unsafe{ManuallyDrop::drop(&mut self.roots)}}}}
