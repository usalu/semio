"""🧪 Exercise staged ScenePan admission, rollback and release under a full queue."""
from hashlib import sha256
from pathlib import Path
import sqlite3
import subprocess
from zipfile import ZipFile

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
child = generated / "wgpu-canvas-scene-pan-admission-dec13.zip"
assert sha256(child.read_bytes()).hexdigest() == "3ef8589059fea02070d4b6ade02edf9503269eeffe60a7a90a201ac782c9e023"
with ZipFile(child) as z:
    def source(suffix):
        name, = (name for name in z.namelist() if name.endswith(suffix))
        return z.read(name).decode()
    bridge = source("📕️close-scene-pointer-and-dispatch/🦀️.rs")
    commands = source("📋️receipts-drop-and-clipboard/🦀️.rs")
    intents = source("🎬️scene-intents-and-clipboard/🦀️.rs")

def between(text, first, last):
    a = text.index(first)
    return text[a:text.index(last, a)]

assert commands.index(".check_push(window_id, &host_id)") < commands.index("claim_scene_pointer_owner(target, pointer_id)")
assert "admitted_pan |= pan.is_some() && queued;" in commands
assert "engine.presented_scene_pan_capture(window_id) == Some((pointer_id.0, pan.node))" in bridge

body = (ticket / "canvas-read-only-press-native-dec13.rs").read_text()
def once(before, after):
    global body
    assert body.count(before) == 1, (before, body.count(before))
    body = body.replace(before, after, 1)

once("pub enum BoundedActionFault { Structure, ItemCredits }", "pub enum BoundedActionFault { Structure, ItemCredits, StringCredits }")
once("        PointerLeave,", "        PointerLeave,\n        PointerCancel,")
once("reflected_hit: Option<Hit>, dispatches: u32", "reflected_hit: Option<Hit>, dispatches: u32, capture: Option<(u64,NodeId)>")
once("dispatches: 0,", "dispatches: 0, capture:None,")
once("    fn driver_drag(&self) {}",
     """    fn driver_drag(&self) {}
    fn presented_scene_pan_capture(&self, _: &str) -> Option<(u64,NodeId)> { self.capture }
    fn presented_scene_pan_capture_owner(&self, _: &str) -> Option<u64> { self.capture.map(|(owner,_)|owner) }""")
once("""        CHECKED.set(CHECKED.get()+1);
        self.dispatch_pointer_event(window_id,pointer,event)""",
     """        CHECKED.set(CHECKED.get()+1);
        let commands=self.dispatch_pointer_event(window_id,pointer,event);
        if commands.iter().any(|command|matches!(command,UiCommand::Scene{..})) {self.capture=Some((pointer,expected));}
        commands""")
once("""    fn dispatch_pointer_event(&mut self, _: &str, _:u64, _:UiEvent) -> Vec<UiCommand> {
        self.dispatches += 1;
        std::mem::take(&mut self.next_commands)
    }""",
     """    fn dispatch_pointer_event(&mut self, _: &str, _:u64, event:UiEvent) -> Vec<UiCommand> {
        if matches!(event,UiEvent::PointerCancel) {
            self.capture=None;
            ROLLBACKS.set(ROLLBACKS.get()+1);
            return Vec::new();
        }
        if matches!(event,UiEvent::PointerUp {button:PointerButton::Primary,..}) {self.capture=None;}
        self.dispatches += 1;
        std::mem::take(&mut self.next_commands)
    }""")
once("const SCENE_INTENT_ID_BYTES: usize = 256;", """const SCENE_INTENT_ID_BYTES: usize = 256;
const SCENE_INTENT_CAPACITY: usize = 256;
fn cancel_scene_pointer(pointer: ui_render::PointerId, _: &mut Input) {
    PENDING_CANCELS.set(PENDING_CANCELS.get()+1);
    release_scene_pointer(pointer);
}
mod semio_renderer_wgpu_scene_render {
    use super::*;
    pub fn cancel_canvas_pointer_gesture_for(_: ui_render::PointerId, _: &mut Input) {
        LIVE_CANCELS.set(LIVE_CANCELS.get()+1);
    }
}""")
once("struct IntentSink { entries: Vec<(NodeId, SceneIntentEvent)> }", "struct IntentSink { entries: Vec<(NodeId, SceneIntentEvent)>, len:usize }")
once("impl IntentSink {", "impl IntentSink {\n" + between(intents, "    pub fn check_push", "    pub fn push("))
once("""    fn push(&mut self, _:u64, _:u64, _:Option<ui_render::PointerId>, _: &str, _: &str,""",
     """    fn push(&mut self, _:u64, _:u64, _:Option<ui_render::PointerId>, window: &str, host: &str,""")
once("self.entries.push((node,event)); Ok(())", "self.check_push(window,host)?; self.entries.push((node,event)); self.len+=1; Ok(())")
once("    static CHECKED:", """    static ROLLBACKS: Cell<u32> = const { Cell::new(0) };
    static PENDING_CANCELS: Cell<u32> = const { Cell::new(0) };
    static LIVE_CANCELS: Cell<u32> = const { Cell::new(0) };
    static CHECKED:""")
