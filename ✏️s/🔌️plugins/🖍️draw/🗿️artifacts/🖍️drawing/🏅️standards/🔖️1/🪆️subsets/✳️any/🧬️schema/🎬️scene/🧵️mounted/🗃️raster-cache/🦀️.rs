//! 🗃️ Stages exact-revision raster leases and publishes only a completed immutable set.
use std::{mem::{size_of,ManuallyDrop}, sync::Arc};
use semio_framework_pixels::{PagedRaster,retirement::PagedRasterLease};
use semio_framework_value::{PagedList,RetainedAllocationEffect,ValueError,ValueRefusalKind};
use semio_framework_value::retirement::RetireOwned;
use semio_framework_value::work::RetainedWorkLedger;
use semio_framework_value::retained_clone::{OriginalSourceTurnIdentity,OriginalSourceTurnIssuerIdentity};
use semio_framework_value::ByteReadSource;
use protocol::channel::archive_ingress::{blob_page::session::VerifiedOwnedBlobPage};
use semio_s_artifact_draw_drawing_model::{snapshot::DrawingSnapshot,raster_blob::{RasterReference,BlobReference,BLOB_PAYLOAD_BYTES},raster_blob_wire::DrawingRasterBlobReference};
use store::os_store::snapshot_read::SnapshotRead;
use semio_s_artifact_draw_drawing_scene::preparation::{DrawingSceneSource,SnapshotRasterLookup,SnapshotRasterRevision};
use super::rebuild::RasterRebuild;
struct VerifiedRasterPage<'a>{page:&'a VerifiedOwnedBlobPage}
impl VerifiedRasterPage<'_> {
 fn read(&self, blob: &BlobReference, index: u32, offset: usize, samples: &mut [[u8; 4]]) -> bool {
  let loan = self.page.loan();
  if loan.root != blob.root || loan.size != blob.size || loan.pages != blob.pages || loan.index != index {
   return false;
  }
  let expected = (blob.size - u64::from(index) * BLOB_PAYLOAD_BYTES).min(BLOB_PAYLOAD_BYTES) as usize;
  let output = samples.as_flattened_mut();
  self.page.bytes().len() == 56 + expected
   && offset.checked_add(output.len()).is_some_and(|end| end <= expected)
   && self.page.bytes().read_bytes(56 + offset, output) == output.len()
 }
}

fn invalid()->ValueError{ValueError::literal(ValueRefusalKind::InvalidValue,"Raster cache authority refused")}

struct Entry{asset_index:usize,reference:RasterReference,image:PagedRasterLease}
impl RetireOwned for Entry{
 type RetirementCursor=<PagedRasterLease as RetireOwned>::RetirementCursor;
 fn retirement_seed(self)->Self::RetirementCursor{self.image.retirement_seed()}
 fn retirement_birth_bytes(&self)->Option<usize>{self.image.retirement_birth_bytes()}
 fn controlled_retirement_supported()->bool{true}
}
#[derive(semio_framework_value::RetireOwned)]
#[doc(hidden)]
pub struct Roots{selected:PagedList<usize,{usize::MAX}>,active:Option<RasterRebuild>,entries:Vec<Entry>,pending:Option<PagedRaster>,rejected:Option<PagedRasterLease>}

