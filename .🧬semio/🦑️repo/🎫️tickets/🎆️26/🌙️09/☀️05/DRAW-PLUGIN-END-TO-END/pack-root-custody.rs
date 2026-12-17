//! 🔒️ Holds a provisional root index behind one immutable verified Pack replay.
use crate::archive_root_index::{Root,RootIndex};
use semio_framework_pack_record_retained::{BoundPackDocument,RetainedValueToken};
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneProgress,RetainedWorkOutcome,ValueError};
use semio_framework_replication_codec::PackLimits;
use semio_framework_pack_error::PackRefusal;
use std::mem::size_of;
pub struct PackRootCustody<'a>{pack:BoundPackDocument<'a>,roots:Option<RootIndex>}
impl<'a>PackRootCustody<'a>{
 /// 🌱️ Binds the immutable source and exact expected schema before accepting roots.
 pub fn new(source:&'a[u8],schema:[u8;32],limits:PackLimits,maximum:usize,effect:&mut RetainedAllocationEffect<'_>)->Result<Self,PackRefusal>{Ok(Self{pack:BoundPackDocument::new(source,schema,limits,maximum,effect)?,roots:Some(RootIndex::default())})}
 /// ▶️ Advances the source only after the previous pending root is indexed.
 pub fn next(&mut self,maximum:usize,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedValueToken>,PackRefusal>{if self.roots.as_ref().is_none_or(|roots|roots.is_pending()||roots.is_sealed()){return RetainedWorkOutcome{result:Err(PackRefusal::from(ValueError::invariant("Pack root index is not ready"))),work:0}}self.pack.one(maximum,effect)}
 pub fn index_pending(&self)->bool{self.roots.as_ref().is_some_and(RootIndex::is_pending)}
 pub fn pack(&self)->&BoundPackDocument<'a>{&self.pack}
 /// 📥️ Stages one codec-observed root for bounded deduplication.
 pub fn begin_root(&mut self,root:Root,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneProgress,ValueError>{if self.pack.is_complete(){return Err(ValueError::invariant("Pack root added after completion"))}self.roots.as_mut().ok_or_else(||ValueError::invariant("Pack root custody moved"))?.begin(root,effect)}
 pub fn index_step(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneProgress,ValueError>{self.roots.as_mut().ok_or_else(||ValueError::invariant("Pack root custody moved"))?.step(effect).map(|(progress,_)|progress)}
 /// 🔐️ Seals only after the bound Pack is fully verified and replayed.
 pub fn seal(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneProgress,ValueError>{if !self.pack.is_complete(){return Err(ValueError::invariant("Pack roots cannot seal before verified completion"))}self.roots.as_mut().ok_or_else(||ValueError::invariant("Pack root custody moved"))?.seal(effect)}
 /// 🪪️ A roster is visible only while its exact bound Pack remains complete and held.
 pub fn roots(&self)->Option<&RootIndex>{self.pack.is_complete().then(||self.roots.as_ref()).flatten().filter(|roots|roots.is_sealed())}
 /// ♻️ Returns the index only for controlled retirement, including cancellation.
 pub fn return_for_retirement(&mut self,destination:&mut Option<RootIndex>,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneProgress,ValueError>{if destination.is_some(){return Err(ValueError::invariant("Pack root retirement slot occupied"))}let grant=effect.grant();let bytes=2*size_of::<Option<RootIndex>>();if self.roots.is_none(){return Ok(Default::default())}if grant.maximum_items==0||grant.maximum_depth==0||grant.maximum_copy_bytes<bytes||!effect.performed(1)?{return Ok(Default::default())}*destination=self.roots.take();Ok(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})}
 pub fn close_pack_step(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<semio_framework_value::retained_clone::RetainedCloneStep,PackRefusal>{self.pack.close_step(effect)}
 pub fn terminal_is_empty(&self)->bool{self.roots.is_none()&&self.pack.terminal_is_empty()}
}

impl Drop for PackRootCustody<'_>{fn drop(&mut self){assert!(std::thread::panicking()||self.terminal_is_empty(),"Pack root custody must be returned and closed")}}
