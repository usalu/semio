//! 🗃️ Stages exact-revision raster leases and publishes only a completed immutable set.
use std::{mem::{size_of,ManuallyDrop}, sync::Arc};
use semio_framework_pixels::{PagedRaster,retirement::PagedRasterLease};
use semio_framework_value::{PagedList,RetainedAllocationEffect,ValueError,ValueRefusalKind};
use semio_framework_value::retirement::RetireOwned;
use semio_framework_value_persistent::work::RetainedWorkLedger;
use semio_framework_value::retained_clone::{OriginalSourceTurnIdentity,OriginalSourceTurnIssuerIdentity};
use semio_framework_value::ByteReadSource;
use protocol::channel::archive_ingress::{folder_archive_load::FolderArchiveLoadKey,blob_page::session::VerifiedOwnedBlobPage};
use semio_s_artifact_draw_drawing_model::{snapshot::DrawingSnapshot,raster_blob::{RasterReference,BlobReference,AuthenticatedRasterPages,BLOB_PAYLOAD_BYTES},raster_blob_wire::DrawingRasterBlobReference};
use store::os_store::snapshot_read::SnapshotRead;
use super::preparation::{DrawingSceneSource,SnapshotRasterLookup,SnapshotRasterRevision};
use super::rebuild::RasterRebuild;
struct VerifiedRasterPage<'a>{page:&'a VerifiedOwnedBlobPage}
impl AuthenticatedRasterPages for VerifiedRasterPage<'_>{
 fn page_len(&self,blob:&BlobReference,index:u32)->Option<usize>{let loan=self.page.loan();if loan.root!=blob.root||loan.size!=blob.size||loan.pages!=blob.pages||loan.index!=index{return None}let expected=(blob.size-u64::from(index)*BLOB_PAYLOAD_BYTES).min(BLOB_PAYLOAD_BYTES) as usize;(self.page.bytes().len()==56+expected).then_some(expected)}
 fn pixel(&self,blob:&BlobReference,index:u32,offset:usize)->Option<[u8;4]>{let len=self.page_len(blob,index)?;if offset.checked_add(4)?>len{return None}let mut pixel=[0;4];(self.page.bytes().read_bytes(56+offset,&mut pixel)==4).then_some(pixel)}
}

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
pub struct Roots{active:Option<RasterRebuild>,entries:Vec<Entry>,pending:Option<PagedRaster>,rejected:Option<PagedRasterLease>}

