"""🧪 Exercise separately acquired mounted sources under original retained effects."""
from pathlib import Path
import json,sqlite3,subprocess,sys
from zipfile import ZipFile
ticket=Path(__file__).resolve().parent;out=ticket/'🗑️generated';case=json.loads((ticket/'canvas-mounted-source-acquire-cases-dec13.json').read_text())
with sqlite3.connect(':memory:') as db:
    ids=[row[0] for text in (case['base'],case['overlay']) for row in db.execute('select json_extract(value,"$.id") from json_each(?)',(text,))]
    assert ids==case['expectedIds'];assert db.execute('select json_extract(value,"$[0]") from json_each(?)',(case['raster'],)).fetchone()[0]==case['expectedAsset']
assert [item['id'] for text in (case['base'],case['overlay']) for item in json.loads(text)]==case['expectedIds']
stub='''extern crate self as semio_ui_retained_tree; pub mod tree { #[derive(Clone,Copy,Debug,PartialEq,Eq)] pub struct UiOverlayOriginWitness(pub u8); }
extern crate self as semio_ui_arena;extern crate self as ui_contract;extern crate self as semio_ui_declaration;extern crate self as semio_ui_wgpu_hosting;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub struct NodeId(pub u64);#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub struct UiNodeId(pub u64);
pub struct Canvas2dScene{pub layers_json:String,pub overlay_layers_json:Option<String>,pub raster_sources_json:Option<String>}
pub struct Component{pub canvas_2d:Option<Canvas2dScene>,pub component_kind:ui::SurfaceKind}
pub mod ui{pub use crate::Component as UiComponentSceneNode;#[derive(Clone,Copy,PartialEq,Eq)]pub enum SurfaceKind{Canvas2d,Other}}
pub mod scene_slots{use super::*;pub enum SlotContent<'a>{Scene(&'a Component),Image}pub struct SceneSlot<'a>{pub node:NodeId,pub document_id:Option<UiNodeId>,pub component_generation:u64,pub content_revision:u64,pub source_stamp:u64,pub tree_incarnation:u64,pub layout_epoch:u64,pub overlay_witness:tree::UiOverlayOriginWitness,pub content:SlotContent<'a>}}
'''
literal=lambda x:json.dumps(x,ensure_ascii=False)
constants='const BASE:&str='+literal(case['base'])+';const OVERLAY:&str='+literal(case['overlay'])+';const RASTER:&str='+literal(case['raster'])+';'
custody='--custody' in sys.argv
body=(out/'canvas-acquire-overlay-origin.rs').read_text().split('#[path = "🪪️pointer/🦀️.rs"]',1)[0]
if custody:
    with ZipFile(out/'wgpu-canvas-source-acquire-custody-dec13.zip') as archive:
        acquire,=(n for n in archive.namelist() if n.endswith('📥️source-acquire/🦀️.rs'))
        module,=(n for n in archive.namelist() if n.endswith('📤️custody/🦀️.rs'))
        body=archive.read(acquire).decode().split('#[path = "🪪️pointer/🦀️.rs"]',1)[0]
        body+='\npub mod custody {\n'+archive.read(module).decode()+'\n}\n'
source=stub+'\nmod acquire {\n'+body+'\n}\n'+constants+'\n'+(ticket/'check-canvas-overlay-origin-acquisition-dec13.rs').read_text()
if custody:
    source+=(ticket/'check-canvas-source-acquire-custody-dec13.rs').read_text()
cache=Path('.cache/b/r/m/u/l/p43afb/debug/build').resolve();paths=[]
for d in sorted(cache.glob('*/*/out')):
    if d.is_dir():paths+=['-L','dependency='+str(d)]
for name,h in [('job','f407eafd877c74fe'),('value','c2fd20ac28986b25')]:
    crate='semio_framework_'+name
    for ext in ('.rmeta','.rlib'):paths+=['--extern',crate+'='+str(cache/('semio-framework-'+name)/h/'out'/('lib'+crate+'-'+h+ext))]
stem='mounted-overlay-origin-acquire'
binary=out/(stem+('.exe' if sys.platform=='win32' else ''));rsp=out/(stem+'.rsp')
try:
    rsp.write_text('\n'.join(paths)+'\n');subprocess.run(['repo','tools','exec','--light','rustc','--','--edition=2024','--test','-A','dead_code','@'+str(rsp),'-','-o',str(binary)],input=source,text=True,check=True);subprocess.run([str(binary.resolve()),'--nocapture'],check=True)
finally:binary.unlink(missing_ok=True);rsp.unlink(missing_ok=True)
print('Python/SQLite',sqlite3.sqlite_version,'matched the three-lane fixture')
