"""🧭 Stage allocation-free dock path geometry and the full-bleed body lookup."""
from hashlib import sha256
import json
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

generated=Path(__file__).resolve().parent/'🗑️generated'
parent=generated/'wgpu-mounted-canvas-coordinator-lock-dec13.zip'
parent_sha=sha256(parent.read_bytes()).hexdigest()
assert parent_sha=='965af43959851d68abcbbcab075baf9bbf7ee5d044aeeb2598be63227b52c897'

with ZipFile(generated/'wgpu-mounted-canvas-coordinator-lock-dec13-dock-base-dependencies-peer.zip') as archive:
    manifest=json.loads(archive.read('manifest.json'))
    assert not manifest['guardFailures']
    def guarded(suffix):
        path,=(p for p in manifest['supplemental'] if p.endswith(suffix))
        digest=manifest['effective'][path]['sha256']
        source=archive.read('peer/'+digest)
        assert sha256(source).hexdigest()==digest
        return path,digest,source.decode()

    axis_path,axis_guard,axis=guarded('/🧮️axis-solving-and-stack-rendering/🦀️.rs')
    state_path,state_guard,state=guarded('/🎯️dock-state-render-and-drop/🦀️.rs')
    types_path,types_guard,types=guarded('/🧱️dock-types-and-window-state/🦀️.rs')
    frame_path,frame_guard,frame=guarded('/🔲️WindowFrame/🦀️.rs')

def replace(source,before,after):
    assert source.count(before)==1, before
    return source.replace(before,after,1)

first=axis.index('pub(super) fn solve_node_bounds(')
last=axis.index('pub(super) fn render_node(',first)
axis=axis[:first]+'''/// 📍️ Resolves only the requested dock branch with the exact paint-axis solver.
pub(super) fn solve_dock_path<'a>(mut node: &'a DockNode, mut bounds: Rect, path: &[usize], separator: f32) -> Option<(&'a DockNode, Rect)> {
    for &index in path {
        let (children, horizontal) = match node {
            DockNode::Row(children) => (children, true),
            DockNode::Column(children) => (children, false),
            DockNode::Stack { .. } => return None,
        };
        children.get(index)?;
        let slot = dock_axis_slots(children, bounds, horizontal, separator).nth(index)?;
        node = slot.node;
        bounds = slot.rect;
    }
    Some((node, bounds))
}

'''+axis[last:]

state=replace(state,'''        let bounds = solve_node_bounds(&self.root, canvas, path, &empty_path(), separator)?;
        match node_at(&self.root, path)? {''',
    '''        let (node, bounds) = solve_dock_path(&self.root, canvas, path, separator)?;
        match node {''')

anchor='    /// 🪟️ Same as {@link Self::stack_body_rects} plus the active window\'s dock-stack frame.'
types=replace(types,anchor,'''    /// 🖼️ Borrows one stack and its full-bleed body on this resolved dock view.
    pub fn stack_body_on_path(&self, bounds: Rect, path: &[usize]) -> Option<(&[DockStackTab], &str, Rect)> {
        let (node, rect) = if let Some(maximized) = &self.maximized_stack {
            if maximized.as_slice() != path { return None; }
            (node_at(&self.root, maximized)?, bounds)
        } else {
            solve_dock_path(&self.root, bounds, path, 0.0)?
        };
        let DockNode::Stack { windows, active } = node else { return None; };
        Some((windows, active, WindowFrame::content_bounds(rect)))
    }

'''+anchor)
types=replace(types,'''        if let Some(path) = &self.maximized_stack {
            if let Some(node) = node_at(&self.root, path) {
                let rect = bounds;
                if let DockNode::Stack { windows, active } = node {
                    let layout = layout_stack_cap(windows, window_labels, &HashMap::new(), atlas, theme, rect, self.tab_action_count());
                    let frame = stack_window_frame(rect, theme, &layout);
                    out.push((path.clone(), frame.content_clip_rect(), active.clone()));
                    frames.insert(active.clone(), frame);
                }
            }
            return (out, frames);
        }''','''        if let Some(path) = &self.maximized_stack {
            if let Some((windows, active, body)) = self.stack_body_on_path(bounds, path) {
                let layout = layout_stack_cap(windows, window_labels, &HashMap::new(), atlas, theme, bounds, self.tab_action_count());
                let frame = stack_window_frame(bounds, theme, &layout);
                out.push((path.clone(), body, active.to_owned()));
                frames.insert(active.to_owned(), frame);
            }
            return (out, frames);
        }''')

frame=replace(frame,'''    pub fn new(bounds: Rect, top: WindowFrameEdge, bottom: WindowFrameEdge) -> Self {
        let width = bounds.w.max(0.0);
        let height = bounds.h.max(0.0);''','''    /// 📐 Applies the geometry used by the full-bleed content clip.
    pub fn content_bounds(bounds: Rect) -> Rect {
        Rect::new(bounds.x, bounds.y, bounds.w.max(0.0), bounds.h.max(0.0))
    }

    pub fn new(bounds: Rect, top: WindowFrameEdge, bottom: WindowFrameEdge) -> Self {
        let bounds = Self::content_bounds(bounds);
        let width = bounds.w;
        let height = bounds.h;''')
frame=replace(frame,'            bounds: Rect::new(bounds.x, bounds.y, width, height),','            bounds,')

name='wgpu-canvas-dock-path-geometry-dec13'
base={axis_path:axis_guard,state_path:state_guard,types_path:types_guard,frame_path:frame_guard}
stage=dict(version=1,id=name,lane='agent',parent=dict(name=parent.name,sha256=parent_sha),
    bases=base,dependencies={},
    requires=['prove bounded and authoritative resolved Dock view at actual Canvas presentation'])
output=generated/(name+'.zip')
entries={'stage.json':json.dumps(stage,ensure_ascii=False,sort_keys=True).encode(),
    'tree/'+axis_path:axis.encode(),'tree/'+state_path:state.encode(),'tree/'+types_path:types.encode(),'tree/'+frame_path:frame.encode()}
with ZipFile(output,'x') as archive:
    for key,value in sorted(entries.items()):
        archive.writestr(ZipInfo(key),value,compress_type=ZIP_DEFLATED)
print(output.name,sha256(output.read_bytes()).hexdigest())
