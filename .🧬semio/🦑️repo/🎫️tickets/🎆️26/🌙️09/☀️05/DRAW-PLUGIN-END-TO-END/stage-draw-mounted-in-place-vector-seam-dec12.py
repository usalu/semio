from pathlib import Path
import hashlib,zipfile
p=Path('.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/DRAW-PLUGIN-END-TO-END');g=p/'🗑️generated';archive=g/'draw-mounted-funded-vector-seam-dec12.zip';prepare=g/'draw-mounted-single-vector-dec12.rs';tests=p/'mounted-funded-vector-seam-native-dec12.rs'
assert hashlib.sha256(archive.read_bytes()).hexdigest()=='bf6619bdc5cbacbc406f435117d5a1ac125b5e998d79ff0da4c9d1121e54ee28'
assert hashlib.sha256(prepare.read_bytes()).hexdigest()=='cb23135b860cac8ed6db56b4465a36c8623ddc7b11ef3952db7de6f656a8dd04'
with zipfile.ZipFile(archive) as z:files={n:z.read(n) for n in z.namelist()}
a=next(n for n in files if n.endswith('🎬️scene/📋️prepare/🦀️.rs'));m=next(n for n in files if n.endswith('🎬️scene/🧵️mounted/🦀️.rs'));t=next(n for n in files if n.endswith('🎬️scene/🧵️mounted/🧪️tests/🔬️unit/🦀️.rs'))
s=prepare.read_text();start=s.index("impl<'a> DocumentVectorWorker<'a>");at=s.index(' pub fn advance(&mut self,budget:usize,work:&mut RetainedWorkLedger',start)
wrappers=""" pub fn retirement_started(&self)->bool{self.state.is_some()}
 pub fn document(&self)->Option<&DrawingSnapshot>{self.job.document()}
 pub fn snapshot_lease_issuer(&self)->Option<usize>{self.job.snapshot_lease_issuer()}
 pub fn restrict(&mut self,roots:&[usize])->Result<(),DocumentSceneError>{self.job.restrict(roots)}
 pub fn result(&mut self)->Result<DocumentScenePlan,DocumentSceneError>{self.job.result()}
 pub fn last_turn_work(&self)->u64{self.job.last_turn_work()}
 pub fn advance_original(&mut self,cx:&mut StepContext<'_>)->Result<DocumentVectorProgress,OriginalWorkFailure<DocumentSceneError>>{self.job.advance_original(cx)}
 pub fn advance_original_with_rasters(&mut self,lookup:&dyn SnapshotRasterLookup,revision:SnapshotRasterRevision,cx:&mut StepContext<'_>)->Result<DocumentVectorProgress,OriginalWorkFailure<DocumentSceneError>>{self.job.advance_original_with_rasters(lookup,revision,cx)}
 pub fn snapshot_hydration_take_bytes()->usize{DocumentVectorJob::snapshot_hydration_take_bytes()}
 pub fn snapshot_hydration_return_bytes()->usize{DocumentVectorJob::snapshot_hydration_return_bytes()}
 pub fn take_snapshot_for_hydration(&mut self,grant:semio_framework_value::RetainedCloneGrant)->Result<Option<(store::os_store::snapshot_read::SnapshotRead<DrawingSnapshot>,semio_framework_value::RetainedCloneProgress)>,DocumentSceneError>{self.job.take_snapshot_for_hydration(grant)}
 pub fn return_snapshot_from_hydration(&mut self,read:&mut Option<store::os_store::snapshot_read::SnapshotRead<DrawingSnapshot>>,grant:semio_framework_value::RetainedCloneGrant)->Result<Option<semio_framework_value::RetainedCloneProgress>,DocumentSceneError>{self.job.return_snapshot_from_hydration(read,grant)}
"""
s=s[:at]+wrappers+s[at:];files[a]=s.encode();s=files[m].decode()
def one(old,new):
 global s
 assert s.count(old)==1,(old[:90],s.count(old))
 s=s.replace(old,new,1)
one('DocumentVectorJob, DocumentVectorRetirement, DocumentSceneLimits','DocumentVectorWorker, DocumentSceneLimits')
one("producer:Option<DocumentVectorJob<'static>>","producer:Option<DocumentVectorWorker<'static>>")
one("paint_cleanup:Option<ScenePaintRetirement>,cleanup:Option<DocumentVectorRetirement<'static>>,returned:","paint_cleanup:Option<ScenePaintRetirement>,returned:")
one('producer:Some(DocumentVectorJob::from_snapshot_read(read,limits(),algorithms()))','producer:Some(DocumentVectorWorker::from_snapshot_read(read,limits(),algorithms()))')
one('paint_cleanup:None,cleanup:None,returned:None','paint_cleanup:None,returned:None')
s=s.replace('DocumentVectorJob::snapshot_hydration_', 'DocumentVectorWorker::snapshot_hydration_')
one('||self.cleanup.is_some()||self.returned.is_some()','||self.returned.is_some()')
old='''  }else if self.retire_producer{
   let poll=DocumentVectorJob::transfer_retirement(&mut self.producer,&mut self.cleanup,&mut self.retirement_output,effect);let step=plugin_settle_poll(poll)?;if self.producer.is_none(){self.retire_producer=false;}return Ok(RetainedCloneStep::Progress(step.progress()));
  }else if let Some(read)=self.cleanup.as_mut().and_then(DocumentVectorRetirement::release_snapshot_read){'''