/// 🧱 A private builder retains its exact snapshot until every asset is scanned.
pub(crate) struct RasterCacheBuilder{
 read:ManuallyDrop<Option<SnapshotRead<DrawingSnapshot>>>,revision:SnapshotRasterRevision,source:OriginalSourceTurnIssuerIdentity,load:FolderArchiveLoadKey,next_digest:Option<[u8;32]>,
 at:usize,roots:ManuallyDrop<Roots>,cancelled:bool,
}
impl RasterCacheBuilder{
 pub(crate) fn new(read:SnapshotRead<DrawingSnapshot>,revision:SnapshotRasterRevision,load:FolderArchiveLoadKey,source:OriginalSourceTurnIdentity)->Result<Self,(ValueError,SnapshotRead<DrawingSnapshot>)>{
  if load.instance==0||load.activation==0||load.lifetime==0||load.operation().is_none()||read.lease_identity().is_none_or(|(issuer,_,_)|issuer!=revision.issuer)||!read.commit_authority_matches(revision.generation,revision.canonical){return Err((invalid(),read))}
  Ok(Self{read:ManuallyDrop::new(Some(read)),revision,source:source.issuer(),load,next_digest:None,at:0,roots:ManuallyDrop::new(Roots{active:None,entries:Vec::new(),pending:None,rejected:None}),cancelled:false})
 }
 fn asset(&self)->Option<&semio_s_artifact_draw_drawing_model::DrawingImageAsset>{self.read.as_ref().expect("held snapshot").get().asset_at(self.at).map(|(_,a)|a)}
 pub(crate) fn begin(&mut self,load:FolderArchiveLoadKey,work:&mut RetainedWorkLedger,effect:&RetainedAllocationEffect<'_>)->Result<bool,ValueError>{
  let turn=effect.work_source_turn().ok_or_else(invalid)?;
  if self.cancelled||load!=self.load||turn.issuer()!=self.source||self.roots.active.is_some()||self.roots.pending.is_some()||self.roots.rejected.is_some(){return Err(invalid())}
  let Some(asset)=self.asset()else{return if self.at==self.read.as_ref().expect("held snapshot").get().asset_count(){Ok(false)}else{Err(invalid())}};
  if !asset.valid_storage(){return Err(invalid())}
  let Some(reference)=asset.blob.as_ref()else{if !work.can_step(){return Ok(false)}self.at+=1;return Ok(true)};
  let reference=reference.checked().map_err(|_|invalid())?;
  if !work.copy_bytes(size_of::<RasterRebuild>()+size_of::<PagedList<[u8;4],{usize::MAX}>>()){return Ok(false)}
  self.next_digest=Some(reference.blob.root);self.roots.active=Some(RasterRebuild::new(turn,reference)?);Ok(true)
 }
 /// 🧾️ Accepts only a verifier-owned page for this exact load and expected hash-chain position.
 pub(crate) fn step(&mut self,load:FolderArchiveLoadKey,page:&VerifiedOwnedBlobPage,effect:&mut RetainedAllocationEffect<'_>)->semio_framework_value::RetainedWorkOutcome<semio_framework_value::RetainedCloneProgress,ValueError>{
  let Some(turn)=effect.work_source_turn()else{return semio_framework_value::RetainedWorkOutcome{result:Err(invalid()),work:0}};
  if self.cancelled||load!=self.load||turn.issuer()!=self.source{return semio_framework_value::RetainedWorkOutcome{result:Err(invalid()),work:0}}
  let Some(rebuild)=self.roots.active.as_mut()else{return semio_framework_value::RetainedWorkOutcome{result:Err(invalid()),work:0}};
  let reference=rebuild.reference();let index=rebuild.next_page();let loan=page.loan();
  if loan.root!=reference.blob.root||loan.size!=reference.blob.size||loan.pages!=reference.blob.pages||loan.index!=index||Some(loan.digest)!=self.next_digest{return semio_framework_value::RetainedWorkOutcome{result:Err(invalid()),work:0}}
  let turn_result=rebuild.step(&VerifiedRasterPage{page},turn,effect);
  if turn_result.result.is_ok()&&rebuild.next_page()!=index{self.next_digest=Some(page.next())}
  turn_result
 }
 pub(crate) fn stage(&mut self,load:FolderArchiveLoadKey,work:&mut RetainedWorkLedger,effect:&mut RetainedAllocationEffect<'_>)->Result<bool,ValueError>{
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
  if let Err((_,entry))=work.vec_push(&mut roots.entries,Entry{reference,image:PagedRasterLease(image)}){roots.rejected=Some(entry.image);return Err(invalid())}
  roots.active=None;self.next_digest=None;self.at+=1;Ok(true)
 }
 pub(crate) fn has_active(&self)->bool{self.roots.active.is_some()}
 pub(crate) fn pending_page(&self)->Option<(RasterReference,u32,[u8;32])>{let active=self.roots.active.as_ref()?;if active.completed(){return None}Some((active.reference(),active.next_page(),self.next_digest?))}
 pub(crate) fn page_done(&self,index:u32)->bool{self.roots.active.as_ref().is_some_and(|active|active.completed()||active.next_page()>index)}
 pub(crate) fn accepts_turn(&self,turn:OriginalSourceTurnIdentity)->bool{turn.issuer()==self.source}
 pub(crate) fn current_authority_matches(&self)->bool{self.read.as_ref().is_some_and(|read|read.commit_authority_matches(self.revision.generation,self.revision.canonical))}
 pub(crate) fn publish_bytes()->usize{size_of::<Roots>()+size_of::<SnapshotRasterRevision>()+size_of::<Option<SnapshotRead<DrawingSnapshot>>>()}
 pub(crate) fn complete(&self)->bool{!self.cancelled&&self.roots.active.is_none()&&self.roots.pending.is_none()&&self.roots.rejected.is_none()&&self.at==self.read.as_ref().expect("held snapshot").get().asset_count()}
 pub(crate) fn cancel(&mut self){self.cancelled=true;if let Some(active)=self.roots.active.as_mut(){active.cancel()}}
 /// 🏁 The caller pays the transfer and retains the returned cache under funded retirement.
 pub(crate) fn publish(mut self,load:FolderArchiveLoadKey,work:&mut RetainedWorkLedger,effect:&RetainedAllocationEffect<'_>)->Result<(SnapshotRead<DrawingSnapshot>,AuthenticatedRasterCache),Self>{
  if load!=self.load||effect.work_source_turn().is_none_or(|turn|turn.issuer()!=self.source)||!self.complete()||!work.copy_bytes(Self::publish_bytes()){return Err(self)}
  let roots=unsafe{ManuallyDrop::take(&mut self.roots)};self.roots=ManuallyDrop::new(Roots{active:None,entries:Vec::new(),pending:None,rejected:None});
  let read=self.read.take().expect("held snapshot");Ok((read,AuthenticatedRasterCache{revision:self.revision,roots:ManuallyDrop::new(roots)}))
 }
 /// 📏️ Quotes the cancelled builder's read and partial-root handoff.
 pub(crate) fn cancel_take_bytes()->usize{size_of::<Roots>()+2*size_of::<Option<SnapshotRead<DrawingSnapshot>>>()+size_of::<Option<semio_framework_value::retirement::controlled::ControlledRetirement<Roots>>>()+size_of::<Option<Self>>()}
 /// ♻️ Returns the exact snapshot read and private partial owners for funded retirement.
 pub(crate) fn into_parts(mut self,work:&mut RetainedWorkLedger)->Result<(SnapshotRead<DrawingSnapshot>,Roots),Self>{
  if !work.copy_bytes(Self::cancel_take_bytes()){return Err(self)}
  if let Some(active)=self.roots.active.as_mut(){active.cancel()}
  let roots=unsafe{ManuallyDrop::take(&mut self.roots)};self.roots=ManuallyDrop::new(Roots{active:None,entries:Vec::new(),pending:None,rejected:None});
  let read=self.read.take().expect("held snapshot");Ok((read,roots))
 }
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
 fn retirement_seed(mut self)->Self::RetirementCursor{let roots=unsafe{ManuallyDrop::take(&mut self.roots)};self.roots=ManuallyDrop::new(Roots{active:None,entries:Vec::new(),pending:None,rejected:None});roots.retirement_seed()}
 fn retirement_birth_bytes(&self)->Option<usize>{self.roots.retirement_birth_bytes()}
 fn controlled_retirement_supported()->bool{true}
}

