"""🧪 Follow exact staged ScenePan routing through chords and independent pointer owners."""
from hashlib import sha256
import json
from pathlib import Path
import sqlite3
import subprocess
from zipfile import ZipFile

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
child = generated / "wgpu-canvas-scene-pan-button-owner-dec13.zip"
assert sha256(child.read_bytes()).hexdigest() == "80f2a9b482adff2f4428dc0f66cf24124202cefbcd9ebef6f132afa77559c8a0"
with ZipFile(child) as z:
    def source(suffix):
        name, = (name for name in z.namelist() if name.endswith(suffix))
        return z.read(name).decode()
    bridge = source("📕️close-scene-pointer-and-dispatch/🦀️.rs")
    introspection = source("🔬️introspection-queries/🦀️.rs")
    shell = source("🍱️view-chrome/🖱️pointer-input/🦀️.rs")
    engine = source("⚙️engine/📣️dispatch-and-overlay-api/🦀️.rs")
assert shell.index("match route_retained_scene_pan_button") < shell.index("if !down && self.input.chrome_pointer_owner")
assert shell.index("return self.as_pointer().route_retained_pointer_press") < shell.index("if button == 2")
assert "self.as_pointer().handle_pointer_cancel_for(pointer_id, input);" in shell
assert engine.count("dispatch_scene_only_press(tree, root, pointer_id, &event, expected)") == 1
assert "router.capture_pointer_id() != Some(pointer_id)" in engine

previous = (ticket / "check-wgpu-scene-router-veto-dec13r4.py").read_text()
previous = previous.replace('n=next(n for n in z.namelist() if "accessibility-and-pointer-dispatch" in n)',
    'router_zip=ZipFile(g/"wgpu-canvas-scene-pan-button-owner-dec13.zip")\nn=next(n for n in router_zip.namelist() if "accessibility-and-pointer-dispatch" in n)')
previous = previous.replace("s=z.read(n).decode(); a=s.index(\"    pub fn pointer_down_matches_scene\")",
                            "s=router_zip.read(n).decode(); a=s.index(\"    pub fn pointer_down_matches_scene\")",1)
previous = previous.replace("PointerUp, PointerMove", "PointerUp {button:PointerButton}, PointerMove")
previous = previous.replace("&UiEvent::PointerUp", "&UiEvent::PointerUp{button:PointerButton::Primary}")
previous = previous.replace("let mv=UiEvent::PointerMove",
    """assert!(r.press_origin.is_none());
 assert_eq!(r.dispatch_pointer(&mut tree,NodeId(0),99,&secondary).len(),0);
 assert_eq!(r.dispatch_pointer(&mut tree,NodeId(0),99,&UiEvent::PointerUp{button:PointerButton::Secondary}).len(),0);
 assert_eq!(r.dispatch_pointer(&mut tree,NodeId(0),100,&UiEvent::PointerUp{button:PointerButton::Primary}).len(),0);
 assert!(r.has_scene_pan_capture());
 let mv=UiEvent::PointerMove""")
previous = previous.replace('g/"rv.rs"; binary=g/"rv-bin"', 'g/"cbt"/"router.rs"; binary=g/"cbt"/"router"')
(generated / "cbt").mkdir(exist_ok=True)
exec(compile(previous, "check-scene-pan-physical-buttons.py", "exec"), {"__file__": __file__})

def between(text, first, last):
    a = text.index(first)
    return text[a:text.index(last, a)]

