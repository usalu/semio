"""🧪 Exercise actual record sequence, typed projection and exact vector takeover."""
from pathlib import Path
import subprocess

ticket=Path(__file__).resolve().parent
from zipfile import ZipFile
with ZipFile(ticket/'🗑️generated/wgpu-canvas-paired-native-dec13.zip') as stage:
    native=next(n for n in stage.namelist() if n.endswith('🧺️typed-layers/🧷️native/🦀️.rs'))
    typed=next(n for n in stage.namelist() if n.endswith('🧺️typed-layers/🦀️.rs'))
    assert stage.read(native)==(ticket/'canvas-paired-native-producer-dec13.rs').read_bytes()
    assert stage.read(typed)==(ticket/'canvas-typed-layer-sequence-dec13.rs').read_bytes()+(ticket/'canvas-typed-layer-status-dec13.rs').read_bytes()
with ZipFile(ticket/'🗑️generated/wgpu-canvas-stable-sequence-owner-dec13.zip') as stage:
    native=next(n for n in stage.namelist() if n.endswith('🧺️typed-layers/🧷️native/🦀️.rs'))
    assert stage.read(native)==(ticket/'canvas-paired-native-producer-dec13.rs').read_bytes()+(ticket/'canvas-stable-sequence-owner-dec13.rs').read_bytes()
reuse=ticket/'check-canvas-record-parser-reuse-dec13.py'
reusesrc=reuse.read_text();ns={'__file__':str(reuse)}
exec(reusesrc[:reusesrc.index('\ntry:\n    subprocess.run(rust')],ns)
projection=ticket/'check-canvas-layer-projection-subset-dec13.py'
text=projection.read_text();peer={'__file__':str(projection)}
exec(text[:text.index('\nsource=')],peer)
source=ns['source']+'\nextern crate self as semio_renderer_wgpu_scene_state;\nuse sequence as canvas_record_sequence;\nuse serde::Deserialize;\nmod canvas2d_paint { use serde::Deserialize;\n'+peer['segment']+'\n}\n'+peer['face']+'\n'+''.join(peer['declaration'](n) for n in ['GumballConfig','ModelToLayer','GumballGestureActions'])+'\n'+peer['wire']+'\nmod projection { use super::*;\n'+(ticket/'canvas-layer-projection-subset-dec13.rs').read_text().split('\n',1)[1]+'\n}\npub use projection::{CanvasLayerProjection,CanvasLayerProjectionStep};\nmod layer_retirement { use super::*;\n'+(ticket/'canvas-layer-retirement-typed-gumball-dec13.rs').read_text().split('\n',1)[1]+'\n}\npub use layer_retirement::CanvasLayerRetirement;\nmod typed_sequence {\n'+(ticket/'canvas-typed-layer-sequence-dec13.rs').read_text()+(ticket/'canvas-typed-layer-status-dec13.rs').read_text()+'\n}\nuse typed_sequence as canvas_typed_layers;\nmod paired_helper {\n'+(ticket/'canvas-paired-native-producer-dec13.rs').read_text()+(ticket/'canvas-stable-sequence-owner-dec13.rs').read_text()+'\n}\nmod typed_sequence_tests { use super::*;\n'+(ticket/'check-canvas-paired-native-dec13.rs').read_text()+'\n}'
cache=ns['cache'];paths=ns['paths'];out=ns['generated']
paths+=['-L','dependency='+str(out/'vfr4')]
previous=(out/'vfr4'/'semio_s_artifact_draw_drawing_scene_mounted-exact.rsp').read_text().splitlines()
for a,b in zip(previous,previous[1:]):
    if a=='-L':paths.extend((a,b))
for package,h in [('serde','a902e48b691d4d54'),('serde_json','f02f1cc8e28e2438')]:
    base=cache/package/h/'out'/('lib'+package+'-'+h)
    for suffix in ('.rmeta','.rlib'):paths.extend(('--extern',package+'='+str(base)+suffix))
binary=out/'canvas-paired-native-test';rsp=out/'canvas-paired-native.rsp'
try:
    subprocess.run(ns['rust']+['--edition=2021','--crate-type=rlib','--crate-name=semio_framework_pack_json_core','-C','metadata=wgpurestartdec13','@'+str(ns['pack_rsp']),'-','-o',str(ns['library'])],input=ns['root_source'],text=True,check=True)
    rsp.write_text('\n'.join(paths)+'\n')
    subprocess.run(ns['rust']+['--edition=2024','--test','-A','dead_code','@'+str(rsp),'-','-o',str(binary)],input=source,text=True,check=True)
    subprocess.run([str(binary.resolve()),'--nocapture','paired_'],check=True)
finally:
    binary.unlink(missing_ok=True);rsp.unlink(missing_ok=True)
    for artifact in (ns['library'],ns['patched'],ns['pack_rsp']):artifact.unlink(missing_ok=True)
    ns['libdir'].rmdir()
