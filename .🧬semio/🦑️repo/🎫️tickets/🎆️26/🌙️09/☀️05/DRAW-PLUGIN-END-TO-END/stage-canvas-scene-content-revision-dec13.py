"""🪪 Stage a scene-content revision on the actual retained mutation and slot paths."""
from pathlib import Path
from hashlib import sha256
from zipfile import ZipFile,ZipInfo,ZIP_DEFLATED
import json

ticket=Path(__file__).resolve().parent;generated=ticket/'🗑️generated';parent=generated/'wgpu-mounted-canvas-stable-preparation-dec13.zip'
assert sha256(parent.read_bytes()).hexdigest()=='897e09b45e9dfec104a5a2913e3b99e14eb06f092f364dd32e9a279c3743065b'
node=Path('🧰️framework/🔨️modules/🖱️ui/🌳️retained/🌳️tree/🍃️nodes/🧩️node-model/🦀️.rs')
reconcile=Path('🧰️framework/🔨️modules/🖱️ui/🌳️retained/🌳️tree/🔀️reconcile/🌳️ui-tree-reconcile/🦀️.rs')
resource=Path('🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/⚙️engine/🪟️surfaces/🚚️resource/🦀️.rs')
sync=Path('🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/🖌️paint/🔄️interactive-state-sync/🦀️.rs')
with ZipFile(parent) as z:
    manifest=json.loads(z.read('stage.json'));slotname=next(n for n in z.namelist() if n.endswith('📨️scene_slots/🦀️.rs'));slot=Path(slotname.removeprefix('tree/'));slot_old=z.read(slotname).decode()
base={p:p.read_text() for p in (node,reconcile,resource,sync)};base[slot]=slot_old
def replace(s,a,b,n=1):
    assert s.count(a)==n,(a,s.count(a),n)
    return s.replace(a,b)
candidate={}
s=base[node]
s=replace(s,'    pub component_generation: u64,\n','    pub component_generation: u64,\n    pub content_revision: u64,\n')
s=replace(s,'            component_generation,\n','            component_generation,\n            content_revision: 0,\n')
s=replace(s,'    pub const fn component_generation(&self) -> u64 {','    pub fn replace_spec_versioned(&mut self, spec: WidgetSpec) -> Result<bool, ()> {\n        if self.spec == spec { return Ok(false); }\n        let next = self.content_revision.checked_add(1).ok_or(())?;\n        self.spec = spec;\n        self.content_revision = next;\n        Ok(true)\n    }\n\n    pub const fn component_generation(&self) -> u64 {')
candidate[node]=s
s=base[reconcile]
anchor='                        let preserved_scene_identity = presented_scene.or(candidate_scene);\n'
s=replace(s,anchor,'                        if self.node(node).is_some_and(|existing| existing.content_revision == u64::MAX) { return cursor.refuse(UiDocumentReconcileFault::ComponentGeneration); }\n'+anchor)
s=replace(s,'                            if existing.spec != spec {\n                                existing.spec = spec;\n                            }','                            if existing.spec != spec {\n                                existing.spec = spec;\n                                existing.content_revision += 1;\n                            }')
candidate[reconcile]=s
s=base[resource]
anchor='        let semio_ui_declaration::ui::UiNode::ComponentScene(scene) = &mut node.spec.0 else { return Ok(false) };\n'
s=replace(s,anchor,'        let Some(next_revision) = node.content_revision.checked_add(1) else { return Err(semio_framework_value::ValueError::invariant("scene content revision exhausted").into()); };\n'+anchor)
anchor='        slot.applied = true;\n'
s=replace(s,anchor,'        node.content_revision = next_revision;\n'+anchor)
candidate[resource]=s
s=base[sync]
old='            if node.spec.0 != spec {\n                node.spec = WidgetSpec(spec);\n            }'
new='            if node.replace_spec_versioned(WidgetSpec(spec)).is_err() { return retained_sync_fault(cursor, line!()); }'
s=replace(s,old,new,4);candidate[sync]=s
s=base[slot]
s=replace(s,'    pub component_generation: u64,\n','    pub component_generation: u64,\n    pub content_revision: u64,\n')
s=replace(s,'component_generation: node.component_generation(), rect,','component_generation: node.component_generation(), content_revision: node.content_revision, rect,',2)
s=replace(s,'component_generation: 0, rect,','component_generation: 0, content_revision: node.content_revision, rect,',2)
candidate[slot]=s
name='wgpu-canvas-scene-content-revision-dec13';bases={str(p):(manifest['bases'][str(p)] if str(p) in manifest['bases'] else sha256(p.read_bytes()).hexdigest()) for p in candidate}
dependencies={str(slot):{'stage':parent.stem,'sha256':sha256(slot_old.encode()).hexdigest()}}
stage={'version':1,'id':name,'lane':'agent','title':'Witness Mounted Scene Content Revisions','bases':bases,'dependencies':dependencies,'requires':{'mounted_preparation':sha256(parent.read_bytes()).hexdigest()}}
entries={'stage.json':json.dumps(stage,ensure_ascii=False,sort_keys=True).encode(),**{'tree/'+str(p):s.encode() for p,s in candidate.items()}}
dest=generated/(name+'.zip')
with ZipFile(dest,'w') as z:
    for path,data in sorted(entries.items()):z.writestr(ZipInfo(path),data,compress_type=ZIP_DEFLATED)
with ZipFile(dest) as z:assert z.testzip() is None
print('stage',sha256(dest.read_bytes()).hexdigest())