case_rows = json.loads((ticket / "canvas-scene-pan-button-cases-dec13.json").read_text())
with sqlite3.connect(":memory:") as db:
    for captures, pointer, down, button, hit, expected, reads in case_rows:
        actual = db.execute("""
        WITH captures AS (SELECT json_extract(value,'$[0]') window,json_extract(value,'$[1]') pointer FROM json_each(?)),
             input AS (SELECT ? pointer, ? down, ? button, ? hit),
             own AS (SELECT window FROM captures,input WHERE captures.pointer=input.pointer)
        SELECT CASE WHEN EXISTS(SELECT 1 FROM own) THEN
                        CASE WHEN NOT down AND button=0 THEN 'release:'||(SELECT window FROM own) ELSE 'ignore' END
                    WHEN EXISTS(SELECT 1 FROM captures WHERE window=hit) THEN 'ignore' ELSE 'ordinary' END,
               NOT EXISTS(SELECT 1 FROM own) AND EXISTS(SELECT 1 FROM captures)
          FROM input
        """, (json.dumps(captures),pointer,down,button,hit)).fetchone()
        assert actual == (expected, reads), (actual, expected, reads)
print("SQLite independently checked", len(case_rows), "physical button and cross-window cases", flush=True)

joined=[]
for captures, pointer, down, button, hit, expected, reads in case_rows:
    fields=[f'&[{",".join(f"({json.dumps(window)},{owner})" for window,owner in captures)}]', str(pointer),json.dumps(down),str(button),
        "None" if hit is None else f"Some({json.dumps(hit)})",json.dumps(expected),str(reads)]
    joined.append("(" + ",".join(fields) + ")")
header=r'''
use std::cell::{Cell, RefCell};
mod ui_render { pub struct PointerId(pub u64); }
struct Router { owner: Option<u64> }
impl Router {
 fn has_scene_pan_capture(&self)->bool { self.owner.is_some() }
 fn capture_pointer_id(&self)->Option<u64> { self.owner }
}
struct Window { presented_ready:bool, closing:Option<u8>, presented_router:Router }
struct Windows(Vec<(&'static str,Window)>);
impl Windows {
 fn ids(&self)->impl Iterator<Item=&&'static str> { self.0.iter().map(|(id,_)|id) }
 fn get(&self,window:&str)->Option<&Window> { self.0.iter().find(|(id,_)|*id==window).map(|(_,window)|window) }
}
struct Ui {windows:Windows}
thread_local! { static UI_ENGINE:RefCell<Ui>=const {RefCell::new(Ui {windows:Windows(Vec::new())})}; }
impl Ui {
'''
methods = between(introspection, "    pub fn presented_scene_pan_capture_owner", "    pub fn any_pointer_capture")
glue = between(bridge, "pub enum RetainedScenePanButtonRoute", "/// 📐️ The SOLVED content height")
body = r'''
fn main() {
 for (captures, pointer, down, button, hit, expected, reads) in CASES {
  UI_ENGINE.with_borrow_mut(|ui| ui.windows=Windows(captures.iter().map(|(name,owner)|
      (*name,Window {presented_ready:true,closing:None,presented_router:Router{owner:Some(*owner)}})).collect()));
  let steps=Cell::new(0);
  let result=route_retained_scene_pan_button(ui_render::PointerId(pointer),down,button,|| {
     steps.set(steps.get()+1);
     hit.map(str::to_owned)
  });
  let label=match result {
   RetainedScenePanButtonRoute::Ordinary=>"ordinary".into(),
   RetainedScenePanButtonRoute::Ignore=>"ignore".into(),
   RetainedScenePanButtonRoute::Release(window)=>format!("release:{window}"),
  };
  assert_eq!(label,expected);
  assert_eq!(steps.get(),reads);
 }
 println!("{} staged button-route cases passed",CASES.len());
}
'''
units = f"const CASES: [(&[(&str,u64)],u64,bool,i16,Option<&str>,&str,usize); {len(joined)}] = [\n" + ",\n".join(joined) + "\n];"
out = generated / "cbt"
entry = out / "buttons.rs"
binary = out / "buttons"
entry.write_text(header + methods + "\n}\n" + glue + units + body)
subprocess.run(["repo","tools","exec","--light","rustc","--","--edition=2024","-Awarnings",str(entry),"-o",str(binary)],check=True)
subprocess.run([str(binary)],check=True)
