"""🧪 Exercise the staged Shell retained motion route with fixed input and dispatch ports."""
from hashlib import sha256
from pathlib import Path
import sqlite3
import subprocess
from zipfile import ZipFile

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
archive = generated / "wgpu-canvas-captured-motion-routing-dec13.zip"
assert sha256(archive.read_bytes()).hexdigest() == "a71cf6b831cb97ae7042491eec6b0c1eea1addd7a4bc5bbaa0d9cf6ba7729c3a"
with ZipFile(archive) as staged:
    route = next(n for n in staged.namelist() if n.endswith("🕹️input/🖱️pointer-input/🦀️.rs"))
    caller = next(n for n in staged.namelist() if n.endswith("🔑️key-and-move/🦀️.rs"))
    shell = staged.read(caller).decode()
    source = staged.read(route).decode()

begin = source.index("    pub fn route_retained_pointer_move(")
end = source.index("    /// 👋️ Retires the retained body's hover", begin)
method = source[begin:end]
start = shell.index("        let captured = semio_renderer_wgpu_ui_engine::retained_ui_engine::retained_pointer_capture_window(pointer_id);")
end = shell.index("        } else {", start)
assert method.count("retained_pointer_capture_window") == 0
assert shell[start:end].count("retained_pointer_capture_window") == 1
assert "route_retained_pointer_move(pointer_id, x, y, input, captured);" in shell[start:end]

cases = [
    (None, "first", None, ("first",), "first"),
    ("first", "first", None, ("first",), "first"),
    ("first", "second", None, ("first", "second"), "second"),
    ("first", "second", "first", ("first",), "first"),
    ("first", "second", "missing", ("first", "second"), "second"),
    ("first", None, None, ("first",), None),
    ("missing", None, None, (), None),
]
with sqlite3.connect(":memory:") as db:
    for old, hit, captured, events, hover in cases:
        row = db.execute("""
        with raw(old, hit, captured) as (values (?, ?, ?)),
             target(old, current) as (
                select old, coalesce(case when captured != 'missing' then captured end, hit) from raw
             )
        select case when old is not current and old != 'missing' then old end, current from target
        """, (old, hit, captured)).fetchone()
        assert tuple(v for v in row if v is not None) == events and row[1] == hover

header = r'''
use std::{alloc::{GlobalAlloc, Layout, System}, cell::{Cell, RefCell}, marker::PhantomData};
struct Observer;
thread_local! {
    static ALLOCATIONS: Cell<usize> = const { Cell::new(0) };
    static SENT: RefCell<[(u8,f32,f32);2]> = const { RefCell::new([(0,0.,0.);2]) };
    static COUNT: Cell<usize> = const { Cell::new(0) };
}
unsafe impl GlobalAlloc for Observer {
    unsafe fn alloc(&self,l: Layout)->*mut u8 {let _=ALLOCATIONS.try_with(|n|n.set(n.get()+1)); unsafe {System.alloc(l)} }
    unsafe fn dealloc(&self,p:*mut u8,l:Layout) { unsafe {System.dealloc(p,l)} }
}
#[global_allocator] static OBSERVER:Observer=Observer;
mod ui_render { #[derive(Clone,Copy)] pub struct PointerId(pub u64); }
mod semio_ui_wgpu_events { pub enum UiEvent { PointerMove{x:f32,y:f32,modifiers:()} } }
mod semio_renderer_wgpu_ui_engine { pub mod retained_ui_engine {
    use super::super::*;
    pub fn dispatch_ui_pointer_event(window:&str, pointer:ui_render::PointerId,event:semio_ui_wgpu_events::UiEvent,_:&mut InputState<ActionDescriptor>) {
        assert_eq!(pointer.0,7);
        let semio_ui_wgpu_events::UiEvent::PointerMove{x,y,modifiers:()}=event;
        let i=COUNT.get(); COUNT.set(i+1);
        SENT.with_borrow_mut(|events|events[i]=(if window=="first" {1} else {assert_eq!(window,"second");2},x,y));
    }
}}
#[derive(Clone,Copy)] struct Rect { x:f32,y:f32 }
struct ActionDescriptor;
struct InputState<T> {hit:Option<&'static str>, reads:Cell<usize>, mark:PhantomData<T>}
impl<T> InputState<T> {
    fn hit_at(&self,_:f32,_:f32)->Option<&&'static str>{self.reads.set(self.reads.get()+1);self.hit.as_ref()}
}
fn retained_event_modifiers(_: &InputState<ActionDescriptor>) {}
struct ShellInput {retained_hover_window:Option<String>}
impl ShellInput {
    fn retained_window_body_rect(&self,id:&str)->Option<Rect>{
        match id {"first"=>Some(Rect{x:3.,y:5.}),"second"=>Some(Rect{x:30.,y:50.}),_=>None}
    }
    fn retained_hit_window(&self,hit:&&str)->Option<(String, Rect)>{Some((hit.to_string(),self.retained_window_body_rect(hit)?))}
'''
import json
def option(value):
    return "None" if value is None else "Some(" + json.dumps(value) + ")"
rows = []
for old,hit,captured,events,hover in cases:
    rows.append("(" + ",".join([option(old),option(hit),option(captured),"&["+",".join(map(json.dumps,events))+"]",option(hover)]) + ")")
tail = r'''
#[test]
fn sends_previous_then_current_on_transition_and_uses_local_coordinates(){
    for (old,hit,captured,events,hover) in CASES {
        COUNT.set(0);
        let mut shell=ShellInput{retained_hover_window:old.map(str::to_owned)};
        let mut input=InputState{hit,reads:Cell::new(0),mark:PhantomData};
        shell.route_retained_pointer_move(ui_render::PointerId(7),43.,67.,&mut input,captured.map(str::to_owned));
        assert_eq!(shell.retained_hover_window.as_deref(),hover);
        assert_eq!(COUNT.get(),events.len());
        assert_eq!(input.reads.get(),usize::from(captured!=Some("first")));
        for (i,event) in events.iter().enumerate() {
            let expected=if *event=="first" {(1,40.,62.)}else{(2,13.,17.)};
            assert_eq!(SENT.with_borrow(|sent|sent[i]),expected);
        }
    }
}
#[test]
fn stable_capture_reuses_the_hover_string_and_does_not_read_hit_registry(){
    let mut shell=ShellInput{retained_hover_window:Some("first".into())};
    let mut input=InputState{hit:Some("second"),reads:Cell::new(0),mark:PhantomData};
    let capture=Some("first".to_owned());
    let owner=shell.retained_hover_window.as_ref().unwrap().as_ptr();
    let before=ALLOCATIONS.get();
    shell.route_retained_pointer_move(ui_render::PointerId(7),43.,67.,&mut input,capture);
    assert_eq!(ALLOCATIONS.get(),before);
    assert_eq!(input.reads.get(),0);
    assert_eq!(shell.retained_hover_window.as_ref().unwrap().as_ptr(),owner);
}
'''
const = "const CASES:[(Option<&str>,Option<&str>,Option<&str>,&[&str],Option<&str>);"+str(len(cases))+"]=["+",".join(rows)+"];\n"
out=generated/"cmr"
out.mkdir(exist_ok=True)
entry=out/"route.rs"
entry.write_text(header+method+"}\n"+const+tail)
binary=out/"route"
subprocess.run(["repo","tools","exec","--light","rustc","--","--edition=2024","-Awarnings","--test",
                "-C","debuginfo=0",str(entry),"-o",str(binary)],check=True)
subprocess.run([str(binary)],check=True)
print("SQLite independently checked",len(cases),"routing sequences")
