from pathlib import Path
from hashlib import sha256
from zipfile import ZipFile, ZipInfo, ZIP_DEFLATED
import json

ticket = Path(__file__).resolve().parent
out = ticket / '🗑️generated'
parent = out / 'wgpu-mounted-canvas-presentation-draft-dec13.zip'
assert sha256(parent.read_bytes()).hexdigest() == '41a87e3956274ee752f674dc2c5529e46dd5ed22715f2626ff834a8fafac8dea'
with ZipFile(parent) as z:
    manifest = json.loads(z.read('stage.json'))
    def pick(suffix):
        n = next(n for n in z.namelist() if n.endswith(suffix))
        return Path(n.removeprefix('tree/')), z.read(n).decode()
    node, old_node = pick('🍃️nodes/🧩️node-model/🦀️.rs')
    reconcile, old_reconcile = pick('🔀️reconcile/🌳️ui-tree-reconcile/🦀️.rs')
    resource, old_resource = pick('🪟️surfaces/🚚️resource/🦀️.rs')
candidate = {node: old_node, reconcile: old_reconcile, resource: old_resource}
def change(path, old, new):
    text = candidate[path]
    assert text.count(old) == 1, (path, old, text.count(old))
    candidate[path] = text.replace(old, new, 1)

anchor = '    pub const fn component_generation(&self) -> u64 {'
added = '''    /// 🛡️ Advances the content witness before lending a component scene for in-place mutation.
    pub fn edit_scene_versioned<R>(&mut self, edit: impl FnOnce(&mut semio_ui_declaration::ui::UiComponentSceneNode) -> R) -> Result<Option<R>, ()> {
        if !matches!(&self.spec.0, UiNode::ComponentScene(_)) { return Ok(None); }
        let next = self.content_revision.checked_add(1).ok_or(())?;
        self.content_revision = next;
        let UiNode::ComponentScene(scene) = &mut self.spec.0 else { unreachable!() };
        Ok(Some(edit(scene)))
    }

'''
change(node, anchor, added + anchor)
change(reconcile, '''                            if existing.spec != spec {
                                existing.spec = spec;
                                existing.content_revision += 1;
                            }''', '''                            if existing.replace_spec_versioned(spec).is_err() {
                                return cursor.refuse(UiDocumentReconcileFault::ComponentGeneration);
                            }''')
old = '''        let Some(next_revision) = node.content_revision.checked_add(1) else { return Err(semio_framework_value::ValueError::invariant("scene content revision exhausted").into()); };
        let semio_ui_declaration::ui::UiNode::ComponentScene(scene) = &mut node.spec.0 else { return Ok(false) };
        let Some(source) = slot.owner.take_original() else { return Ok(false) };
        let mut transfer = Some(source);
        let accepted = match lane {
            semio_ui_scene::SceneResourceLane::World3d(lane) => semio_ui_retained_tree::reconcile::handoff_verified_world3d_lane_digest(scene, lane, slot.bytes, slot.hash, &mut transfer, grant),
            semio_ui_scene::SceneResourceLane::Canvas2d(lane) => semio_ui_retained_tree::reconcile::handoff_verified_canvas2d_lane_digest(scene, lane, slot.bytes, slot.hash, &mut transfer, grant),
        };'''
new = '''        if !matches!(&node.spec.0, semio_ui_declaration::ui::UiNode::ComponentScene(_)) { return Ok(false) }
        if node.content_revision == u64::MAX { return Err(semio_framework_value::ValueError::invariant("scene content revision exhausted").into()); }
        let Some(source) = slot.owner.take_original() else { return Ok(false) };
        let mut transfer = Some(source);
        let accepted = match node.edit_scene_versioned(|scene| match lane {
            semio_ui_scene::SceneResourceLane::World3d(lane) => semio_ui_retained_tree::reconcile::handoff_verified_world3d_lane_digest(scene, lane, slot.bytes, slot.hash, &mut transfer, grant),
            semio_ui_scene::SceneResourceLane::Canvas2d(lane) => semio_ui_retained_tree::reconcile::handoff_verified_canvas2d_lane_digest(scene, lane, slot.bytes, slot.hash, &mut transfer, grant),
        }) {
            Ok(Some(accepted)) => accepted,
            _ => { slot.owner = ControlledRetirement::retain(transfer.take().expect("unmodified lane source")); return Err(semio_framework_value::ValueError::invariant("scene content revision exhausted").into()); }
        };'''
change(resource, old, new)
change(resource, '        node.content_revision = next_revision;\n', '')
bases = {str(p): manifest['bases'][str(p)] for p in candidate}
dependencies = {str(p): {'stage': parent.stem, 'sha256': sha256(old.encode()).hexdigest()} for p, old in [(node, old_node), (reconcile, old_reconcile), (resource, old_resource)]}
stage = {'version': 1, 'id': 'wgpu-canvas-scene-mutation-frontier-dec13', 'lane': 'agent', 'title': 'Centralize Scene Revision Mutations', 'bases': bases, 'dependencies': dependencies, 'requires': {'parent': sha256(parent.read_bytes()).hexdigest(), 'public_spec_and_node_replacement': 'must be closed before activation'}}
dest = out / (stage['id'] + '.zip')
with ZipFile(dest, 'w') as z:
    entries = {'stage.json': json.dumps(stage, ensure_ascii=False, sort_keys=True).encode(), **{'tree/' + str(p): text.encode() for p, text in candidate.items()}}
    for path, data in sorted(entries.items()): z.writestr(ZipInfo(path), data, compress_type=ZIP_DEFLATED)
print(sha256(dest.read_bytes()).hexdigest())
