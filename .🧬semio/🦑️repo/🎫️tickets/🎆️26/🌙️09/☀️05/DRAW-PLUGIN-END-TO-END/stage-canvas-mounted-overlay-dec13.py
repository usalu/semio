from pathlib import Path
from hashlib import sha256
from zipfile import ZipFile, ZipInfo, ZIP_DEFLATED
import json

ticket=Path(__file__).resolve().parent
out=ticket/'🗑️generated'
parent=out/'wgpu-mounted-canvas-receipt-witness-candidate-dec13.zip'
assert sha256(parent.read_bytes()).hexdigest()=='fdaa9f55b742d32de15fe6ec7362d0c8e1c374bafcf9fed18305db02dde332e4'
with ZipFile(parent) as z:
    manifest=json.loads(z.read('stage.json'))
    endings=('📄️retained-document-consumer/🦀️.rs','🖱️scene-interaction/🦀️.rs','🖱️scene-interaction/🏗️producer/🦀️.rs','🔷️shape-fills-and-render/🦀️.rs')
    names=[next(n for n in z.namelist() if n.endswith(e)) for e in endings]
    old={n.removeprefix('tree/'):z.read(n).decode() for n in names}
consumer_path,host_path,producer_path,painter_path=[n.removeprefix('tree/') for n in names]
consumer,host,producer,painter=(old[p] for p in (consumer_path,host_path,producer_path,painter_path))
def change(source,a,b):
    assert source.count(a)==1,(a,source.count(a))
    return source.replace(a,b,1)
consumer=change(consumer,'candidate_document_generation: u64, cx: &mut semio_framework_job::StepContext', 'candidate_document_generation: u64, overlay_routed: bool, cx: &mut semio_framework_job::StepContext')
host=change(host,'''    candidate_document_generation: Option<u64>,
    cx: &mut semio_framework_job::StepContext<'_>,''','''    candidate_document_generation: Option<u64>,
    overlay_routed: bool,
    cx: &mut semio_framework_job::StepContext<'_>,''')
host=change(host,'producer.prepare_original_step(slot, output, window_id, window_generation, candidate_document_generation, cx)','producer.prepare_original_step(slot, output, window_id, window_generation, candidate_document_generation, overlay_routed, cx)')
host=change(host,'self.candidate_window_generation, self.candidate_document_generation, self.original_step)', 'self.candidate_window_generation, self.candidate_document_generation, draw.overlay_routed(), self.original_step)')
host=change(host,'if !painter.matches_frame(self.bounds, self.update.viewport) {','if !painter.matches_frame(self.bounds, self.update.viewport) || !painter.matches_overlay_route(ctx.draw.overlay_routed()) {')
producer=change(producer,'    limits:CanvasMountedProducerLimits,\n    phase:', '    limits:CanvasMountedProducerLimits,\n    overlay_route:Option<bool>,\n    phase:')
producer=change(producer,'            limits,phase:Phase::Source,','            limits,overlay_route:None,phase:Phase::Source,')
producer=change(producer,'''        window_generation:u64,candidate_document_generation:u64,cx:&mut StepContext<'_>
    )->Result<UiDocumentProducerStep,OriginalTurnFailure>{
        if !self.claim_matches(slot,window_generation,candidate_document_generation) {return Ok(UiDocumentProducerStep::Stale);}''','''        window_generation:u64,candidate_document_generation:u64,overlay_routed:bool,cx:&mut StepContext<'_>
    )->Result<UiDocumentProducerStep,OriginalTurnFailure>{
        if !self.claim_matches(slot,window_generation,candidate_document_generation) {return Ok(UiDocumentProducerStep::Stale);}
        if let Some(route)=self.overlay_route {
            if route!=overlay_routed{return Ok(UiDocumentProducerStep::Stale)}
        }else{
            let bytes=size_of::<Option<bool>>()+size_of::<bool>();
            if !cx.charge_retained_item(bytes,0,0)?{return Ok(UiDocumentProducerStep::Pending)}
            self.overlay_route=Some(overlay_routed);
            self.limits.painter.overlay=overlay_routed;
            self.note(true)?;
            return Ok(UiDocumentProducerStep::Pending)
        }''')
painter=change(painter,'''    /// 📦 Takes prevalidated, privately owned inputs and an already computed viewport.''','''    /// 🧭 Checks the overlay route captured before this painter was assembled.
    pub fn matches_overlay_route(&self,overlay_routed:bool)->bool{self.overlay==overlay_routed}

    /// 📦 Takes prevalidated, privately owned inputs and an already computed viewport.''')
new={consumer_path:consumer,host_path:host,producer_path:producer,painter_path:painter}
stage={'version':1,'id':'wgpu-canvas-mounted-overlay-dec13','lane':'agent','parent':{'name':parent.name,'sha256':sha256(parent.read_bytes()).hexdigest()},'bases':{p:manifest['bases'][p] for p in new},'dependencies':{p:sha256(old[p].encode()).hexdigest() for p in new},'requires':['visual facts child derives checkerboard and empty from the paid scope pass','managed activation remains gated until source certificate and full runner']}
dest=out/(stage['id']+'.zip')
with ZipFile(dest,'w') as z:
    for key,value in sorted({'stage.json':json.dumps(stage,ensure_ascii=False,sort_keys=True).encode(),**{'tree/'+p:s.encode() for p,s in new.items()}}.items()):z.writestr(ZipInfo(key),value,compress_type=ZIP_DEFLATED)
print('stage',sha256(dest.read_bytes()).hexdigest())
