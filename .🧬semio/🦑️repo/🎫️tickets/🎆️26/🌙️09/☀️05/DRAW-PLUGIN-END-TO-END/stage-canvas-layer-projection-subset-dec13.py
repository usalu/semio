"""🧩 Produce a source-guarded patch over the staged grouped peer, without applying it."""
from pathlib import Path
from hashlib import sha256
from difflib import unified_diff
from zipfile import ZipFile
import json, runpy

ticket=Path(__file__).resolve().parent
with ZipFile(ticket/'🗑️generated'/'wgpu-group-scopes-dec13.zip') as archive:
    manifest=json.loads(archive.read('stage.json'))
    def peer(suffix):
        name,=[n for n in archive.namelist() if n.endswith(suffix)]
        path=Path(name.removeprefix('tree/'));return path,archive.read(name).decode()
    wire,wire_text=peer('editor-ink-gumball-and-canvas-layer-wire/🦀️.rs')
    root,root_text=peer('🎯️targets/🧊️wgpu/🗃️scene-state/🦀️.rs')
for path in (wire,root):
    assert sha256(path.read_bytes()).hexdigest()==manifest['bases'][str(path)],path
typed=runpy.run_path(str(ticket/'stage-typed-canvas-gumball-dec13.py'))
wire_text=typed['wire_candidate'];root_text=typed['state_candidate']
code=(ticket/'canvas-layer-projection-subset-dec13.rs').read_text().split('\n',1)[1]
wire_next=wire_text+'\nmod bounded_layer_projection {\n    use super::*;\n'+code+'\n}\npub use bounded_layer_projection::{CanvasLayerProjection, CanvasLayerProjectionStep};\n'
needle='    CanvasGradientStopJson, CanvasImageFieldJson, CanvasLayer, CanvasStrokeJson, CanvasTextFieldJson,\n'
assert root_text.count(needle)==1
root_next=root_text.replace(needle,needle+'    CanvasLayerProjection, CanvasLayerProjectionStep,\n')
patch=''.join(''.join(unified_diff(before.splitlines(True),after.splitlines(True),fromfile='a/'+str(path),tofile='b/'+str(path))) for path,before,after in [(wire,wire_text,wire_next),(root,root_text,root_next)])
(ticket/'canvas-layer-projection-subset-dec13.patch').write_text(patch)
guard={'peer_stage':manifest['id'],'bases':{str(path):manifest['bases'][str(path)] for path in (wire,root)},'peer_hashes':{str(wire):sha256(wire_text.encode()).hexdigest(),str(root):sha256(root_text.encode()).hexdigest()},'patch_sha256':sha256(patch.encode()).hexdigest()}
(ticket/'canvas-layer-projection-subset-guard-dec13.json').write_text(json.dumps(guard,indent=2,ensure_ascii=False)+'\n')