impl Drop for RasterCacheBuilder{fn drop(&mut self){assert!(std::thread::panicking()||self.read.is_none()&&self.roots.active.is_none(),"snapshot and active raster rebuild require funded return");assert!(std::thread::panicking()||self.roots.entries.is_empty()&&self.roots.entries.capacity()==0&&self.roots.pending.is_none()&&self.roots.rejected.is_none(),"raster cache builder requires funded close");if self.roots.entries.is_empty()&&self.roots.entries.capacity()==0&&self.roots.pending.is_none()&&self.roots.rejected.is_none()&&self.roots.active.is_none(){unsafe{ManuallyDrop::drop(&mut self.roots)}}if self.read.is_none(){unsafe{ManuallyDrop::drop(&mut self.read)}}}}
impl Drop for AuthenticatedRasterCache{fn drop(&mut self){assert!(std::thread::panicking()||self.roots.entries.is_empty()&&self.roots.entries.capacity()==0&&self.roots.pending.is_none()&&self.roots.rejected.is_none(),"raster cache requires funded close");if self.roots.entries.is_empty()&&self.roots.entries.capacity()==0&&self.roots.pending.is_none()&&self.roots.rejected.is_none()&&self.roots.active.is_none(){unsafe{ManuallyDrop::drop(&mut self.roots)}}}}
