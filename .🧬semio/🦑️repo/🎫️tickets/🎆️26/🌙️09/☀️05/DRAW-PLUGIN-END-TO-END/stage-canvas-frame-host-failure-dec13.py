from pathlib import Path
from hashlib import sha256
from zipfile import ZipFile, ZipInfo, ZIP_DEFLATED
import json

ticket=Path(__file__).resolve().parent
out=ticket/'🗑️generated'
parent=out/'wgpu-mounted-canvas-private-painter-candidate-dec13.zip'
assert sha256(parent.read_bytes()).hexdigest()=='faf63439c212c7946f84cbb44ecfe0c0f3c484fa8bab06eb3ab01216ede7957a'
with ZipFile(parent) as z:
    manifest=json.loads(z.read('stage.json'))
    host_name=next(n for n in z.namelist() if n.endswith('🖱️scene-interaction/🦀️.rs'))
    consumer_name=next(n for n in z.namelist() if n.endswith('📄️retained-document-consumer/🦀️.rs'))
    old={n.removeprefix('tree/'):z.read(n).decode() for n in (host_name,consumer_name)}
host_path=host_name.removeprefix('tree/')
consumer_path=consumer_name.removeprefix('tree/')
host=old[host_path]
consumer=old[consumer_path]
def change(source,before,after):
    assert source.count(before)==1,(before,source.count(before))
    return source.replace(before,after,1)
host=change(host,"    pub original_step: &'ctx mut semio_framework_job::StepContext<'job>,", "    pub original_step: &'ctx mut semio_framework_job::StepContext<'job>,\n    pub producer_failure: Option<&'ctx mut Option<semio_framework_job::OriginalTurnFailure>>,\n    pub managed_enabled: bool,")
host=change(host,"    slot: &semio_ui_wgpu_hosting::scene_slots::SceneSlot<'_>,\n    output: &mut semio_ui_wgpu_hosting::scene_slots::SceneFrameOutput,", "    slot: &semio_ui_wgpu_hosting::scene_slots::SceneSlot<'_>,\n    failure: Option<&mut Option<semio_framework_job::OriginalTurnFailure>>,\n    managed_enabled: bool,\n    output: &mut semio_ui_wgpu_hosting::scene_slots::SceneFrameOutput,")
host=change(host,'    if cx.should_yield() { return Some(ScenePaintStep::Pending); }','    if !managed_enabled { return Some(ScenePaintStep::Pending) }\n    let Some(failure) = failure else { return Some(ScenePaintStep::Pending) };\n    if failure.is_some() { return Some(ScenePaintStep::Fault) }\n    if cx.should_yield() { return Some(ScenePaintStep::Pending); }')
host=change(host,'        Err(_) => return Some(ScenePaintStep::Fault),','        Err(error) => { *failure = Some(error); return Some(ScenePaintStep::Fault); },')
host=change(host,'prepare_mounted_scene_slot(self.producer, slot, output, cursor,','prepare_mounted_scene_slot(self.producer, slot, self.producer_failure.as_deref_mut(), self.managed_enabled, output, cursor,')
consumer=change(consumer,'                    producer: &mut cursor.producer,\n                    original_step:', '                    producer: &mut cursor.producer,\n                    #[cfg(not(target_arch="wasm32"))]\n                    producer_failure: Some(cursor.native_decoder.producer_failure_slot_mut()),\n                    #[cfg(target_arch="wasm32")]\n                    producer_failure: None,\n                    managed_enabled: false,\n                    original_step:')
marker='/// 🧮 Divides one turn between the retained frame and its original producer.'
assert consumer.count(marker)==1
consumer=consumer[:consumer.index(marker)]+(ticket/'canvas-frame-producer-partition-dec13.rs').read_text()
new={host_path:host,consumer_path:consumer}
stage={'version':1,'id':'wgpu-canvas-frame-host-partition-dec13','lane':'agent','parent':{'name':parent.name,'sha256':sha256(parent.read_bytes()).hexdigest()},'bases':{p:manifest['bases'][p] for p in new},'dependencies':{p:sha256(old[p].encode()).hexdigest() for p in new},'requires':['managed producer remains pending until same-source partitioned paint supplies disjoint credits','cancellation must recover any active original decoder action before its owner is closed']}
dest=out/(stage['id']+'.zip')
with ZipFile(dest,'w') as z:
    for key,value in sorted({'stage.json':json.dumps(stage,ensure_ascii=False,sort_keys=True).encode(),**{'tree/'+p:s.encode() for p,s in new.items()}}.items()):
        z.writestr(ZipInfo(key),value,compress_type=ZIP_DEFLATED)
print('stage',sha256(dest.read_bytes()).hexdigest())
