"""📐️ Stage the funded Raster PNG to URI transfer against the captured bridge."""
from pathlib import Path
import hashlib
import json
import zipfile

ticket=Path(__file__).resolve().parent
generated=ticket/'🗑️generated'
input_archive=generated/'draw-png-resumable-raster-dec12.zip'
target=generated/'draw-png-resumable-handoff-dec12.zip'
path='🧰️framework/🔨️modules/🔲️pixels/📷️png/✍️encode/🎟️bridge/📄️paged.rs'
encoder='🧰️framework/🔨️modules/🔲️pixels/📷️png/✍️encode/🎟️work/📄️paged.rs'
bridge_base='8f9e608672ec937a03603fe74bf1a3710e2f40ebb449ed2c6460ef8fbf35f694'
def digest(data):
    return hashlib.sha256(data).hexdigest()

with zipfile.ZipFile(input_archive) as source:
    manifest=json.loads(source.read('stage.json'))
    contents={name:source.read('tree/'+name) for name in manifest['bases']}
with zipfile.ZipFile(generated/'png-uri-caller-coordinator-dec12.zip') as archive:
    evidence=json.loads(archive.read('manifest.json'))
    current=evidence['entries'].get(path,{})
    for row in sorted(evidence['matches'],key=lambda item:item['hlc']):
        if row['path']==path:
            current=row
    assert current['sha256']==bridge_base
    body=archive.read('peer/'+bridge_base)
assert digest(body)==bridge_base
text=body.decode()
a=text.index(' pub fn demands(')
b=text.index(' pub fn take_output(',a)
text=text[:a]+''' /// 📏️ Quotes the next encoder, page transfer or URI worker construction.
 pub fn demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
     if !(1..=32768).contains(&body) || self.closing || self.failed {
         return Err(fault("png.paged-raster-uri-inactive"));
     }
     if let Some(uri) = &self.uri { return uri.demands(body); }
     if self.pending.is_some() {
         return Ok(RetirementDemand {
             copy_bytes: size_of::<Option<Bytes>>() + size_of::<Option<PagedPngUriWork>>(),
             depth: 1, ..Default::default()
         });
     }
     let png = self.png.as_ref().ok_or_else(|| fault("png.paged-raster-uri-source-missing"))?;
     if png.output_ready() {
         Ok(RetirementDemand {
             copy_bytes: size_of::<Option<Bytes>>() + size_of::<Bytes>(),
             depth: 1, ..Default::default()
         })
     } else {
         png.demands(body)
     }
 }

 /// ▶️ Advances the original encoder, followed by two independently funded owner transfers.
 pub fn advance(&mut self, body: usize, effect: &mut RetainedAllocationEffect<'_>)
     -> Result<RetainedCloneStep, ValueError>
 {
     let demand = self.demands(body)?;
     if let Some(uri) = &mut self.uri { return uri.advance(body, effect); }
     if self.pending.is_some() {
         if !admit(effect, demand)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
         let source = self.pending.take().expect("pending original PNG");
         let progress = RetainedCloneProgress {
             copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default()
         };
         return match PagedPngUriWork::new(source, self.maximum_uri_bytes) {
             Ok(uri) => {
                 self.uri = Some(uri);
                 Ok(RetainedCloneStep::Progress(progress))
             }
             Err((error, source)) => {
                 *self.pending = Some(source);
                 self.failed = true;
                 Err(error.with_retained_progress(progress))
             }
         };
     }
     let png = self.png.as_mut().expect("selected raster encoder");
     if !png.output_ready() { return png.advance(body, effect); }
     if !admit(effect, demand)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
     match png.take_output(effect.grant()).result {
         Ok(Some((bytes, mut progress))) => {
             *self.pending = Some(bytes);
             progress.copied_bytes += size_of::<Option<Bytes>>();
             Ok(RetainedCloneStep::Progress(progress))
         }
         Ok(None) => Err(fault("png.paged-raster-uri-transfer-refused")),
         Err(error) => {
             self.failed = true;
             Err(error)
         }
     }
 }
'''+text[b:]
hook='fn continuing('
assert text.count(hook)==1
text=text.replace(hook,'''fn admit(effect: &mut RetainedAllocationEffect<'_>, demand: RetirementDemand) -> Result<bool, ValueError> {
    let grant = effect.grant();
    if grant.maximum_items == 0 || grant.maximum_copy_bytes < demand.copy_bytes
        || grant.maximum_depth < demand.depth || effect.remaining_work_units()? < 1 {
        return Ok(false);
    }
    if !effect.performed(1)? {
        return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "PNG URI handoff exceeded Work"));
    }
    Ok(true)
}
'''+hook,1)
contents[path]=text.encode()
manifest['bases'][path]=bridge_base
work=contents[encoder].decode()
work=work.replace(',taken:bool}', '}').replace(',taken:false}', '}')
work=work.replace('d.source.byte_read_close_demand(&self.source_read).is_none())&&!self.closing&&!self.failed&&!self.taken',
    'd.output.len()==self.encoded&&d.source.byte_read_close_demand(&self.source_read).is_none())&&!self.closing&&!self.failed')
work=work.replace('||self.failed||self.taken||self.output_ready()', '||self.failed||self.output_ready()')
work=work.replace(';self.taken=true;RetainedWorkOutcome', ';RetainedWorkOutcome')
assert 'taken' not in work
contents[encoder]=work.encode()
manifest.update(id='draw-png-resumable-handoff-dec12',title='Fund Raster PNG Source and URI Handoff')
with zipfile.ZipFile(target,'x',zipfile.ZIP_DEFLATED) as stage:
    for name,payload in contents.items():
        stage.writestr('tree/'+name,payload)
    stage.writestr('stage.json',json.dumps(manifest,ensure_ascii=False))
with zipfile.ZipFile(target) as stage:
    assert stage.testzip() is None
print(digest(target.read_bytes()))
