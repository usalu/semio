from pathlib import Path
from hashlib import sha256
from zipfile import ZipFile, ZipInfo, ZIP_DEFLATED
import json, re

ticket = Path(__file__).resolve().parent
out = ticket / '🗑️generated'
parent = out / 'wgpu-mounted-canvas-presentation-peer-dec13.zip'
assert sha256(parent.read_bytes()).hexdigest() == '26b45ffb03be1edfce9229603f34493d01b6fc1d4dfb32b111fb9d7196cd84cf'
with ZipFile(parent) as z:
    manifest = json.loads(z.read('stage.json'))
    overlay = {Path(n.removeprefix('tree/')): z.read(n).decode() for n in z.namelist() if n.startswith('tree/') and n.endswith('.rs')}
ui = Path('🧰️framework/🔨️modules/🖱️ui')
renderer = Path('🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine')
paths = [p for base in (ui, renderer) for p in base.rglob('*.rs') if '⌨️tui' not in str(p)]
source = {p: overlay.get(p, p.read_text()) for p in paths}
def path(suffix): return next(p for p in paths if str(p).endswith(suffix))
node = path('🍃️nodes/🧩️node-model/🦀️.rs')
reconcile = path('🔀️reconcile/🌳️ui-tree-reconcile/🦀️.rs')
testkit = path('🔀️reconcile/🧰️reconcile-testkit-helpers/🦀️.rs')
resource = path('🪟️surfaces/🚚️resource/🦀️.rs')
viewport = path('📄️viewport-and-document-ingress/🦀️.rs')
access = path('🔬️targets-wgpu-accessibility-projection/🦀️.rs')
paint_test = path('🧵️retained-paint-grant-laws/🦀️.rs')
candidate = dict(source)
def change(p, old, new):
    assert candidate[p].count(old) == 1, (p, old, candidate[p].count(old))
    candidate[p] = candidate[p].replace(old, new, 1)

change(node, '    pub spec: WidgetSpec,', '    spec: WidgetSpec,')
change(node, '    pub content_revision: u64,', '    content_revision: u64,')
anchor = '    pub fn replace_spec_versioned(&mut self, spec: WidgetSpec) -> Result<bool, ()> {'
added = '''    /// 📖 Borrows the retained spec without granting mutation authority.
    pub fn spec(&self) -> &WidgetSpec { &self.spec }

    /// 🪪 Returns the revision of the retained spec.
    pub const fn content_revision(&self) -> u64 { self.content_revision }

    /// 🛡️ Invalidates outstanding source claims before lending mutable spec access.
    pub fn spec_mut_versioned(&mut self) -> Result<&mut WidgetSpec, ()> {
        self.content_revision = self.content_revision.checked_add(1).ok_or(())?;
        Ok(&mut self.spec)
    }

'''
change(node, anchor, added + anchor)
change(reconcile, '''                            if existing.spec != spec {
                                existing.spec = spec;
                                existing.content_revision += 1;
                            }''', '''                            if existing.replace_spec_versioned(spec).is_err() {
                                return cursor.refuse(UiDocumentReconcileFault::ComponentGeneration);
                            }''')
change(reconcile, 'existing.content_revision == u64::MAX', 'existing.content_revision() == u64::MAX')
change(testkit, '            node.spec = WidgetSpec(incoming.clone());', '            if node.replace_spec_versioned(WidgetSpec(incoming.clone())).is_err() { return; }')
change(resource, '        let Some(next_revision) = node.content_revision.checked_add(1) else { return Err(semio_framework_value::ValueError::invariant("scene content revision exhausted").into()); };\n        let semio_ui_declaration::ui::UiNode::ComponentScene(scene) = &mut node.spec.0 else { return Ok(false) };', '        if !matches!(&node.spec().0, semio_ui_declaration::ui::UiNode::ComponentScene(_)) { return Ok(false) }\n        let spec = node.spec_mut_versioned().map_err(|_| semio_framework_value::ValueError::invariant("scene content revision exhausted"))?;\n        let semio_ui_declaration::ui::UiNode::ComponentScene(scene) = &mut spec.0 else { unreachable!() };')
change(resource, '        node.content_revision = next_revision;\n', '')
change(viewport, '''            if is_item {
                let presence = node.spec.0.presence_mut();
                changed |= presence.selected != row_selected;
                presence.selected = row_selected;
                matched |= row_selected;
            }
            if let UiNode::Tree(tree) = &mut node.spec.0 {''', '''            if !is_item && !matches!(&node.spec().0, UiNode::Tree(_)) { continue; }
            let Ok(spec) = node.spec_mut_versioned() else { return false };
            if is_item {
                let presence = spec.0.presence_mut();
                changed |= presence.selected != row_selected;
                presence.selected = row_selected;
                matched |= row_selected;
            }
            if let UiNode::Tree(tree) = &mut spec.0 {''')
change(access, 'tree.node_mut(mounted).expect("mounted toggle is live").spec.0', 'tree.node_mut(mounted).expect("mounted toggle is live").spec_mut_versioned().expect("spec revision available").0')
change(paint_test, 'node.spec = semio_ui_retained_tree::tree::WidgetSpec(tree_of("never-mounted", "ghost"));', 'node.replace_spec_versioned(semio_ui_retained_tree::tree::WidgetSpec(tree_of("never-mounted", "ghost"))).expect("spec revision available");')
identifiers = ['node','previous_node','existing','arena_node','parent','retained','owner','other','parent_node','cell','next_node','surface_node','mounted','first','owner_node','cell_node','candidate_node','n']
pattern = re.compile(r'\b(' + '|'.join(identifiers) + r')\.spec\b(?!\s*\()')
for p, text in candidate.items():
    if p == node:
        text = re.sub(r'\bother\.spec\b(?!\s*\()', 'other.spec()', text)
    else:
        text = pattern.sub(lambda m: m.group(1) + '.spec()', text)
        text = text.replace('.spec.0', '.spec().0')
    text = re.sub(r'\bnode\.content_revision\b(?!\s*\()', 'node.content_revision()', text) if p != node else text
    candidate[p] = text
changed = {p: text for p, text in candidate.items() if text != source[p]}
bases = {str(p): manifest['bases'].get(str(p), sha256(p.read_bytes()).hexdigest()) for p in changed}
dependencies = {str(p): {'stage': parent.stem, 'sha256': sha256(source[p].encode()).hexdigest()} for p in changed if p in overlay}
stage = {'version': 1, 'id': 'wgpu-canvas-private-spec-dec13', 'lane': 'agent', 'title': 'Make Retained Specs Versioned', 'bases': bases, 'dependencies': dependencies, 'requires': {'parent': sha256(parent.read_bytes()).hexdigest(), 'whole_node_replacement_and_typecheck': 'required before activation'}}
dest = out / (stage['id'] + '.zip')
with ZipFile(dest, 'w') as z:
    entries = {'stage.json': json.dumps(stage, ensure_ascii=False, sort_keys=True).encode(), **{'tree/' + str(p): text.encode() for p, text in changed.items()}}
    for p, data in sorted(entries.items()): z.writestr(ZipInfo(p), data, compress_type=ZIP_DEFLATED)
print('paths',len(changed),'sha256',sha256(dest.read_bytes()).hexdigest())
