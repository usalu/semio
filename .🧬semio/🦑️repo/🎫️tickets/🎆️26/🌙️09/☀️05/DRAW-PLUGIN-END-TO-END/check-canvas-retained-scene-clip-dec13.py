"""🧪 Exercise the staged Canvas clip against the retained walk and SQLite."""
import ast
from hashlib import sha256
from pathlib import Path
import sqlite3
import subprocess
from zipfile import ZipFile

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
source = generated / "wgpu-mounted-canvas-scene-clip-candidate-dec13.zip"
assert sha256(source.read_bytes()).hexdigest() == "4da33f0ad36a907d648ab64df9885e1cecd78082b00b31a3e00dd5be80731b1e"

def read(archive, suffix):
    entry, = (name for name in archive.namelist() if name.endswith(suffix))
    return archive.read(entry).decode()

def cut(text, start, end):
    a = text.index(start)
    return text[a:text.index(end, a)]

with ZipFile(source) as archive:
    ui = read(archive, "🏁️ui-state-and-presented-input/🦀️.rs")
    mounted = read(archive, "🖱️scene-interaction/🦀️.rs")
    traversal = read(archive, "🚶️retained-paint-walk-and-hits/🦀️.rs")
    core = read(archive, "🌿️ui-tree-core-and-layout/🦀️.rs")
    slots = read(archive, "📨️scene_slots/🦀️.rs")
    consumer = read(archive, "🖥️frame-into-step-and-frame/🦀️.rs")
    painter = read(archive, "🔷️shape-fills-and-render/🦀️.rs")
    paint_order = read(archive, "🖼️scene-nodes-and-image-upload/🦀️.rs")

assert "frame.scene_node = visible.map(|clip|" in consumer
assert "slot.visible_rect = visible_rect;" in consumer
assert "let Some(rect) = self.painted_clip" in mounted
assert "let target = HitTarget { rect," in mounted
assert "if !payload.matches_primary_scene_geometry(bounds, clip)" in mounted
assert "const COMPLETE_GEOMETRY_AUTHORITY: bool = false;" in mounted
assert "painter.step(scene, ctx, slot.visible_rect)" in mounted
assert "CanvasPaintOrder::open(ctx.draw, clip)" in painter
assert "draw_canvas_infinite_grid(ctx.draw, viewport, inner, theme)" in painter

def fixture_values(names):
    previous = ticket / "check-canvas-candidate-scene-geometry-dec13.py"
    tree = ast.parse(previous.read_text())
    return {
        item.targets[0].id: ast.literal_eval(item.value)
        for item in tree.body
        if isinstance(item, ast.Assign) and isinstance(item.targets[0], ast.Name) and item.targets[0].id in names
    }

fixtures = fixture_values({"header", "modules", "body"})
header = fixtures["header"].replace("Clone,Copy,Debug,PartialEq", "Clone,Copy,Debug,Default,PartialEq").replace(
    "struct NodeFlags(bool);", "struct NodeFlags(u8);").replace("const SCROLLABLE:Self=Self(true);",
    "const SCROLLABLE:Self=Self(1); const CLIPS_CHILDREN:Self=Self(2);").replace(
    "self.0==flags.0", "self.0 & flags.0 == flags.0").replace(
    "struct Node {", "enum UiNode { Select(()), Other }\nstruct Node {\n    spec: (UiNode,),").replace(
    "struct State {scroll_offset:", "struct State {open:bool,scroll_offset:")
modules = fixtures["modules"].replace("        pub struct Slot", "        VISIBLE\n        pub struct Slot")
setup = fixtures["body"].split("#[test]", 1)[0].replace("NodeFlags(false)", "NodeFlags(0)").replace(
    "state:State{scroll_offset", "spec:(UiNode::Other,),state:State{open:false,scroll_offset")