/// 🧱 A private builder retains its exact snapshot until every asset is scanned.
pub(crate) struct RasterCacheBuilder{
 read:ManuallyDrop<Option<SnapshotRead<DrawingSnapshot>>>,revision:SnapshotRasterRevision,source:OriginalSourceTurnIssuerIdentity,load:u64,next_digest:Option<[u8;32]>,
 at:usize,duplicate_at:usize,roots:ManuallyDrop<Roots>,cancelled:bool,
}
impl RasterCacheBuilder{
 pub(crate) fn new(read:SnapshotRead<DrawingSnapshot>,revision:SnapshotRasterRevision,load:u64,source:OriginalSourceTurnIdentity,selected:PagedList<usize,{usize::MAX}>)->Result<Self,(ValueError,SnapshotRead<DrawingSnapshot>,PagedList<usize,{usize::MAX}>)>{
  if load==0||load>9007199254740991||read.lease_identity().is_none_or(|(issuer,_,_)|issuer!=revision.issuer)||!read.commit_authority_matches(revision.generation,revision.canonical){return Err((invalid(),read,selected))}
  Ok(Self{read:ManuallyDrop::new(Some(read)),revision,source:source.issuer(),load,next_digest:None,at:0,duplicate_at:0,roots:ManuallyDrop::new(Roots{selected,active:None,entries:Vec::new(),pending:None,rejected:None}),cancelled:false})
 }
 fn asset(&self)->Option<&semio_s_artifact_draw_drawing_model::DrawingImageAsset>{self.read.as_ref().expect("held snapshot").get().asset_at(*self.roots.selected.get(self.at)?).map(|(_,a)|a)}
 pub(crate) fn begin(&mut self,load:u64,previous:Option<&AuthenticatedRasterCache>,work:&mut RetainedWorkLedger,effect:&mut RetainedAllocationEffect<'_>)->Result<bool,ValueError>{
  let turn=effect.work_source_turn().ok_or_else(invalid)?;
  if self.cancelled||load!=self.load||turn.issuer()!=self.source||self.roots.active.is_some()||self.roots.pending.is_some()||self.roots.rejected.is_some(){return Err(invalid())}
  let Some(asset)=self.asset()else{return if self.at==self.roots.selected.len(){Ok(false)}else{Err(invalid())}};
  if !asset.valid_storage(){return Err(invalid())}
  let reference=asset.blob.as_ref().ok_or_else(invalid)?;
  let reference=reference.checked().map_err(|_|invalid())?;
  let index=*self.roots.selected.get(self.at).ok_or_else(invalid)?;
  let prior=previous
   .filter(|cache| cache.revision.issuer==self.revision.issuer)
   .and_then(|cache| cache.exact_raster(index,reference));
  let local=self.roots.entries.get(self.duplicate_at);
  if prior.is_some()||local.is_some_and(|entry|entry.reference==reference) {
   if !work.can_step(){return Ok(false)}
   let roots=&mut *self.roots;
   if roots.entries.len()==roots.entries.capacity(){
    let target=roots.entries.len().checked_add(1).and_then(usize::checked_next_power_of_two).ok_or_else(invalid)?;
    if !work.reserve_vec(&mut roots.entries,target,effect.actual()).map_err(|_|invalid())?{return Ok(false)}
   }
   if !work.vec_slot(&mut roots.entries).map_err(|_|invalid())?||!work.copy_bytes(size_of::<Arc<PagedRaster>>()){return Ok(false)}
   let image=match prior {Some(image)=>Arc::clone(image),None=>Arc::clone(&roots.entries[self.duplicate_at].image.0)};
   if let Err((_,entry))=work.vec_push(&mut roots.entries,Entry{asset_index:index,reference,image:PagedRasterLease(image)}){
    roots.rejected=Some(entry.image);return Err(invalid())
   }
   self.at+=1;self.duplicate_at=0;return Ok(true)
  }
  if local.is_some(){
   if !work.can_step(){return Ok(false)}
   self.duplicate_at+=1;return Ok(true)
  }
  self.duplicate_at=0;
  if !work.copy_bytes(size_of::<RasterRebuild>()+size_of::<PagedList<[u8;4],{usize::MAX}>>()){return Ok(false)}
  self.next_digest=Some(reference.blob.root);self.roots.active=Some(RasterRebuild::new(turn,reference)?);Ok(true)
 }
 /// 🧾️ Accepts only a verifier-owned page for this exact load and expected hash-chain position.
 pub(crate) fn step(&mut self,load:u64,page:&VerifiedOwnedBlobPage,effect:&mut RetainedAllocationEffect<'_>)->semio_framework_value::RetainedWorkOutcome<semio_framework_value::RetainedCloneProgress,ValueError>{
  let Some(turn)=effect.work_source_turn()else{return semio_framework_value::RetainedWorkOutcome{result:Err(invalid()),work:0}};
  if self.cancelled||load!=self.load||turn.issuer()!=self.source{return semio_framework_value::RetainedWorkOutcome{result:Err(invalid()),work:0}}
  let Some(rebuild)=self.roots.active.as_mut()else{return semio_framework_value::RetainedWorkOutcome{result:Err(invalid()),work:0}};
  let reference=rebuild.reference();let index=rebuild.next_page();let loan=page.loan();
  if loan.root!=reference.blob.root||loan.size!=reference.blob.size||loan.pages!=reference.blob.pages||loan.index!=index||Some(loan.digest)!=self.next_digest{return semio_framework_value::RetainedWorkOutcome{result:Err(invalid()),work:0}}
  let source = VerifiedRasterPage { page };
  let turn_result = rebuild.step(turn, effect, |index, offset, output| source.read(&reference.blob, index, offset, output));
  if turn_result.result.is_ok()&&rebuild.next_page()!=index{self.next_digest=Some(page.next())}
  turn_result
 }
 pub(crate) fn stage(&mut self,load:u64,work:&mut RetainedWorkLedger,effect:&mut RetainedAllocationEffect<'_>)->Result<bool,ValueError>{
  if self.cancelled||load!=self.load||effect.work_source_turn().is_none_or(|turn|turn.issuer()!=self.source)||self.roots.rejected.is_some(){return Err(invalid())}
  let roots=&mut *self.roots;let rebuild=roots.active.as_mut().ok_or_else(invalid)?;if !rebuild.completed(){return Ok(false)}
  let reference=rebuild.reference();
  if roots.entries.len()==roots.entries.capacity(){
   let target=roots.entries.len().checked_add(1).and_then(usize::checked_next_power_of_two).ok_or_else(invalid)?;
   if !work.reserve_vec(&mut roots.entries,target,effect.actual()).map_err(|_|invalid())?{return Ok(false)}
  }
  if !work.vec_slot(&mut roots.entries).map_err(|_|invalid())?||!work.copy_bytes(size_of::<Option<PagedRaster>>())||!work.arc_ready::<PagedRaster>().map_err(|_|invalid())? {return Ok(false)}
  let raster=match roots.pending.take(){Some(raster)=>raster,None=>PagedRaster{width:reference.width,height:reference.height,samples:rebuild.take_samples().ok_or_else(invalid)?}};
  let image=match work.arc_new(raster,effect.actual()){Ok(image)=>image,Err((_,raster))=>{roots.pending=Some(raster);return Err(invalid())}};
  let asset_index=*roots.selected.get(self.at).ok_or_else(invalid)?;
  if let Err((_,entry))=work.vec_push(&mut roots.entries,Entry{asset_index,reference,image:PagedRasterLease(image)}){roots.rejected=Some(entry.image);return Err(invalid())}
  roots.active=None;self.next_digest=None;self.at+=1;self.duplicate_at=0;Ok(true)
 }
 pub(crate) fn has_active(&self)->bool{self.roots.active.is_some()}
 pub(crate) fn pending_page(&self)->Option<(RasterReference,u32,[u8;32])>{let active=self.roots.active.as_ref()?;if active.completed(){return None}Some((active.reference(),active.next_page(),self.next_digest?))}
 pub(crate) fn page_done(&self,index:u32)->bool{self.roots.active.as_ref().is_some_and(|active|active.completed()||active.next_page()>index)}
 pub(crate) fn accepts_turn(&self,turn:OriginalSourceTurnIdentity)->bool{turn.issuer()==self.source}
 pub(crate) fn current_authority_matches(&self)->bool{self.read.as_ref().is_some_and(|read|read.commit_authority_matches(self.revision.generation,self.revision.canonical))}
 pub(crate) fn publish_bytes()->usize{size_of::<Roots>()+size_of::<SnapshotRasterRevision>()+size_of::<Option<SnapshotRead<DrawingSnapshot>>>()}
 pub(crate) fn complete(&self)->bool{!self.cancelled&&self.roots.active.is_none()&&self.roots.pending.is_none()&&self.roots.rejected.is_none()&&self.at==self.roots.selected.len()}
 pub(crate) fn cancel(&mut self){self.cancelled=true;if let Some(active)=self.roots.active.as_mut(){active.cancel()}}
 /// 🏁 The caller pays the transfer and retains the returned cache under funded retirement.
 pub(crate) fn publish(mut self,load:u64,work:&mut RetainedWorkLedger,effect:&RetainedAllocationEffect<'_>)->Result<(SnapshotRead<DrawingSnapshot>,AuthenticatedRasterCache),Self>{
  if load!=self.load||effect.work_source_turn().is_none_or(|turn|turn.issuer()!=self.source)||!self.complete()||!work.copy_bytes(Self::publish_bytes()){return Err(self)}
  let roots=unsafe{ManuallyDrop::take(&mut self.roots)};self.roots=ManuallyDrop::new(Roots{selected:PagedList::new(),active:None,entries:Vec::new(),pending:None,rejected:None});
  let read=self.read.take().expect("held snapshot");Ok((read,AuthenticatedRasterCache{revision:self.revision,roots:ManuallyDrop::new(roots)}))
 }
 /// 📏️ Quotes the cancelled builder's read and partial-root handoff.
 pub(crate) fn cancel_take_bytes()->usize{size_of::<Roots>()+2*size_of::<Option<SnapshotRead<DrawingSnapshot>>>()+size_of::<Option<semio_framework_value::retirement::controlled::ControlledRetirement<Roots>>>()+size_of::<Option<Self>>()}
 /// ♻️ Returns the exact snapshot read and private partial owners for funded retirement.
 pub(crate) fn into_parts(mut self,work:&mut RetainedWorkLedger)->Result<(SnapshotRead<DrawingSnapshot>,Roots),Self>{
  if !work.copy_bytes(Self::cancel_take_bytes()){return Err(self)}
  if let Some(active)=self.roots.active.as_mut(){active.cancel()}
  let roots=unsafe{ManuallyDrop::take(&mut self.roots)};self.roots=ManuallyDrop::new(Roots{selected:PagedList::new(),active:None,entries:Vec::new(),pending:None,rejected:None});
  let read=self.read.take().expect("held snapshot");Ok((read,roots))
 }
}

