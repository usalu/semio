"""📏 Exercise the allocation-capacity retirement bound on actual staged layer code."""
from pathlib import Path
from zipfile import ZipFile
from hashlib import sha256
import subprocess,sys
ticket=Path(__file__).resolve().parent
out=ticket/'🗑️generated'
parent=out/'wgpu-mounted-canvas-read-charge-candidate-dec13.zip'
assert sha256(parent.read_bytes()).hexdigest()=='4a426bf08f6e488508a58889f4c101830c2800a07697b29823b37175e4a164c0'
with ZipFile(parent) as archive:
    name,= [name for name in archive.namelist() if name.endswith('editor-ink-gumball-and-canvas-layer-wire/🦀️.rs')]
    source=archive.read(name).decode()
def balanced(text,start):
    opening=text.index('{',start);depth=0
    for i in range(opening,len(text)):
        if text[i]=='{':depth+=1
        elif text[i]=='}':
            depth-=1
            if depth==0:return text[start:i+1]
    raise ValueError('unbalanced')
def item(text,needle):
    pos=text.index(needle);start=text.rfind('#[derive',0,pos)
    return balanced(text,start)
wire=source.split('//#region 🖌️CanvasLayerWire\n',1)[1].split('//#endregion 🖌️CanvasLayerWire',1)[0]
group=item(source,'pub struct CanvasGroup {')
config=item(source,'pub struct GumballConfig {')
model=item(source,'pub struct ModelToLayer {')
actions=item(source,'pub struct GumballGestureActions {')
meta=item(source,'pub struct GumballMeta {')
gumball=item(source,'pub enum CanvasGumballValue {')
gumball_impl=balanced(source,source.index("impl<'de> serde::Deserialize<'de> for CanvasGumballValue"))
retirement=source[source.index('use semio_framework_job::{RetainedCloneGrant, RetainedCloneProgress};'):source.index('mod bounded_layer_projection {')]
host=Path('🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🎨️paint/🦀️.rs').read_text()
segment=item(host,'pub struct ScenePathSegment {')
face_source=Path('🧰️framework/🔨️modules/🖱️ui/🔤️typography/🧩️component/🔠️text-faces-and-kerning/🦀️.rs').read_text()
face=item(face_source,'pub enum TextFace {')
stub='''extern crate self as semio_framework_job;
#[derive(Clone,Copy,Default)] pub struct RetainedCloneGrant {pub maximum_items:usize,pub maximum_copy_bytes:usize,pub maximum_capacity_bytes:usize,pub maximum_release_bytes:usize,pub maximum_depth:usize}
#[derive(Default)] pub struct RetainedCloneProgress {pub copied_items:usize,pub copied_bytes:usize,pub retained_capacity_bytes:usize,pub released_bytes:usize}
'''
body='\n'.join([stub,'use serde::Deserialize;', 'mod canvas2d_paint { use serde::Deserialize;',segment,'}',face,config,model,actions,meta,gumball,gumball_impl,wire,group,'mod retire { use super::*;',retirement,'} use retire::*;','mod quote {',(ticket/'canvas-layer-incremental-quote-dec13.rs').read_text(),'}',(ticket/'check-canvas-layer-incremental-quote-dec13.rs').read_text()])
src=out/'canvas-layer-incremental-quote-native.rs';binary=out/('canvas-layer-bound-native.exe' if sys.platform=='win32' else 'canvas-layer-bound-native');rsp=out/'canvas-layer-bound-native.rsp'
src.write_text(body)
base=Path('.cache/b/r/m/u/l/p43afb/debug/build').resolve()
serde_json,=(base/'serde_json/f02f1cc8e28e2438/out').glob('*.rlib');serde,=(base/'serde/a902e48b691d4d54/out').glob('*.rlib')
args=['--edition=2024','--test',str(src),'-o',str(binary),'--extern',f'serde_json={serde_json.with_suffix(".rmeta")}','--extern',f'serde={serde.with_suffix(".rmeta")}','--extern',f'serde_json={serde_json}','--extern',f'serde={serde}']
for d in sorted(base.glob('*/*/out')):
    if d.is_dir():args+=['-L','dependency='+str(d)]
rsp.write_text('\n'.join(args)+'\n')
try:
    subprocess.run(['repo','tools','exec','--light','rustc','--','@'+str(rsp)],check=True)
    subprocess.run([str(binary),'--test-threads=1','--nocapture'],check=True)
finally:
    src.unlink(missing_ok=True);binary.unlink(missing_ok=True);rsp.unlink(missing_ok=True)
