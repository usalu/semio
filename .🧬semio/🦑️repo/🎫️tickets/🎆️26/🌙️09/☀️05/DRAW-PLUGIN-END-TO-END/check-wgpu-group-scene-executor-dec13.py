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
main = '\nuse std::{cell::RefCell,rc::Rc};\n#[derive(Default,Debug)] struct Trace { events: Vec<String>, published: bool }\nstruct Candidate { trace: Rc<RefCell<Trace>>, fail: Option<usize>, step: usize }\nimpl Candidate {\n fn event(&mut self, label: String) -> Result<(), &\'static str> {\n  self.step += 1; self.trace.borrow_mut().events.push(label);\n  if self.fail == Some(self.step) { Err("denied") } else { Ok(()) }\n }\n}\nimpl CanvasCandidate for Candidate {\n type Mark=u64; type Error=&\'static str;\n fn begin(&mut self, s:&CanvasScope, serial:u64)->Result<u64,Self::Error> {\n  self.event(format!("+{:?}:{serial}",s.identity))?; Ok(serial)\n }\n fn paint(&mut self, i:usize, isolated:bool)->Result<(),Self::Error> { self.event(format!("p:{i}:{isolated}")) }\n fn end(&mut self, mark:u64)->Result<(),Self::Error> { self.event(format!("-{mark}")) }\n fn finish(&mut self)->Result<(),Self::Error> { self.event("finish".into()) }\n fn publish(mut self)->Result<(),Self::Error> {\n  self.event("publish".into())?; self.trace.borrow_mut().published=true; Ok(())\n }\n}\nfn run(ops:&[CanvasScopeOp], fail:Option<usize>)->(Result<(),CanvasExecuteError<&\'static str>>,Rc<RefCell<Trace>>) {\n let trace=Rc::new(RefCell::new(Trace::default()));\n let candidate=Candidate{trace:trace.clone(),fail,step:0};\n (execute_canvas_candidate(candidate,ops,8),trace)\n}\nfn main() {\n let layers:Vec<CanvasLayer>=serde_json::from_str(r#"[{"id":"a","kind":"rect","groups":[{"id":"g","opacity":1.0,"blendMode":"multiply"}]},{"id":"b","kind":"rect","opacity":0.5,"groups":[{"id":"g","opacity":1.0,"blendMode":"multiply"}]}]"#).unwrap();\n let ops=canvas_scope_plan(&layers,8).unwrap();\n let (result,trace)=run(&ops,None); assert!(result.is_ok());\n assert_eq!(trace.borrow().events,vec!["+Group(\\"g\\"):1","p:0:false","+Layer(1):2","p:1:true","-2","-1","finish","publish"]);\n assert!(trace.borrow().published);\n for step in 1..=8 { let (result,trace)=run(&ops,Some(step)); assert_eq!(result,Err(CanvasExecuteError::Candidate("denied"))); assert!(!trace.borrow().published); assert_eq!(trace.borrow().events.len(),step); }\n let bad=vec![CanvasScopeOp::Begin(CanvasScope{identity:CanvasScopeIdentity::Group("g".into()),opacity:1.,blend_mode:"normal".into()}),CanvasScopeOp::End(CanvasScopeIdentity::Layer(0))];\n let (result,trace)=run(&bad,None); assert_eq!(result,Err(CanvasExecuteError::InvalidPlan)); assert!(!trace.borrow().published);\n let (result,trace)=run(&ops,None); assert!(result.is_ok()); assert!(trace.borrow().published);\n println!("scope execution: ordered publication, eight denial points, mismatch passed");\n}\n'
body = '\n'.join(['use serde::Deserialize;', 'mod canvas2d_paint { use serde::Deserialize;', segment, '}', face, wire, (ticket / 'wgpu-group-scopes-dec13.rs').read_text(), (ticket / 'wgpu-group-scene-executor-dec13.rs').read_text().replace('//! 🧭 Execute an already validated canvas scope plan into one disposable candidate.', ''), main])
out = generated / 'wgse'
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