/// 🔒️ Only a completed cache builder can create an immutable raster publication.
pub struct AuthenticatedRasterCache{revision:SnapshotRasterRevision,roots:ManuallyDrop<Roots>}
impl AuthenticatedRasterCache{
 /// 🪪️ Returns the captured immutable revision used by every cache lookup.
 pub fn revision(&self)->SnapshotRasterRevision{self.revision}
 fn exact_raster(&self,index:usize,reference:RasterReference)->Option<&Arc<PagedRaster>>{
  let at=self.roots.entries.binary_search_by_key(&index,|entry|entry.asset_index).ok()?;
  let entry=&self.roots.entries[at];
  (entry.reference==reference).then_some(&entry.image.0)
 }
}
impl SnapshotRasterLookup for AuthenticatedRasterCache{
 fn covers(&self,revision:SnapshotRasterRevision)->bool{revision==self.revision}
 fn raster(&self,revision:SnapshotRasterRevision,index:usize,reference:&DrawingRasterBlobReference)->Option<&Arc<PagedRaster>>{
  if revision!=self.revision{return None}
  self.exact_raster(index,reference.checked().ok()?)
 }
}
impl RetireOwned for AuthenticatedRasterCache{
 type RetirementCursor=<Roots as RetireOwned>::RetirementCursor;
 fn retirement_seed(mut self)->Self::RetirementCursor{let roots=unsafe{ManuallyDrop::take(&mut self.roots)};self.roots=ManuallyDrop::new(Roots{selected:PagedList::new(),active:None,entries:Vec::new(),pending:None,rejected:None});roots.retirement_seed()}
 fn retirement_birth_bytes(&self)->Option<usize>{self.roots.retirement_birth_bytes()}
 fn controlled_retirement_supported()->bool{true}
}

