"""🪟 Reuse one scratch path while visiting every dock stack that paints or accepts a drop."""
from hashlib import sha256
import json
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

generated=Path(__file__).resolve().parent/'🗑️generated'
parent_name='wgpu-mounted-canvas-dock-path-candidate-dec13'
parent=generated/(parent_name+'.zip')
parent_sha=sha256(parent.read_bytes()).hexdigest()
assert parent_sha=='2b9d23713ec239874721041a3732c9d5fb879b5760642f436b54e24e88796554'
with ZipFile(parent) as archive:
    manifest=json.loads(archive.read('stage.json'))
    types_path,=(p for p in manifest['bases'] if p.endswith('/🧱️dock-types-and-window-state/🦀️.rs'))
    types=archive.read('tree/'+types_path).decode()
    types_sha=sha256(types.encode()).hexdigest()
    assert types_sha==manifest['outputs'][types_path]
with ZipFile(generated/(parent_name+'-projection-base-dependencies-peer.zip')) as archive:
    capture=json.loads(archive.read('manifest.json'))
    assert not capture['guardFailures']
    geometry_path,=(p for p in capture['supplemental'] if p.endswith('/🔲️window-frame-and-stack-geometry/🦀️.rs'))
    geometry_sha=capture['effective'][geometry_path]['sha256']
    geometry=archive.read('peer/'+geometry_sha).decode()
    assert sha256(geometry.encode()).hexdigest()==geometry_sha

first=geometry.index('pub(super) fn collect_stack_frames(')
last=geometry.index('\npub',geometry.index('\n}',geometry.index('pub(super) fn collect_stack_bodies(')))
geometry=geometry[:first]+'''fn visit_dock_stacks(
    node: &DockNode, bounds: Rect, path: &mut DockPath, separator: f32,
    visit: &mut impl FnMut(&[usize], Rect, &[DockStackTab], &str),
) {
    match node {
        DockNode::Row(children) | DockNode::Column(children) => {
            let horizontal = matches!(node, DockNode::Row(_));
            for slot in dock_axis_slots(children, bounds, horizontal, separator) {
                path.push(slot.index);
                visit_dock_stacks(slot.node, slot.rect, path, separator, visit);
                path.pop();
            }
        }
        DockNode::Stack { windows, active } => visit(path, bounds, windows, active),
    }
}

pub(super) fn collect_stack_frames(node: &DockNode, bounds: Rect, separator: f32, out: &mut Vec<(DockPath, Rect, String)>) {
    visit_dock_stacks(node, bounds, &mut Vec::new(), separator,
        &mut |path, rect, _, active| out.push((path.to_vec(), rect, active.to_owned())));
}

/// 🪟️ Collects full-bleed bodies in paint order, keeping an empty stack available for drops.
pub(super) fn collect_stack_bodies(
    node: &DockNode,
    bounds: Rect,
    theme: &Theme,
    window_labels: &HashMap<String, String>,
    atlas: &mut FontAtlas,
    action_count: usize,
    out: &mut Vec<(DockPath, Rect, String)>,
    frames: &mut HashMap<String, WindowFrame>,
) {
    visit_dock_stacks(node, bounds, &mut Vec::new(), 0.0, &mut |path, bounds, windows, active| {
        let layout = layout_stack_cap(windows, window_labels, &HashMap::new(), atlas, theme, bounds, action_count);
        let frame = stack_window_frame(bounds, theme, &layout);
        out.push((path.to_vec(), frame.content_clip_rect(), active.to_owned()));
        if !active.is_empty() {
            frames.insert(active.to_owned(), frame);
        }
    });
}
'''+geometry[last:]
a='collect_stack_frames(&self.root, bounds, &empty_path(),'
b='collect_stack_frames(&self.root, bounds,'
assert types.count(a)==2
types=types.replace(a,b)
a='collect_stack_bodies(&self.root, bounds, &empty_path(), theme, window_labels, atlas, self, self.tab_action_count(),'
b='collect_stack_bodies(&self.root, bounds, theme, window_labels, atlas, self.tab_action_count(),'
assert types.count(a)==1
types=types.replace(a,b,1)

name='wgpu-canvas-dock-projection-paths-dec13'
stage=dict(version=1,id=name,lane='agent',parent=dict(name=parent.name,sha256=parent_sha),
    bases={types_path:manifest['bases'][types_path],geometry_path:geometry_sha},dependencies={types_path:types_sha},
    requires=['prove bounded and authoritative resolved Dock view at actual Canvas presentation'])
output=generated/(name+'.zip')
entries={'stage.json':json.dumps(stage,ensure_ascii=False,sort_keys=True).encode(),
    'tree/'+types_path:types.encode(),'tree/'+geometry_path:geometry.encode()}
with ZipFile(output,'x') as archive:
    for key,value in sorted(entries.items()):
        archive.writestr(ZipInfo(key),value,compress_type=ZIP_DEFLATED)
print(output.name,sha256(output.read_bytes()).hexdigest())
