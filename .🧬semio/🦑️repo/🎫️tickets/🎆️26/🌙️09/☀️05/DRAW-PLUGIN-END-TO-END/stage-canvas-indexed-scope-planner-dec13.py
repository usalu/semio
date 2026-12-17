"""🧩 Stage the compact planner against guarded Canvas scene source."""
from pathlib import Path
from hashlib import sha256
from difflib import unified_diff
from zipfile import ZipFile
import json
import subprocess

ticket=Path(__file__).resolve().parent;generated=ticket/'🗑️generated'
archive_path=generated/'wgpu-group-scopes-dec13.zip'
with ZipFile(archive_path) as archive:
    wire_name,=[name for name in archive.namelist() if name.endswith('editor-ink-gumball-and-canvas-layer-wire/🦀️.rs')]
    wire=archive.read(wire_name).decode()
assert 'pub enum CanvasScopeError' in wire and 'pub groups: Vec<CanvasGroup>' in wire
root=Path('🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🎨️scene-canvas2d/🦀️.rs')
state=Path('🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/🗃️scene-state/🦀️.rs')
root_base=root.read_text();state_base=state.read_text()
root_candidate=root_base+'\nmod indexed_scope_planner {\n'+(ticket/'canvas-indexed-scope-planner-dec13.rs').read_text().split('\n',1)[1]+'\n}\npub use indexed_scope_planner::{CanvasGroupIndex, CanvasCompactScopeOp, CanvasIndexedPlanError, CanvasIndexedPlanStep, CanvasIndexedScopePlanner};\n'
needle='    CanvasGradientStopJson, CanvasImageFieldJson, CanvasLayer, CanvasStrokeJson, CanvasTextFieldJson,\n'
assert state_base.count(needle)==1
state_candidate=state_base.replace(needle,needle+'    CanvasGroup, CanvasScopeError,\n')
patch=''.join(unified_diff(root_base.splitlines(keepends=True),root_candidate.splitlines(keepends=True),fromfile=str(root),tofile=str(root)))
patch+=''.join(unified_diff(state_base.splitlines(keepends=True),state_candidate.splitlines(keepends=True),fromfile=str(state),tofile=str(state)))
(ticket/'canvas-indexed-scope-planner-dec13.patch').write_text(patch)
guard={'dependency':{'path':str(archive_path),'sha256':sha256(archive_path.read_bytes()).hexdigest()},'bases':{str(root):sha256(root.read_bytes()).hexdigest(),str(state):sha256(state.read_bytes()).hexdigest()}}
(ticket/'canvas-indexed-scope-planner-guard-dec13.json').write_text(json.dumps(guard,ensure_ascii=False,indent=2)+'\n')
for index,body in enumerate((root_candidate,state_candidate)):
    source=generated/f'canvas-indexed-scope-parse-{index}.rs';source.write_text(body)
    try:subprocess.run(['repo','tools','exec','--light','rustc','--','--edition=2024','-Zunpretty=ast-tree',str(source)],check=True,stdout=subprocess.DEVNULL)
    finally:source.unlink(missing_ok=True)
print('Canvas indexed planner: guarded source paths passed Rust parsing')
