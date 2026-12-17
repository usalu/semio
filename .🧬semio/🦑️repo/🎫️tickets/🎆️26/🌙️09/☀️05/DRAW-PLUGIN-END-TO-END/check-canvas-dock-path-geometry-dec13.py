"""🧪 Run exact dock and window geometry functions with independent SQLite arithmetic."""
from hashlib import sha256
import json
from pathlib import Path
import sqlite3
import subprocess
import sys
from tempfile import TemporaryDirectory
from zipfile import ZipFile

ticket=Path(__file__).resolve().parent
generated=ticket/'🗑️generated'
name=sys.argv[1]
assert name.replace('-','').isalnum()
with ZipFile(generated/(name+'.zip')) as selected, ZipFile(generated/'wgpu-mounted-canvas-coordinator-lock-dec13-dock-base-dependencies-peer.zip') as guarded:
    stage=json.loads(selected.read('stage.json'))
    capture=json.loads(guarded.read('manifest.json'))
    def candidate(suffix):
        path,=(p for p in stage['bases'] if p.endswith(suffix))
        data=selected.read('tree/'+path)
        assert sha256(data).hexdigest()==stage['outputs'][path]
        return data.decode()

    def peer(suffix):
        path,=(p for p in capture['supplemental'] if p.endswith(suffix))
        digest=capture['effective'][path]['sha256']
        data=guarded.read('peer/'+digest)
        assert sha256(data).hexdigest()==digest
        return data.decode()

    axis=candidate('/🧮️axis-solving-and-stack-rendering/🦀️.rs')
    old_axis=peer('/🧮️axis-solving-and-stack-rendering/🦀️.rs')
    types=candidate('/🧱️dock-types-and-window-state/🦀️.rs')
    state=candidate('/🎯️dock-state-render-and-drop/🦀️.rs')
    view=candidate('/🔲️WindowFrame/🦀️.rs')
    shape=peer('/🎭️theme/📐️geometry/🦀️.rs')
    paths=peer('/🏷️tab-chrome-and-layout-edits/🦀️.rs')
    root_path='/🧱️elements/🛰️Dock/🎯️targets/🧊️wgpu/🦀️.rs'
    dock_root=candidate(root_path) if any(p.endswith(root_path) for p in stage['bases']) else None
    old_paths=paths
    mutable_path=any(p.endswith('/🏷️tab-chrome-and-layout-edits/🦀️.rs') for p in stage['bases'])
    if mutable_path:
        paths=candidate('/🏷️tab-chrome-and-layout-edits/🦀️.rs')

    projection=None
    if any(p.endswith('/🔲️window-frame-and-stack-geometry/🦀️.rs') for p in stage['bases']):
        projection=candidate('/🔲️window-frame-and-stack-geometry/🦀️.rs')
        with ZipFile(generated/'wgpu-mounted-canvas-dock-path-candidate-dec13-projection-base-dependencies-peer.zip') as pre:
            index=json.loads(pre.read('manifest.json'))
            path,=(p for p in index['supplemental'] if p.endswith('/🔲️window-frame-and-stack-geometry/🦀️.rs'))
            digest=index['effective'][path]['sha256']
            old_projection=pre.read('peer/'+digest)
            assert sha256(old_projection).hexdigest()==digest


def item(source,marker):
    start=source.index(marker)
    index=source.index('{',start)
    depth=1
    while depth:
        index+=1
        depth+=(source[index]=='{')-(source[index]=='}')
    return source[start:index+1]

def definition(source,marker):
    start=source.index(marker)
    return source[source.rindex('#[derive(',0,start):start]+item(source,marker)

def constant(source,marker):
    start=source.index(marker)
    return source[start:source.index(';',start)+1]

