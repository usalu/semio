from pathlib import Path
from hashlib import sha256
from zipfile import ZipFile, ZipInfo, ZIP_DEFLATED
import json

ticket=Path(__file__).resolve().parent;out=ticket/'🗑️generated';parent=out/'wgpu-mounted-canvas-camera-painter-contract-dec13.zip'
assert sha256(parent.read_bytes()).hexdigest()=='9eb0595f79a2d4d1c7a54eb405408132330b3cccd017f4617448e48b76f2d895'
with ZipFile(parent) as z:
    manifest=json.loads(z.read('stage.json'))
    def pick(suffix):
        name=next(n for n in z.namelist() if n.endswith(suffix));return Path(name.removeprefix('tree/')),z.read(name).decode()
    consumer,old_consumer=pick('📄️retained-document-consumer/🦀️.rs');host,old_host=pick('🖱️scene-interaction/🦀️.rs')
candidate={consumer:old_consumer,host:old_host}
def change(p,old,new):
    assert candidate[p].count(old)==1,(p,old,candidate[p].count(old));candidate[p]=candidate[p].replace(old,new,1)
change(consumer,'                let candidate_document_generation = engine.candidate_tree_revision(window_id);','                let candidate_document_generation = engine.candidate_tree_revision(window_id);\n                let candidate_window_generation = engine.candidate_surface_generation(window_id);')
change(consumer,'                    candidate_document_generation,\n                    producer:', '                    candidate_document_generation,\n                    candidate_window_generation,\n                    producer:')
change(host,'    pub candidate_document_generation: Option<u64>,\n    pub window_generation: u64,','    pub candidate_document_generation: Option<u64>,\n    pub candidate_window_generation: Option<u64>,\n    pub window_generation: u64,')
change(host,'    window_generation: u64,\n    candidate_document_generation: Option<u64>,\n    cx: &mut semio_framework_job::StepContext', '    candidate_window_generation: Option<u64>,\n    candidate_document_generation: Option<u64>,\n    cx: &mut semio_framework_job::StepContext')
change(host,'    let producer = producer.as_deref_mut()?;\n    match producer.scope(slot, window_id, window_generation) {','    let producer = producer.as_deref_mut()?;\n    let Some(window_generation) = candidate_window_generation else { return Some(ScenePaintStep::Fault) };\n    match producer.scope(slot, window_id, window_generation) {')
change(host,'prepare_mounted_scene_slot(self.producer, slot, output, cursor, self.window_id, self.window_generation, self.candidate_document_generation, self.original_step)', 'prepare_mounted_scene_slot(self.producer, slot, output, cursor, self.window_id, self.candidate_window_generation, self.candidate_document_generation, self.original_step)')
change(host,'        let Some(effects) = output.get_mut::<CanvasMountedFrameEffects>() else { return ScenePaintStep::Fault; };\n        let painted = match cursor.bind(slot.node)', '        let Some(effects) = output.get_mut::<CanvasMountedFrameEffects>() else { return ScenePaintStep::Fault; };\n        let Some(candidate_window_generation) = self.candidate_window_generation else { return ScenePaintStep::Fault; };\n        let painted = match cursor.bind(slot.node)')
change(host,'effects.paint_slot(self.window_id, self.window_generation, slot, cursor, &mut ctx, grant, progress)','effects.paint_slot(self.window_id, candidate_window_generation, slot, cursor, &mut ctx, grant, progress)')
stage={'version':1,'id':'wgpu-canvas-candidate-window-generation-dec13','lane':'agent','parent':{'name':parent.name,'sha256':sha256(parent.read_bytes()).hexdigest()},'bases':{str(p):manifest['bases'][str(p)] for p in candidate},'dependencies':{str(p):sha256(old.encode()).hexdigest() for p,old in [(consumer,old_consumer),(host,old_host)]},'requires':['linked mounted owner and candidate revision invariant']}
dest=out/(stage['id']+'.zip')
with ZipFile(dest,'w') as z:
    for key,value in sorted({'stage.json':json.dumps(stage,ensure_ascii=False,sort_keys=True).encode(),**{'tree/'+str(p):text.encode() for p,text in candidate.items()}}.items()):z.writestr(ZipInfo(key),value,compress_type=ZIP_DEFLATED)
print('stage',sha256(dest.read_bytes()).hexdigest())
