from pathlib import Path
from zipfile import ZipFile
import json,sqlite3,subprocess,sys

custody='--custody' in sys.argv

ticket=Path(__file__).resolve().parent
reuse=ticket/'check-canvas-record-parser-reuse-dec13.py'
text=reuse.read_text();ns={'__file__':str(reuse)}
prefix=text[:text.index('\ntry:\n    subprocess.run(rust')].replace('libdir=generated/"json-restart-lib"',('libdir=generated/"json-bridge-custody-lib"' if custody else 'libdir=generated/"json-bridge-lib"'))
exec(prefix,ns)
projection=ticket/'check-canvas-layer-projection-subset-dec13.py';text=projection.read_text();peer={'__file__':str(projection)};exec(text[:text.index('\nsource=')],peer)
with ZipFile(ns['generated']/'wgpu-canvas-raster-source-pairs-dec13.zip') as z:
    cursor=z.read(next(n for n in z.namelist() if n.endswith('🧮️canvas-layer-records/🦀️.rs'))).decode()
    pairs=z.read(next(n for n in z.namelist() if n.endswith('🖼️canvas-raster-sources/🦀️.rs'))).decode()
original=(ticket/'canvas-record-span-cursor-dec13.rs').read_text();assert ns['source'].count(original)==1
source=ns['source'].replace(original,cursor)+'\nextern crate self as semio_renderer_wgpu_scene_state;\nuse sequence as canvas_record_sequence;\nuse serde::Deserialize;\nmod canvas2d_paint { use serde::Deserialize;\n'+peer['segment']+'\n}\n'+peer['face']+'\n'+''.join(peer['declaration'](n) for n in ['GumballConfig','ModelToLayer','GumballGestureActions'])+'\n'+peer['wire']+'\nmod projection { use super::*;\n'+(ticket/'canvas-layer-projection-subset-dec13.rs').read_text().split('\n',1)[1]+'\n}\npub use projection::{CanvasLayerProjection,CanvasLayerProjectionStep};\nmod layer_retirement { use super::*;\n'+(ticket/'canvas-layer-retirement-typed-gumball-dec13.rs').read_text().split('\n',1)[1]+'\n}\npub use layer_retirement::CanvasLayerRetirement;\n'
source+='mod canvas_typed_layers {\n'+(ticket/'canvas-typed-layer-sequence-dec13.rs').read_text()+(ticket/'canvas-typed-layer-status-dec13.rs').read_text()+'\n}\nmod canvas_paired_native {\n'+(ticket/'canvas-paired-native-producer-dec13.rs').read_text()+(ticket/'canvas-stable-sequence-owner-dec13.rs').read_text()+'\n}\n'
source+='mod canvas_raster_sources {\n'+pairs+'\n}\nmod canvas_raster_source_sort {\n'+(ticket/'canvas-raster-source-sort-dec13.rs').read_text()+'\n}\nmod canvas_raster_source_sequence {\n'+(ticket/'canvas-raster-source-sequence-dec13.rs').read_text()+(ticket/'canvas-raster-sequence-status-dec13.rs').read_text()+'\n}\nmod canvas_raster_paired_native {\n'+(ticket/'canvas-raster-paired-native-dec13.rs').read_text()+'\n}\n'
source+='''mod canvas_mounted_source_acquire { #[derive(Clone,Copy,Debug)] pub struct CanvasMountedSourceClaim {pub node:u64,pub document:u64,pub window_generation:u64,pub document_generation:u64,pub component_generation:u64,pub content_revision:u64} pub struct CanvasMountedSourceBundle {pub claim:CanvasMountedSourceClaim,pub base:Option<String>,pub overlay:Option<String>,pub raster:Option<String>} }
'''
capture=ns['generated']/'draw-wire-capture-dec13'
source+='const VIEWER_LAYERS:&str='+json.dumps((capture/'layers.json').read_text())+';const VIEWER_RASTER:&str='+json.dumps((capture/'raster.json').read_text())+';\n'
bridge=(ticket/'canvas-source-sequence-bridge-dec13.rs').read_text()
if custody:
    with ZipFile(ns['generated']/'wgpu-canvas-source-bridge-custody-dec13.zip') as archive:
        path,=(n for n in archive.namelist() if n.endswith('🌉️source-bridge/🦀️.rs'))
        bridge=archive.read(path).decode()
source+='mod bridge {\n'+bridge+'\n}\nmod bridge_tests {use super::*; use semio_framework_value::{ValueError,RetainedWorkPoll};\n'+(ticket/'check-canvas-source-sequence-bridge-dec13.rs').read_text()+'\n}'
with sqlite3.connect(':memory:') as db:
    assert db.execute('select json_extract(value,"$.id") from json_each(?)',('[{"id":"base"}]',)).fetchone()[0]=='base'
    assert db.execute('select json_extract(value,"$[0]") from json_each(?)',('[["asset","source"]]',)).fetchone()[0]=='asset'
out=ns['generated'];stem='canvas-source-bridge-custody' if custody else 'canvas-source-bridge';binary=out/(stem+'-test');rsp=out/(stem+'.rsp');cache=ns['cache'];ns['paths']+=['-L','dependency='+str(out/'vfr4')]
previous=(out/'vfr4'/'semio_s_artifact_draw_drawing_scene_mounted-exact.rsp').read_text().splitlines()
for a,b in zip(previous,previous[1:]):
    if a=='-L':ns['paths']+=['-L',b]
for package,h in [('serde','a902e48b691d4d54'),('serde_json','f02f1cc8e28e2438')]:
    base=cache/package/h/'out'/('lib'+package+'-'+h)
    for suffix in ('.rmeta','.rlib'):ns['paths']+=['--extern',package+'='+str(base)+suffix]
try:
    subprocess.run(ns['rust']+['--edition=2021','--crate-type=rlib','--crate-name=semio_framework_pack_json_core','-C','metadata=wgpurestartdec13','@'+str(ns['pack_rsp']),'-','-o',str(ns['library'])],input=ns['root_source'],text=True,check=True)
    rsp.write_text('\n'.join(ns['paths'])+'\n');subprocess.run(ns['rust']+['--edition=2024','--test','-A','dead_code','@'+str(rsp),'-','-o',str(binary)],input=source,text=True,check=True);subprocess.run([str(binary.resolve()),'--nocapture','bridge_tests'],check=True)
finally:
    binary.unlink(missing_ok=True);rsp.unlink(missing_ok=True)
    for artifact in (ns['library'],ns['patched'],ns['pack_rsp']):artifact.unlink(missing_ok=True)
    ns['libdir'].rmdir()
