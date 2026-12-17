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
name='wgpu-mounted-canvas-scene-pan-dock-reuse-candidate-dec13'
assert sha256((generated/(name+'.zip')).read_bytes()).hexdigest()=='709d9b60efebfdc51308f049259d1e8a27c3ddcc8d55d4ef17720ec7bb245793'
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

    window_geometry=candidate('/🔲️window-frame-and-stack-geometry/🦀️.rs')
    axis=candidate('/🧮️axis-solving-and-stack-rendering/🦀️.rs')
    old_axis=peer('/🧮️axis-solving-and-stack-rendering/🦀️.rs')
    types=candidate('/🧱️dock-types-and-window-state/🦀️.rs')
    state=candidate('/🎯️dock-state-render-and-drop/🦀️.rs')
    view=candidate('/🔲️WindowFrame/🦀️.rs')
    shape=peer('/🎭️theme/📐️geometry/🦀️.rs')
    paths=candidate('/🏷️tab-chrome-and-layout-edits/🦀️.rs')
    conversion_path=Path('🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛰️Dock/🎯️targets/🧊️wgpu/📐️layout-conversion-and-drop-zones/🦀️.rs')
    conversion=conversion_path.read_bytes()
    assert sha256(conversion).hexdigest()=='4cdb91d40a1f55c7a542d58e51b0c3409e2dcbdf5b80def6f9c76f3cc021f9b4'
    conversion=conversion.decode()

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
records='\n'.join(definition(types,decl) for decl in ['pub struct DockStackTab {','pub enum DockNode {','pub struct DockState {','pub enum DockDragKind {','pub struct DockDragPayload {','pub enum DockSide {','pub enum DockDropZone {','pub struct DockDragState {'])
slot=definition(paths,"pub(super) struct DockAxisSlot<'a>")
axis=axis[axis.index("pub(super) struct DockAxisSlots<'a>"):axis.index('pub(super) fn render_node')]
view=view[:view.index('    /// 🪟️ Chip rects inside the frame')]+ '\n}\n'
view=view.replace('use semio_ui_theme::geometry::Rect;', 'use super::Rect;')
old_solver=item(old_axis,'pub(super) fn solve_node_bounds(')
methods=[item(types,k) for k in ('pub fn stack_body_on_path(','pub fn apply_split_drag_with_origin(','fn apply_split_drag_on_node(')]
methods.append(item(state,'pub fn split_axis_extent('))
methods.append(item(state,'pub fn render_view('))
methods.append(item(types,'pub fn stack_body_rects_with_frames('))
methods.append('fn tab_action_count(&self)->usize { 0 }')
aux=[item(paths,k) for k in ('pub fn node_at<','pub(super) fn node_at_mut<','pub fn find_stack_path(', 'pub(super) fn collapse_layout_node(', 'pub(super) fn rebuild_axis(', 'fn remove_window_from_layout_node(', 'pub fn remove_window_from_layout(')]
aux += [item(conversion,k) for k in ('fn replace_node_at(', 'pub(super) fn empty_stack(', 'pub(super) fn extract_stack_from_layout(', 'pub(super) fn dock_out_layout(', 'pub(super) fn mobile_flat_stack(', 'fn collect_flat_tabs(')]
aux += [item(types,'pub(super) fn empty_path('), 'impl DockStackTab { '+item(types,'pub fn instance_template(')+' }']
aux.extend(constant(types,k) for k in ('pub const SPLIT_MIN_FRACTION','const SPLIT_DELTA_EPSILON'))
aux += [item(window_geometry,'fn visit_dock_stacks('),item(window_geometry,'pub(super) fn collect_stack_bodies(')]
aux += ['fn layout_stack_cap(_: &[DockStackTab],_: &std::collections::HashMap<String,String>,_: &std::collections::HashMap<String,String>,_: &mut FontAtlas,_: &Theme,_: Rect,_: usize) {}', 'fn stack_window_frame(bounds:Rect,_:&Theme,_:&()) -> WindowFrame { WindowFrame::new(bounds,WindowFrameEdge::new(0.0,Vec::new()),WindowFrameEdge::new(0.0,Vec::new())) }']
fixture=(ticket/'check-canvas-dock-path-geometry-dec13.rs').read_text()+'\n'+(ticket/'check-canvas-dock-plan-witness-dec13.rs').read_text()
child=generated/'wgpu-canvas-dock-plan-witness-dec13.zip'
assert sha256(child.read_bytes()).hexdigest()=='7b82824b599c0b26d38eb8d25944bf0faa62c6ae1098ae39bb8cb4f500afd9c7'
with ZipFile(child) as z:
    path,=(n for n in z.namelist() if n.endswith('/⚓️dock/🧬️component/🦀️.rs'))
    owner_source=z.read(path).decode()