once("pan: Option<(usize, ReadOnlyCanvasPanPress<'_>)>, input: &mut Input) {",
     "pan: Option<(usize, ReadOnlyCanvasPanPress<'_>)>, input: &mut Input) -> bool {\n        let mut admitted=false;")
once("                    apply_scene_ui_command_with_canvas_pan(window_id, *node, *kind, Rect, event, 1, pointer_id, pan, input);",
     "                    admitted |= apply_scene_ui_command_with_canvas_pan(window_id, *node, *kind, Rect, event, 1, pointer_id, pan, input) && pan.is_some();")
once("        }\n    }\n    SCENE_COMMAND", "        }\n        admitted\n    }\n    SCENE_COMMAND")
once('    SCENE_INTENTS.with_borrow_mut(|q| q.entries.clear());',
     '    SCENE_INTENTS.with_borrow_mut(|q| *q=IntentSink::default()); ROLLBACKS.set(0); PENDING_CANCELS.set(0); LIVE_CANCELS.set(0);')
once("INTENT\n", between(intents, "#[derive(Clone, Copy)]", "pub struct SceneInteractionIntent"))
once("    WITNESS\n", between(commands, "#[derive(Clone, Copy)]\npub(super) struct ReadOnlyCanvasPanPress", "pub(super) fn apply_ui_commands_with_canvas_pan"))
once("    SCENE_COMMAND\n", between(commands, "pub fn pointer_button_code", "/// 🎬️") + between(commands, "fn apply_scene_ui_command_with_canvas_pan", "//#endregion RetainedEngineCutover"))
once(" DISPATCH }", "\n" + between(bridge, "pub fn dispatch_presented_ui_pointer_event", "//#endregion RetainedEngineCutover") + "}")

body += r'''
#[test]
fn refused_read_only_press_releases_only_its_provisional_router_capture() {
    let press=prepare(SurfaceKind::Canvas2d,"transformMove",1,"owned",PointerButton::Primary,2.);
    SCENE_INTENTS.with_borrow_mut(|queue|queue.len=SCENE_INTENT_CAPACITY);
    let mut input=Input::new();
    pointer_dispatch::dispatch_presented_read_only_canvas_press("owned",ui_render::PointerId(5),press,&mut input);
    assert_eq!(input.errors,&[Fault::ItemCredits]);
    assert_eq!(ROLLBACKS.get(),1);
    assert!(CLAIMED.get().is_none());
    UI_ENGINE.with_borrow(|engine|assert!(engine.capture.is_none()));
    SCENE_INTENTS.with_borrow(|queue|assert!(queue.entries.is_empty()));
}
#[test]
fn full_release_queue_retires_pending_and_started_canvas_operations() {
    let press=prepare(SurfaceKind::Canvas2d,"transformMove",1,"owned",PointerButton::Primary,2.);
    let pointer=ui_render::PointerId(5);
    let mut input=Input::new();
    pointer_dispatch::dispatch_presented_read_only_canvas_press("owned",pointer,press,&mut input);
    assert_eq!(CLAIMED.get(),Some(1));
    assert_eq!(ROLLBACKS.get(),0);
    SCENE_INTENTS.with_borrow_mut(|queue|queue.len=SCENE_INTENT_CAPACITY);
    let release=UiEvent::PointerUp { x:2., y:3., button:PointerButton::Primary, modifiers:EventModifiers };
    UI_ENGINE.with_borrow_mut(|engine|engine.next_commands=vec![UiCommand::Scene{window_id:"owned",node:1,kind:SurfaceKind::Canvas2d,event:release}]);
    pointer_dispatch::dispatch_presented_ui_pointer_event("owned",pointer,release,&mut input);
    assert_eq!(input.errors,&[Fault::ItemCredits]);
    assert_eq!((PENDING_CANCELS.get(),LIVE_CANCELS.get()),(1,1));
    assert!(CLAIMED.get().is_none());
    UI_ENGINE.with_borrow(|engine|assert!(engine.capture.is_none()));
}
'''
existing = (ticket / "canvas-read-only-press-cases-dec13.json").read_text()
import json
rows = json.loads(existing)
literal = "".join("(" + ",".join(json.dumps(value) for value in row) + "),\n" for row in rows)
body += "const CASES: [(&str, &str, &str, u32, &str, &str, bool, bool, bool, bool, u32, u32); " + str(len(rows)) + "] = [\n" + literal + "];\n"

with sqlite3.connect(":memory:") as db:
    observed = db.execute("""SELECT button, saturated, button='down' AND saturated, button='up' AND saturated
        FROM (SELECT 'down' button,1 saturated UNION ALL SELECT 'up',1 UNION ALL SELECT 'down',0 UNION ALL SELECT 'up',0)""").fetchall()
    assert observed == [("down",1,1,0),("up",1,0,1),("down",0,0,0),("up",0,0,0)]
print("SQLite independently checked the admission and release policy", flush=True)

out = generated / "cpa"
out.mkdir(exist_ok=True)
entry = out / "bridge.rs"
binary = out / "bridge"
entry.write_text(body)
subprocess.run(["repo","tools","exec","--light","rustc","--","--edition=2024","-Awarnings","--test",
                "-C","debuginfo=0",str(entry),"-o",str(binary)],check=True)
subprocess.run([str(binary)],check=True)
