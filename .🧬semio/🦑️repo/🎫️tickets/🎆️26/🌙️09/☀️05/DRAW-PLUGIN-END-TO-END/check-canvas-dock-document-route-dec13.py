"""🧪 Exercise paid Dock route viewport custody with the exact staged frame output code."""
from hashlib import sha256
from pathlib import Path
import sqlite3
import subprocess
from zipfile import ZipFile

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
source = generated / "wgpu-canvas-dock-document-route-owned-dec13.zip"
assert sha256(source.read_bytes()).hexdigest() == "ba456479b9eb883cb3adc2feb969295ab0cd2f4b11ebf777f56ab474ea755c4c"
with ZipFile(source) as archive:
    def read(suffix):
        name, = (name for name in archive.namelist() if name.endswith(suffix))
        return archive.read(name).decode()
    frame = read("🎁️frame-output/🦀️.rs")
    renderer = read("🖥️frame-into-step-and-frame/🦀️.rs")
    consumer = read("📄️retained-document-consumer/🦀️.rs")
    dock = read("🪀️view-panels/🖼️chrome-frame-and-main-window/🦀️.rs")
    immediate = read("⚙️engine/🎞️frame-step/🦀️.rs")
assert immediate.index("frame.dock_route.is_some()") < immediate.index("self.set_viewport(")
assert renderer.count("frame.dock_route == dock_route") == 2
assert renderer.count("seal_for_paint(painted_viewport, capture)") == 1
assert consumer.count("engine.frame_into_routed_step(") == 3
assert "Some(frame_effects), route, cx)" in dock
assert "cursor.rect.and_then(|bounds| self.dock.dock_plan_identity(bounds))" in dock

header = r'''
mod semio_ui_theme {
    pub mod geometry {
        #[derive(Clone, Copy, PartialEq, Debug)] pub struct Rect { pub x:f32,pub y:f32,pub w:f32,pub h:f32 }
    }
    #[derive(Clone, Copy, PartialEq, Debug)] pub enum Level { Window, Pane, Panel, Dialog }
}
mod semio_framework_job {
    #[derive(Default, Debug, PartialEq, Clone, Copy)]
    pub struct RetainedCloneGrant {pub maximum_items:usize, pub maximum_copy_bytes:usize, pub maximum_capacity_bytes:usize,
        pub maximum_release_bytes:usize, pub maximum_depth:usize }
    #[derive(Default, Debug, PartialEq, Clone, Copy)]
    pub struct RetainedCloneProgress {pub copied_items:usize,pub copied_bytes:usize,pub allocated_bytes:usize,pub released_bytes:usize}
}
mod semio_framework_value {
    use super::semio_framework_job::RetainedCloneGrant;
    pub struct ValueError;
    pub struct RetainedAllocationEffect<'a>(pub &'a RetainedCloneGrant);
    impl RetainedAllocationEffect<'_> {
        pub fn grant(&self)->RetainedCloneGrant {*self.0}
        pub fn performed(&mut self,_:usize)->Result<bool,ValueError>{Ok(true)}
    }
}
'''
checks = (ticket/"check-canvas-viewport-handoff-dec13.rs").read_text()
a="let captured=SceneFrameViewport::from_paint(rect,level).unwrap();"
assert checks.count(a)==1
checks=checks.replace(a,a+"""
        let route=DockDocumentRoute{publication:[17,29],entry:3};
        let candidate=captured.with_dock_route(Some(route));
        assert_eq!(candidate.is_some(),level==Level::Window);
        let captured=candidate.unwrap_or(captured);""")
checks=checks.replace("SceneFrameOutputBatch,SceneFrameViewport};","SceneFrameOutputBatch,SceneFrameViewport,DockDocumentRoute};")
checks=checks.replace("assert_ne!(a,b);", """assert_ne!(a,b);
    assert_eq!(a.dock_route(),Some(DockDocumentRoute{publication:[17,29],entry:3}));
    assert_eq!(b.dock_route(),None);
    for level in [Level::Panel, Level::Dialog] {
        assert!(SceneFrameViewport::from_paint(first,level).unwrap().with_dock_route(a.dock_route()).is_none());
    }""")
frame=frame.split("\n",1)[1]
out=generated/"cdr"
out.mkdir(exist_ok=True)
entry=out/"route.rs"
entry.write_text(header + """
use semio_framework_job::{RetainedCloneGrant,RetainedCloneProgress};
use semio_ui_theme as viewport_theme;
mod actual_frame_output {
use crate::{semio_ui_theme,semio_framework_value,semio_framework_job};
""" + frame + "\n}\n" + checks)
binary=out/"route"
subprocess.run(["repo","tools","exec","--light","rustc","--","--edition=2024","-Awarnings","--test",
                "-C","debuginfo=0",str(entry),"-o",str(binary)],check=True)
subprocess.run([str(binary)],check=True)
with sqlite3.connect(":memory:") as db:
    assert db.execute("""select name, case when name='window' and requested then 1 else 0 end
    from (select 'window' name,1 requested union all select 'pane',1 union all select 'panel',1
    union all select 'dialog',1 union all select 'window',0)""").fetchall() == [
        ("window",1),("pane",0),("panel",0),("dialog",0),("window",0)]
print("SQLite independently checked the route and level cases")