owner=definition(owner_source,'pub struct ResolvedDockViewIdentity {')+'\n'+item(owner_source,'fn new_dock_view_issuer()')+'\n'+item(owner_source,'struct ResolvedDockView {')+'\n'+item(owner_source,'impl ResolvedDockView {')
owner+='\n'+definition(owner_source,'pub struct CommittedDockIdentity {')+'\n'+item(owner_source,'pub struct TrackedDock {')+'\n'+item(owner_source,'impl TrackedDock {')+'\n'+item(owner_source,'impl std::ops::Deref for TrackedDock {')+'\n'+item(owner_source,'impl std::ops::DerefMut for TrackedDock {')
owner+='\n'+definition(owner_source,'pub struct DockDragIdentity {')+'\n'+item(owner_source,'pub struct TrackedDockDrag {')+'\n'+item(owner_source,'impl TrackedDockDrag {')+'\n'+item(owner_source,'impl std::ops::Deref for TrackedDockDrag {')+'\n'+item(owner_source,'impl std::ops::DerefMut for TrackedDockDrag {')+'\n'+definition(owner_source,'struct DockViewInputs {')
owner+='\n'+definition(owner_source,'pub struct DockWindowPlanIdentity {')+'\n'+item(owner_source,'pub struct TrackedDockWindowPlan {')+'\n'+item(owner_source,'impl TrackedDockWindowPlan {')+'\n'+item(owner_source,'impl std::fmt::Debug for TrackedDockWindowPlan {')+'\n'+item(owner_source,'impl std::ops::Deref for TrackedDockWindowPlan {')+'\n'+item(owner_source,'impl std::ops::DerefMut for TrackedDockWindowPlan {')
shell_struct=item(owner_source,'pub struct ShellDockState {')
shell_default=item(owner_source,'impl Default for ShellDockState {')
shell_methods=item(owner_source,'impl ShellDockState {')
shell_stubs="""
mod semio_ui_wgpu_light { pub mod tree_window { pub struct TreeWindowServedMemory; } }
mod semio_ui_declaration { pub mod layout { pub struct WindowLayout; pub struct NamedLayout; } }
mod semio_framework { #[derive(Default)] pub struct ShellHookDriver; }
#[derive(Default,Clone,Copy)] struct PanelAnchorState;
#[derive(Default)] struct ShellDock;
struct DockSkeleton; struct PanelAnchor; struct DockInputIdentity;
#[derive(Default)] struct TreeWindowScheduler;
const DEFAULT_PANEL_WIDTH_PX:f32=300.0;
use std::collections::HashMap;
"""
shell_code='\nmod shell_owned { use super::*;\n'+shell_stubs+shell_struct+'\n'+owner+'\n'+shell_default+'\n'+shell_methods+'\nimpl TrackedDock { pub fn force_exhaustion_for_test(&mut self) { self.identity=None; } }\n}\n'
dock_default=item(types,'impl Default for DockState {').replace('empty_stack()', 'candidate::empty_stack()')
probe=(ticket/'canvas-dock-path-resumable-dec13.rs').read_text().replace('//!','//',1)+'\n'+(ticket/'canvas-dock-render-route-probe-dec13.rs').read_text().replace('//!','//',1)
body=('struct Theme; struct FontAtlas; use std::collections::HashMap;\n'+constant(types,'pub type DockPath')+'\n'+rect+'\n#[derive(Clone, Copy, Debug, PartialEq, Eq)] enum WindowStackCorner { TopLeft }\n'+records
    +'\nmod frame {\n'+view+'\n}\nuse frame::{WindowFrame,WindowFrameEdge};\n'+owner+'\n'+dock_default+'\n'
    +'mod candidate {use super::*;\n'+slot+'\n'+axis+'\n'+probe+'\n'+'\n'.join(aux)
    +'\nimpl DockState {\n'+'\n'.join(methods)+'\n}\n}\n'
    +'mod legacy {use super::*;use candidate::dock_axis_slots;\n'+old_solver+'\n}\n'+shell_code+fixture)

with TemporaryDirectory(dir=generated,prefix='dock-') as scratch:
    binary=Path(scratch)/('v.exe' if sys.platform=='win32' else 'v')
    fail=subprocess.run(['repo','tools','exec','--light','rustc','--','--edition=2024','--test','-A','dead_code','--cfg','feature="owner_borrow_check"','-','-o',str(binary)],input=body,text=True,capture_output=True)
    assert fail.returncode!=0 and ('E0506' in fail.stderr or 'E0502' in fail.stderr),fail.stderr
    field_fail=subprocess.run(['repo','tools','exec','--light','rustc','--','--edition=2024','--test','-A','dead_code','--cfg','feature="owner_field_check"','-','-o',str(binary)],input=body,text=True,capture_output=True)
    assert field_fail.returncode!=0 and 'E0616' in field_fail.stderr,field_fail.stderr
    print('Owner snapshot borrow and private field checks verified',flush=True)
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
