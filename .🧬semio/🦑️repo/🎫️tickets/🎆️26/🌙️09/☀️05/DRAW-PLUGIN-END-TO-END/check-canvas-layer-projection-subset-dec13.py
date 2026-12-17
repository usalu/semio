"""🧪 Compare bounded first fields with the actual staged Canvas wire and Serde."""
from pathlib import Path
from zipfile import ZipFile
import json, sqlite3, subprocess, sys

ticket=Path(__file__).resolve().parent;out=ticket/'🗑️generated'
schema=json.loads((ticket/'canvas-layer-projection-subset-dec13.json').read_text())
assert schema['fields']['groups']=='array-of-group-objects-maximum-four'
raw='{"kind":"path","id":"p1","visible":false,"groups":[{"id":"g","opacity":0.5,"blendMode":"multiply"}],"segments":[{"kind":"move","to":[1,2]},{"kind":"arc","to":[3,4],"rx":2,"ry":3,"largeArc":true,"sweep":false}]}'
with sqlite3.connect(':memory:') as oracle:
    assert oracle.execute("select json_extract(?,'$.kind'),json_extract(?,'$.id'),json_extract(?,'$.visible'),json_array_length(?,'$.groups'),json_extract(?,'$.groups[0].blendMode'),json_extract(?,'$.segments[1].to[1]'),json_extract(?,'$.segments[1].largeArc')",(raw,)*7).fetchone()==('path','p1',0,1,'multiply',4,1)
    assert json.loads(raw)['kind']=='path'
with ZipFile(out/'wgpu-group-scopes-dec13.zip') as archive:
    name,=[n for n in archive.namelist() if n.endswith('editor-ink-gumball-and-canvas-layer-wire/🦀️.rs')]
    full=archive.read(name).decode()
    wire=full.split('//#region 🖌️CanvasLayerWire\n')[1].replace('pub gumball: Option<serde_json::Value>,','pub gumball: CanvasGumballValue,')+'\n'+(ticket/'typed-canvas-gumball-dec13.rs').read_text().split('\n',1)[1]
def declaration(name):
    position=full.index('pub struct '+name);start=full.rfind('#[derive',0,position);end=full.index('}',position)+1
    return full[start:end]
host=Path('🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🎨️paint/🦀️.rs').read_text()
marker='#[derive(Clone, Debug, Default, Deserialize, PartialEq)]\n#[serde(rename_all = "camelCase")]\npub struct ScenePathSegment'
segment=marker+host.split(marker,1)[1].split('\n}',1)[0]+'\n}'
face_source=Path('🧰️framework/🔨️modules/🖱️ui/🔤️typography/🧩️component/🔠️text-faces-and-kerning/🦀️.rs').read_text()
marker='#[derive(Clone, Copy, Debug, Default, Hash, PartialEq, Eq, serde::Serialize, serde::Deserialize)]\npub enum TextFace'
face=marker+face_source.split(marker,1)[1].split('\n}',1)[0]+'\n}\nimpl TextFace { '+face_source.split('pub fn from_catalog_family',1)[1].split('pub fn family',1)[0].join(['pub fn from_catalog_family',''])+' }'
source='use serde::Deserialize;\nmod canvas2d_paint { use serde::Deserialize;\n'+segment+'\n}\n'+face+'\n'+''.join(declaration(n) for n in ['GumballConfig','ModelToLayer','GumballGestureActions'])+'\n'+wire+'\nmod canvas_record_cursor {\n'+(ticket/'canvas-record-span-cursor-dec13.rs').read_text()+'\n}\nmod bridge {\n'+(ticket/'canvas-borrowed-record-grammar-dec13.rs').read_text()+'\n}\nmod projection { use super::*;\n'+(ticket/'canvas-layer-projection-subset-dec13.rs').read_text().split('\n',1)[1]+'\n}\nmod layer_retirement { use super::*;\n'+(ticket/'canvas-layer-retirement-typed-gumball-dec13.rs').read_text().split('\n',1)[1]+'\n}\n'+(ticket/'check-canvas-layer-projection-subset-dec13.rs').read_text()
cache=Path('.cache/b/r/m/u/l/p43afb/debug/build').resolve();paths=[]
for d in sorted(cache.glob('*/*/out')):
    if d.is_dir(): paths+=['-L','dependency='+str(d)]
paths+=['-L','dependency='+str(out/'vfr4')]
previous=(out/'vfr4'/'semio_s_artifact_draw_drawing_scene_mounted-exact.rsp').read_text().splitlines()
for a,b in zip(previous,previous[1:]):
    if a=='-L':paths += [a,b]
for package,h in [('semio-framework-job','f407eafd877c74fe'),('semio-framework-value','c2fd20ac28986b25'),('semio-framework-value-native-owned','60f3ce116c20ef50'),('semio-framework-pack-json','e52503d150e39288'),('serde','a902e48b691d4d54'),('serde_json','f02f1cc8e28e2438')]:
    crate=package.replace('-','_');base=cache/package/h/'out'/('lib'+crate+'-'+h)
    for suffix in ('.rmeta','.rlib'): paths+=['--extern',crate+'='+str(base)+suffix]
binary=out/('layer-projection.exe' if sys.platform=='win32' else 'layer-projection');rsp=out/'layer-projection.rsp'
try:
    rsp.write_text('\n'.join(paths)+'\n')
    subprocess.run(['repo','tools','exec','--light','rustc','--','--edition=2024','--test','-A','dead_code','@'+str(rsp),'-','-o',str(binary)],input=source,text=True,check=True)
    subprocess.run([str(binary.resolve()),'--nocapture'],check=True)
finally:binary.unlink(missing_ok=True);rsp.unlink(missing_ok=True)
print('Focused fixture matched Python and SQLite',sqlite3.sqlite_version)