parts = [
    header,
    cut(core, "    pub fn overlay_walk_origin", "    pub fn layout_publication_epoch").rsplit("\n    }", 1)[0] + "\n    }\n}\n",
    "mod semio_ui_wgpu_engine_surface {" + next(l for l in traversal.splitlines() if l.startswith("pub const RETAINED_PAINT_DEPTH_CREDITS")) + "}\n",
    cut(traversal, "#[derive(Clone, Copy)]\npub struct RetainedPaintVisit", "#[derive(Clone, Copy)]\npub enum RetainedPaintPhase"),
    modules.replace("SLOT_RECT", next(l for l in slots.splitlines() if "let rect = Rect::new(origin_x +" in l)).replace(
        "VISIBLE", cut(slots, "pub fn visible_scene_rect", "/// 🎞️ Retained producer-consumer")),
    cut(ui, "pub(super) fn retained_scene_visible_rect", "// #region engine").replace("pub(super) fn", "fn"),
    setup,
    """mod semio_ui_draw_contract {
        use super::Rect;
        #[derive(Default)]
        pub struct DrawList {pub stack:Vec<Rect>}
        impl DrawList {
            pub fn push_scissor(&mut self, r:Rect) {self.stack.push(r);}
            pub fn pop_scissor(&mut self) {self.stack.pop().unwrap();}
        }
    }
    mod canvas {
        use super::{Rect,semio_ui_draw_contract};
        ORDER
    }
    """.replace("ORDER", cut(paint_order, "pub(super) struct CanvasPaintOrder", "/// 🧩️ Whether React")),
    r"""
    #[test]
    fn retained_scroll_and_clip_agree_with_the_locked_candidate() {
        let mut tree=chain(4);
        tree.nodes[1].flags=NodeFlags::CLIPS_CHILDREN;
        tree.nodes[1].layout.as_mut().unwrap().width=12.;
        tree.nodes[2].flags=NodeFlags::SCROLLABLE;
        tree.nodes[2].state.scroll_offset=(2.,1.);
        let (bounds,clip)=primary_scene_paint_rect(&tree,3,VIEW).unwrap();
        assert_eq!(bits(bounds),bits(painted(&tree,3,VIEW).unwrap().0));
        assert_eq!(clip,Rect::new(9.,22.,9.,11.));
        assert_eq!(Some(clip),retained_scene_visible_rect(&tree,3,bounds,VIEW));

        tree.nodes[1].layout.as_mut().unwrap().width=8.;
        let (same_bounds,narrower)=primary_scene_paint_rect(&tree,3,VIEW).unwrap();
        assert_eq!(bits(bounds),bits(same_bounds));
        assert_eq!(narrower,Rect::new(9.,22.,5.,11.));
        let smaller=Rect{w:8.,h:7.,..VIEW};
        assert_eq!(primary_scene_paint_rect(&tree,3,smaller).unwrap().1,Rect::new(9.,22.,4.,4.));
        tree.nodes[1].layout.as_mut().unwrap().width=2.;
        assert!(primary_scene_paint_rect(&tree,3,VIEW).is_none());
    }
    #[test]
    fn invalid_or_empty_clip_never_creates_a_pointer_target() {
        use semio_ui_wgpu_hosting::scene_slots::visible_scene_rect;
        let bounds=Rect::new(8.,22.,10.,10.);
        assert_eq!(visible_scene_rect(bounds,VIEW,None),Some(bounds));
        for clip in [Rect::new(8.,22.,0.,12.), Rect::new(f32::NAN,0.,10.,10.),
                     Rect::new(18.,22.,10.,10.), Rect::new(f32::MAX,0.,f32::MAX,10.)] {
            assert!(visible_scene_rect(bounds,VIEW,Some(clip)).is_none());
        }
    }
    #[test]
    fn canvas_paint_order_keeps_the_visible_rect_after_layer_rollover() {
        let clip=Rect::new(9.,22.,5.,11.);
        let mut draw=semio_ui_draw_contract::DrawList::default();
        let outside=Rect::new(5.,19.,100.,70.);
        draw.push_scissor(outside);
        let mut order=canvas::CanvasPaintOrder::open(&mut draw,clip);
        for _ in 0..3 {
            order.vector();
            order.quad(&mut draw);
            assert_eq!(draw.stack.as_slice(),&[outside,clip]);
        }
        order.close(&mut draw);
        assert_eq!(draw.stack.as_slice(),&[outside]);
    }
    """
]

out = generated / "csc"
out.mkdir(exist_ok=True)
entry = out / "checks.rs"
entry.write_text("\n".join(parts))
binary = out / "checks"
subprocess.run(["repo","tools","exec","--light","rustc","--","--edition=2024","-Awarnings","--test",
                "-C","debuginfo=0",str(entry),"-o",str(binary)],check=True)
subprocess.run([str(binary)],check=True)
with sqlite3.connect(":memory:") as db:
    for right, view_right, view_bottom, expected in [(18,105,89,(9,22,9,11)), (14,105,89,(9,22,5,11)),
                                                    (14,13,26,(9,22,4,4)), (8,105,89,None)]:
        row=db.execute("""with r as (
          select max(9,5,6) x, max(22,19,21) y, min(39,?,?) r, min(34,33,?) b)
          select x,y,r-x,b-y from r where x<r and y<b""",(right,view_right,view_bottom)).fetchone()
        assert row == expected
print("SQLite independently checked four visibility cases")