impl Drop for RasterCacheBuilder{fn drop(&mut self){assert!(std::thread::panicking()||self.read.is_none()&&self.roots.active.is_none(),"snapshot and active raster rebuild require funded return");assert!(std::thread::panicking()||self.roots.entries.is_empty()&&self.roots.entries.capacity()==0&&self.roots.pending.is_none()&&self.roots.rejected.is_none(),"raster cache builder requires funded close");if self.roots.entries.is_empty()&&self.roots.entries.capacity()==0&&self.roots.pending.is_none()&&self.roots.rejected.is_none()&&self.roots.active.is_none(){unsafe{ManuallyDrop::drop(&mut self.roots)}}if self.read.is_none(){unsafe{ManuallyDrop::drop(&mut self.read)}}}}
impl Drop for AuthenticatedRasterCache{fn drop(&mut self){assert!(std::thread::panicking()||self.roots.entries.is_empty()&&self.roots.entries.capacity()==0&&self.roots.pending.is_none()&&self.roots.rejected.is_none(),"raster cache requires funded close");if self.roots.entries.is_empty()&&self.roots.entries.capacity()==0&&self.roots.pending.is_none()&&self.roots.rejected.is_none()&&self.roots.active.is_none(){unsafe{ManuallyDrop::drop(&mut self.roots)}}}}