rect=definition(shape,'pub struct Rect {')+'\nimpl Rect {\n'+item(shape,'pub const fn new(x: f32, y: f32, w: f32, h: f32)')+'\n}\n'
records='\n'.join(definition(types,decl) for decl in ['pub struct DockStackTab {','pub enum DockNode {','pub struct DockState {'])
slot=definition(paths,"pub(super) struct DockAxisSlot<'a>")
axis=axis[axis.index("pub(super) struct DockAxisSlots<'a>"):axis.index('pub(super) fn render_node')]
view=view[:view.index('    /// 🪟️ Chip rects inside the frame')]+ '\n}\n'
view=view.replace('use semio_ui_theme::geometry::Rect;', 'use super::Rect;')
old_solver=item(old_axis,'pub(super) fn solve_node_bounds(')
if mutable_path:
    old_solver+='\n'+item(old_paths,'pub(super) fn node_at_mut<')

methods=[item(types,k) for k in ('pub fn stack_body_on_path(','pub fn apply_split_drag_with_origin(','fn apply_split_drag_on_node(')]
methods.append(item(state,'pub fn split_axis_extent('))
aux=[item(paths,k) for k in ('pub fn node_at<','pub(super) fn node_at_mut<')]
aux.extend(constant(types,k) for k in ('pub const SPLIT_MIN_FRACTION','const SPLIT_DELTA_EPSILON'))
fixture=(ticket/'check-canvas-dock-path-geometry-dec13.rs').read_text()
if dock_root is not None:
    binding=item(dock_root,'use axis_solving_and_stack_rendering::{')
    assert 'solve_dock_path,' in binding and 'solve_node_bounds' not in binding
    fixture+='''
use candidate as axis_solving_and_stack_rendering;
use axis_solving_and_stack_rendering::solve_dock_path;
#[test]
fn dock_mount_import_resolves_the_direct_solver() {
    let source=dock();
    let bounds=Rect::new(0.0,0.0,60.0,60.0);
    assert!(solve_dock_path(&source.root,bounds,&[1,1],0.0).is_some());
}
'''

if mutable_path:
    fixture+='\n'+(ticket/'check-canvas-dock-mutable-path-dec13.rs').read_text()

if projection is not None:
    axis+='\n'+'\n'.join(item(projection,label) for label in ('fn visit_dock_stacks(','pub(super) fn collect_stack_frames(','pub(super) fn collect_stack_bodies('))
    old_solver+='\n'+item(old_projection.decode(),'pub(super) fn collect_stack_frames(')
    fixture+='\n'+(ticket/'check-canvas-dock-projection-paths-dec13.rs').read_text()

body=(constant(types,'pub type DockPath')+'\n'+rect+'\n#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub enum WindowStackCorner { TopLeft }\n'+records
    +'\nmod frame {\n'+view+'\n}\nuse frame::{WindowFrame,WindowFrameEdge};\n'
    +'mod candidate {use super::*;\n'+slot+'\n'+axis+'\n'+'\n'.join(aux)
    +'\nimpl DockState {\n'+'\n'.join(methods)+'\n}\n}\n'
    +'mod legacy {use super::*;use candidate::dock_axis_slots;\n'+old_solver+'\n}\n'+fixture)

with TemporaryDirectory(dir=generated,prefix='dock-') as scratch:
    binary=Path(scratch)/('v.exe' if sys.platform=='win32' else 'v')
    subprocess.run(['repo','tools','exec','--light','rustc','--','--edition=2024','--test','-A','dead_code','-','-o',str(binary)],
        input=body,text=True,check=True)
    completed=subprocess.run([str(binary),'--nocapture'],capture_output=True,check=True,text=True)
    print(completed.stdout,end='')
    print(completed.stderr,end='',file=sys.stderr)
    records={item[1]:tuple(map(float,item[2:])) for line in completed.stdout.splitlines()
         if line.startswith("Dock-geometry ") for item in [line.split()]}
with sqlite3.connect(':memory:') as sql:
    for label,separator in [('split',6.0),('bleed',0.0)]:
        expected,=sql.execute('''with axis(span_x,span_y,sep) as (values(240.0,90.0,?))
            select -13.0+(span_x-2*sep)/6+sep,11.0+(span_y-sep)/3+sep,
                (span_x-2*sep)*3/6,(span_y-sep)*2/3 from axis''',(separator,)).fetchall()
        assert records[label]==expected,(label,records,expected)
print('Independent SQLite dock geometry matched',sqlite3.sqlite_version)
