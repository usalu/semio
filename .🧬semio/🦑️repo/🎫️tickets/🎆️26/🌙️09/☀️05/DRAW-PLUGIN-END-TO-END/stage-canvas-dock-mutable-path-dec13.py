"""🖱️ Resolve mutable dock paths without cloning an input slice per pointer move."""
from hashlib import sha256
import json
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

generated=Path(__file__).resolve().parent/'🗑️generated'
parent_name='wgpu-mounted-canvas-dock-projection-dec13'
parent=generated/(parent_name+'.zip')
parent_sha=sha256(parent.read_bytes()).hexdigest()
assert parent_sha=='01ae09966bc0d171c66f24c4fdbad9dcc90ebdac25faf4191d3303d14c767f02'
with ZipFile(generated/(parent_name+'-dependencies-peer.zip')) as archive:
    capture=json.loads(archive.read('manifest.json'))
    assert not capture['guardFailures']
    path,=(p for p in capture['supplemental'] if p.endswith('/🏷️tab-chrome-and-layout-edits/🦀️.rs'))
    base=capture['effective'][path]['sha256']
    source=archive.read('peer/'+base)
    assert sha256(source).hexdigest()==base
text=source.decode()
old="""pub(super) fn node_at_mut<'a>(node: &'a mut DockNode, path: &[usize]) -> Option<&'a mut DockNode> {
    if path.is_empty() {
        return Some(node);
    }
    let (head, tail) = path.split_first()?;
    let child = match node {
        DockNode::Row(children) | DockNode::Column(children) => children.get_mut(*head).map(|(n, _)| n)?,
        DockNode::Stack { .. } => return None,
    };
    node_at_mut(child, &tail.to_vec())
}"""
new="""pub(super) fn node_at_mut<'a>(mut node: &'a mut DockNode, path: &[usize]) -> Option<&'a mut DockNode> {
    for &index in path {
        node = match node {
            DockNode::Row(children) | DockNode::Column(children) => &mut children.get_mut(index)?.0,
            DockNode::Stack { .. } => return None,
        };
    }
    Some(node)
}"""
assert text.count(old)==1
fixed=text.replace(old,new,1)

name='wgpu-canvas-dock-mutable-path-dec13'
stage=dict(version=1,id=name,lane='agent',parent=dict(name=parent.name,sha256=parent_sha),
    bases={path:base},dependencies={},
    requires=['prove bounded and authoritative resolved Dock view at actual Canvas presentation'])
output=generated/(name+'.zip')
with ZipFile(output,'x') as archive:
    for key,value in sorted({'stage.json':json.dumps(stage,ensure_ascii=False,sort_keys=True).encode(),'tree/'+path:fixed.encode()}.items()):
        archive.writestr(ZipInfo(key),value,compress_type=ZIP_DEFLATED)
print(output.name,sha256(output.read_bytes()).hexdigest())
