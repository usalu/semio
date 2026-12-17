"""📦️ Stage bounded multi-byte turns for the authoritative PNG raster encoder."""
from pathlib import Path
import hashlib
import json
import zipfile

ticket=Path(__file__).resolve().parent
generated=ticket/'🗑️generated'
input_archive=generated/'draw-png-source-and-output-coordinator-dec12.zip'
output_archive=generated/'draw-png-batched-encoder-coordinator-dec12.zip'
with zipfile.ZipFile(input_archive) as source:
    manifest=json.loads(source.read('stage.json'))
    contents={name:source.read('tree/'+name) for name in manifest['bases']}
path='🧰️framework/🔨️modules/🔲️pixels/📷️png/✍️encode/🎟️work/📄️paged.rs'
digest='a2014f289897cf3873cd4a5ccd15de7eaa06b58dc9d671a193487eda86900f4b'
with zipfile.ZipFile(generated/'png-production-closure-bases.zip') as archive:
    evidence=json.loads(archive.read('manifest.json'))
    latest=max((item for item in evidence['matches'] if item['path']==path),key=lambda item:item['hlc'],default=evidence['entries'][path])
    assert latest['sha256']==digest
    data=archive.read('peer/'+digest)
assert hashlib.sha256(data).hexdigest()==digest
original=' pub fn advance(&mut self,body:usize,effect:&mut RetainedAllocationEffect<\'_>)->Result<RetainedCloneStep,ValueError>{let result=self.advance_inner(body,effect);if result.is_err(){self.failed=true}result}'
replacement=''' /// ▶️ Advances funded PNG octets until a caller currency or the page-sized turn is exhausted.
 pub fn advance(
     &mut self,
     body: usize,
     effect: &mut RetainedAllocationEffect<'_>,
 ) -> Result<RetainedCloneStep, ValueError> {
     let result = self.advance_batched(body, effect);
     if result.is_err() { self.failed = true; }
     result
 }

 fn advance_batched(
     &mut self,
     body: usize,
     effect: &mut RetainedAllocationEffect<'_>,
 ) -> Result<RetainedCloneStep, ValueError> {
     self.demands(body)?;
     let grant = effect.grant();
     let mut total = RetainedCloneProgress::default();
     for _ in 0..body.min(4096) {
         if self.output_ready() || effect.actual().is_some() || effect.remaining_work_units()? == 0 {
             break;
         }
         let remaining = RetainedCloneGrant {
             maximum_items: grant.maximum_items - total.copied_items,
             maximum_copy_bytes: grant.maximum_copy_bytes - total.copied_bytes,
             maximum_capacity_bytes: grant.maximum_capacity_bytes - total.retained_capacity_bytes,
             maximum_release_bytes: grant.maximum_release_bytes - total.released_bytes,
             maximum_depth: grant.maximum_depth,
         };
         if remaining.maximum_items == 0 { break; }
         let step = self.advance_inner(body, &mut effect.nested(remaining)).map_err(|error| {
             let progress = total.saturating_add(error.retained_progress());
             error.with_retained_progress(progress)
         })?;
         let progress = step.progress();
         if progress == RetainedCloneProgress::default() { break; }
         total = total.checked_add(progress)?;
     }
     Ok(if self.output_ready() {
         RetainedCloneStep::Complete(total)
     } else {
         RetainedCloneStep::Progress(total)
     })
 }
'''
assert data.decode().count(original)==1
contents[path]=data.decode().replace(original,replacement,1).encode()
manifest['bases'][path]=digest
manifest.update(id='draw-png-batched-encoder-coordinator-dec12',title='Batch Funded PNG Raster Encoding')
with zipfile.ZipFile(output_archive,'x',zipfile.ZIP_DEFLATED) as stage:
    for name,payload in contents.items():
        stage.writestr('tree/'+name,payload)
    stage.writestr('stage.json',json.dumps(manifest,ensure_ascii=False))
with zipfile.ZipFile(output_archive) as stage:
    assert stage.testzip() is None
print(hashlib.sha256(output_archive.read_bytes()).hexdigest())
