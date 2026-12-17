"""🧩 Stage typed group wire and planner over the reconciled shared-frame candidate."""
from pathlib import Path
from zipfile import ZipFile, ZIP_DEFLATED
from hashlib import sha256
import json

ticket = Path(__file__).resolve().parent
source = ticket / '🗑️generated/wgpu-shared-frame-reconciled-dec13.zip'
assert sha256(source.read_bytes()).hexdigest() == '5ef9190f4ad344c2152a348249f98f8f15c85974e571c5064623d7869c994c70'
with ZipFile(source) as archive:
    data = {n: archive.read(n) for n in archive.namelist()}
manifest = json.loads(data['stage.json'])
manifest['id'] = 'wgpu-group-scopes-dec13'
manifest['title'] = 'Plan WGPU Canvas Group Scopes'
wire, = [n for n in data if n.endswith('editor-ink-gumball-and-canvas-layer-wire/🦀️.rs')]
state, = [n for n in data if n.endswith('🗃️scene-state/🦀️.rs')]
text = data[wire].decode()
marker = '    pub blend_mode: Option<String>,\n'
assert text.count(marker) == 1
text = text.replace(marker, marker + '    #[serde(default)]\n    pub groups: Vec<CanvasGroup>,\n')
text += '\n' + (ticket / 'wgpu-group-scopes-dec13.rs').read_text()
data[wire] = text.encode()
text = data[state].decode()
marker = '    CanvasGradientStopJson, CanvasImageFieldJson, CanvasLayer, CanvasStrokeJson, CanvasTextFieldJson,\n'
assert text.count(marker) == 1
text = text.replace(marker, marker + '    canvas_scope_plan, CanvasGroup, CanvasScope, CanvasScopeError, CanvasScopeIdentity, CanvasScopeOp,\n')
data[state] = text.encode()
data['stage.json'] = json.dumps(manifest, ensure_ascii=False).encode()
out = ticket / '🗑️generated/wgpu-group-scopes-dec13.zip'
with ZipFile(out, 'w', ZIP_DEFLATED) as archive:
    for name, value in data.items(): archive.writestr(name, value)
print(out, sha256(out.read_bytes()).hexdigest())
