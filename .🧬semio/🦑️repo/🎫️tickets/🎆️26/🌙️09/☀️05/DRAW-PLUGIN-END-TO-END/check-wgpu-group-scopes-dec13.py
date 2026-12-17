"""🧪 Exercise the staged production CanvasLayer wire and scope planner against neutral cases."""
from pathlib import Path
from zipfile import ZipFile
from hashlib import sha256
import json
import subprocess
import sys

ticket = Path(__file__).resolve().parent
generated = ticket / '🗑️generated'
archive = generated / 'wgpu-shared-frame-reconciled-dec13.zip'
assert sha256(archive.read_bytes()).hexdigest() == '5ef9190f4ad344c2152a348249f98f8f15c85974e571c5064623d7869c994c70'
with ZipFile(archive) as source:
    name, = [n for n in source.namelist() if n.endswith('editor-ink-gumball-and-canvas-layer-wire/🦀️.rs')]
    wire = source.read(name).decode().split('//#region 🖌️CanvasLayerWire\n')[1]
marker = '    pub blend_mode: Option<String>,\n'
assert wire.count(marker) == 1
wire = wire.replace(marker, marker + '    #[serde(default)]\n    pub groups: Vec<CanvasGroup>,\n')
host = Path('🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🎨️paint/🦀️.rs').read_text()
segment = host.split('#[derive(Clone, Debug, Default, Deserialize, PartialEq)]\n#[serde(rename_all = "camelCase")]\npub struct ScenePathSegment', 1)[1].split('\n}', 1)[0]
segment = '#[derive(Clone, Debug, Default, Deserialize, PartialEq)]\n#[serde(rename_all = "camelCase")]\npub struct ScenePathSegment' + segment + '\n}'
face = Path('🧰️framework/🔨️modules/🖱️ui/🔤️typography/🧩️component/🔠️text-faces-and-kerning/🦀️.rs').read_text()
face = face.split('#[derive(Clone, Copy, Debug, Default, Hash, PartialEq, Eq, serde::Serialize, serde::Deserialize)]\npub enum TextFace', 1)[1].split('\n}', 1)[0]
face = '#[derive(Clone, Copy, Debug, Default, Hash, PartialEq, Eq, serde::Serialize, serde::Deserialize)]\npub enum TextFace' + face + '\n}'
main = r'''
fn label(id: &CanvasScopeIdentity) -> String {
    match id { CanvasScopeIdentity::Group(id) => format!("g:{id}"), CanvasScopeIdentity::Layer(i) => format!("l:{i}") }
}
fn main() {
    let input: serde_json::Value = serde_json::from_slice(&std::fs::read(std::env::args().nth(1).unwrap()).unwrap()).unwrap();
    for case in input["cases"].as_array().unwrap() {
        let result = match serde_json::from_value::<Vec<CanvasLayer>>(case["layers"].clone()) {
            Err(_) => Err("Wire".to_owned()),
            Ok(layers) => canvas_scope_plan(&layers, case["maxDepth"].as_u64().unwrap_or(32) as usize).map(|ops| ops.iter().map(|op| match op {
                CanvasScopeOp::Begin(s) => format!("+{}:{}:{}", label(&s.identity), s.opacity, s.blend_mode),
                CanvasScopeOp::Paint(i) => format!("p:{i}"),
                CanvasScopeOp::End(id) => format!("-{}", label(id)),
            }).collect::<Vec<_>>()).map_err(|e| format!("{e:?}")),
        };
        if case["error"].is_string() { assert_eq!(result.unwrap_err(), case["error"].as_str().unwrap(), "{}", case["name"]); }
        else { assert_eq!(serde_json::to_value(result.unwrap()).unwrap(), case["expected"], "{}", case["name"]); }
    }
    println!("{} typed scope cases passed", input["cases"].as_array().unwrap().len());
}
'''
body = '\n'.join(['use serde::Deserialize;', 'mod canvas2d_paint { use serde::Deserialize;', segment, '}', face, wire, (ticket / 'wgpu-group-scopes-dec13.rs').read_text(), main])
out = generated / 'wgs'
out.mkdir(exist_ok=True)
entry = out / 'w.rs'
entry.write_text(body)
cached = generated / 'vfr4'
base = Path('.cache/b/r/m/u/l/p43afb/debug/build')
serde_json, = (base / 'serde_json/f02f1cc8e28e2438/out').glob('*.rlib')
serde, = (base / 'serde/a902e48b691d4d54/out').glob('*.rlib')
args = ['--edition=2024', '-L', f'dependency={cached}', str(entry), '-o', str(out / ('w.exe' if sys.platform == 'win32' else 'w')), '--extern', f'serde_json={serde_json.with_suffix(".rmeta")}', '--extern', f'serde={serde.with_suffix(".rmeta")}', '--extern', f'serde_json={serde_json}', '--extern', f'serde={serde}']
previous = (cached / 'semio_s_artifact_draw_drawing_scene_mounted-exact.rsp').read_text().splitlines()
for a, b in zip(previous, previous[1:]):
    if a == '-L': args.extend((a, b))
rsp = out / 'w.rsp'
rsp.write_text('\n'.join(args) + '\n')
subprocess.run(['repo', 'tools', 'exec', '--light', 'rustc', '--', '@' + str(rsp)], check=True)
subprocess.run([str(out / ('w.exe' if sys.platform == 'win32' else 'w')), str(ticket / 'wgpu-group-scopes-cases-dec13.json')], check=True)