new='''  }else if self.retire_producer&&self.producer.as_ref().is_some_and(|job|!job.retirement_started()){
   let turn=self.producer.as_mut().unwrap().begin_retirement(&mut self.retirement_output,effect);return Ok(RetainedCloneStep::Progress(turn.result?.unwrap_or_default()));
  }else if let Some(read)=self.producer.as_mut().filter(|_|self.retire_producer).and_then(DocumentVectorWorker::release_snapshot_read){'''
one(old,new)
old='''  }else if let Some(child)=&mut self.cleanup{
   if !child.private_is_empty(){return plugin_settle_poll(child.close_step(body,effect));}
   plugin_pay_unit(effect)?;
   self.cleanup=None;'''
new='''  }else if self.retire_producer{
   let child=self.producer.as_mut().ok_or_else(||ValueError::invariant("drawing.geometry.owner-missing"))?;if !child.terminal_is_empty(){return plugin_settle_poll(child.close_step(body,effect));}
   let bytes=std::mem::size_of::<Option<DocumentVectorWorker<'static>>>();if grant.maximum_copy_bytes<bytes||effect.remaining_work_units()?<1{return Ok(RetainedCloneStep::Progress(Default::default()));}plugin_pay_unit(effect)?;self.producer=None;self.retire_producer=false;return Ok(if self.cleanup_pending(){RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})}else{RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})});'''
one(old,new)
one('if self.retire_producer{let d=DocumentVectorJob::retirement_transfer_demand();return Ok([d.copy_bytes,d.capacity_bytes,d.release_bytes,d.depth]);}','if self.retire_producer&&self.producer.as_ref().is_some_and(|job|!job.retirement_started()){let d=DocumentVectorWorker::retirement_demand();return Ok([d.copy_bytes,d.capacity_bytes,d.release_bytes,d.depth]);}')
one('if self.cleanup.as_ref().is_some_and(DocumentVectorRetirement::source_pending){return Ok([0,0,0,1]);}','if self.retire_producer&&self.producer.as_ref().is_some_and(DocumentVectorWorker::source_pending){return Ok([0,0,0,1]);}')
one('child!(&self.cleanup);','if self.retire_producer{let child=self.producer.as_ref().ok_or_else(||ValueError::invariant("drawing.geometry.owner-missing"))?;if !child.terminal_is_empty(){let d=child.next_demand(body)?;return Ok([d.copy_bytes,d.capacity_bytes,d.release_bytes,d.depth]);}return Ok([std::mem::size_of::<Option<DocumentVectorWorker<\'static>>>(),0,0,1]);}')
one('&&self.cleanup.is_none()&&self.returned.is_none()','&&self.returned.is_none()')
files[m]=s.encode()
s=tests.read_text()
s=s.replace('DocumentVectorJob::retirement_transfer_demand()','DocumentVectorWorker::retirement_demand()')
s=s.replace('&&state.cleanup.is_none()','')
s=s.replace('!state.retire_producer&&state.producer.is_none()&&state.cleanup.is_some()','state.retire_producer&&state.producer.as_ref().is_some_and(DocumentVectorWorker::retirement_started)')
s=s.replace('state.cleanup.as_ref().unwrap().snapshot_authority_matches','state.producer.as_ref().unwrap().snapshot_authority_matches')
s=s.replace('semio_s_artifact_draw_drawing_scene::preparation::testkit::vector_retirement_source_address(state.cleanup.as_ref().unwrap())','state.producer.as_ref().unwrap().document().map(|d|d as *const DrawingSnapshot)')
fixture=files[t].decode()
for old,new in [
 ('state.producer.is_none()&&state.cleanup.is_some()','state.producer.is_some()&&state.retire_producer'),
 ('state.cleanup.is_none()','!state.retire_producer'),
 ('state.cleanup.is_some()','state.retire_producer'),
 ('state.cleanup.as_ref().is_some_and(|cleanup|!cleanup.private_is_empty())','state.retire_producer&&state.producer.as_ref().is_some_and(|cleanup|cleanup.retirement_started()&&!cleanup.private_is_empty())'),
 ('state.cleanup.as_ref().is_some_and(DocumentVectorRetirement::source_pending)','state.retire_producer&&state.producer.as_ref().is_some_and(DocumentVectorWorker::source_pending)'),
]:
 assert fixture.count(old)==1,(old,fixture.count(old));fixture=fixture.replace(old,new)
files[t]=fixture.encode()+s.encode();dest=g/'draw-mounted-in-place-vector-seam-v2-native-dec12.zip' 
with zipfile.ZipFile(dest,'x',zipfile.ZIP_DEFLATED) as z:
 for name,data in files.items():z.writestr(name,data)
print('prepare',hashlib.sha256(files[a]).hexdigest(),'mounted',hashlib.sha256(files[m]).hexdigest(),'archive',hashlib.sha256(dest.read_bytes()).hexdigest())
