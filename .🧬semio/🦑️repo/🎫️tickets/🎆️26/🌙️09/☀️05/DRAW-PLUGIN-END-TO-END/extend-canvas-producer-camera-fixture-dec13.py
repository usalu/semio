"""🧪 Link the original mounted producer's real camera path to its real decoded scope."""
from pathlib import Path

def with_camera(body, pointer_port, ticket, archive, member, tests):
    pointer = member(archive, "📥️source-acquire/🪪️pointer/🦀️.rs")
    camera = member(archive, "📥️source-acquire/🪪️pointer/📷️camera/🦀️.rs")
    body = body.replace(pointer_port, "pub mod pointer {\n" + pointer.replace(
        '#[path = "📷️camera/🦀️.rs"]\npub mod camera;', "pub mod camera {\n" + camera + "\n}") + "\n}")
    acceptance = member(archive, "🎬️canvas-frame-acceptance/🦀️.rs")
    preparation = member(archive, "🎬️canvas-frame-acceptance/🧰️preparation/🦀️.rs")
    acceptance = acceptance.replace('#[path = "🧰️preparation/🦀️.rs"]\nmod preparation;',
                                    "mod preparation {\n" + preparation + "\n}")
    scene = member(archive, "🤝️handoff/📷️scene/🦀️.rs")
    state = (ticket / "check-wgpu-canvas-scene-acceptance-dec13.rs").read_text().split("fn owner(", 1)[0]
    state = state.replace("use acceptance::*;", "pub use acceptance::*;")
    state = state.replace("use std::cell::{Cell, RefCell};", "use std::cell::RefCell;")
    state = state.replace("pub enum SurfaceKind { Canvas2d }", "")
    state = state.replace("pub struct Viewport { x: f32, y: f32, zoom: f32 }",
                          "pub struct Viewport { pub x: f32, pub y: f32, pub zoom: f32 }")
    state = state.replace("#[derive(Clone, Copy, Debug, PartialEq, Eq)]\n\n\nmod element_contracts", "mod element_contracts")
    state = state.replace("const SCENE_SURFACE_ID_BYTE_CAPACITY", "pub const SCENE_SURFACE_ID_BYTE_CAPACITY")
    state = state.replace("    camera_dispatch_controller_id: Option<String>,",
                          "    camera_dispatch_controller_id: Option<String>,\n    pending_canvas_camera_deadline: Option<f64>,")
    begin = state.index("mod element_contracts {")
    end = state.index("use element_contracts::ScenePointerTarget;", begin) + len("use element_contracts::ScenePointerTarget;")
    state = state[:begin] + """pub mod element_contracts {
    use crate::{NodeId, UiNodeId, SurfaceKind, tree::NodeKey};
    #[derive(Clone, Debug, PartialEq, Eq)]
    pub struct ScenePointerTarget {
        pub document_id: UiNodeId, pub host_id: String, pub window_id: String, pub surface_id: String,
        pub kind: SurfaceKind, pub node: NodeId, pub key: NodeKey, pub window_generation: u64,
        pub component_generation: u64,
    }
    impl ScenePointerTarget {
        pub fn same_component_host(&self, other: &Self) -> bool { self == other }
    }
}
pub use element_contracts::ScenePointerTarget;""" + state[end:]
    framing = member(archive, "📷️framing/🦀️.rs") if any(
        name.endswith("📷️framing/🦀️.rs") for name in archive.namelist()
    ) else (Path.cwd() / "🧰️framework/🔨️modules/🖱️ui/🎬️scene/📷️framing/🦀️.rs").read_text()
    state += "\nmod acceptance {\n" + acceptance + "\n}\nmod framing {\n" + framing.split("#[cfg(test)]", 1)[0] + "\n}"
    state += """
extern crate self as semio_renderer_wgpu_contracts;
extern crate self as semio_ui_retained_tree;
use ui::SurfaceKind;
pub mod tree {
    #[derive(Clone, Debug, PartialEq, Eq)]
    pub enum NodeKey { Explicit(String), Positional(u32, u32) }
}
"""
    start = body.index("pub struct CanvasSceneUpdate{")
    end = body.index("pub struct CanvasGroupPainter{", start)
    body = body[:start] + state + "\n" + body[end:]
    body = body.replace("#[derive(Clone,Copy)]pub struct Viewport;", "")
    body = body.replace("pub struct Rect {pub size:u32}", "pub struct Rect {pub w:f32,pub h:f32}")
    body = body.replace("#[derive(Clone,Copy,Debug,PartialEq,Eq)]\npub struct Rect", "#[derive(Clone,Copy,Debug,PartialEq)]\npub struct Rect")
    body = body.replace("pub struct Canvas {pub layers_json:", "pub struct Canvas {pub camera_x:f64,pub camera_y:f64,pub zoom:f64,pub framing:Option<super::framing::Canvas2dFraming>,pub layers_json:")
    body = body.replace("pub struct UiComponentSceneNode {pub component_kind:", "pub struct UiComponentSceneNode {pub host_id:String,pub surface_id:String,pub controller_id:String,pub component_kind:")
    body = body.replace("SceneSlot<'a>{pub node:", "SceneSlot<'a>{pub key:&'a crate::tree::NodeKey,pub node:")
    body = body.replace("pub held:Option<CanvasGroupPainter>}", "pub held:Option<CanvasGroupPainter>,pub camera:Option<CanvasSceneUpdate>}")
    body = body.replace("update.take().unwrap();", "output.camera=update.take();")
    start = body.index("pub mod scene_prepare {")
    body = body[:start] + "pub mod scene_prepare {\n" + scene + "\n}\n}\n"
    tests = tests.replace("Rect{size:0}", "Rect{w:0.0,h:0.0}").replace("Rect{size:120}", "Rect{w:120.0,h:120.0}")
    tests = tests.replace("ui::UiComponentSceneNode{component_kind:", 'ui::UiComponentSceneNode{host_id:"canvas".into(),surface_id:"surface".into(),controller_id:"camera".into(),component_kind:')
    tests = tests.replace("canvas_2d:Some(ui::Canvas{", "canvas_2d:Some(ui::Canvas{camera_x:91.0,camera_y:94.0,zoom:1.0,framing:Some(framing::Canvas2dFraming{revision:19,bounds:[10.0,20.0,40.0,70.0],padding:10.0}),")
    tests = tests.replace("let slot=SceneSlot{node:", 'let key=tree::NodeKey::Explicit("drawing".into());\n    let slot=SceneSlot{key:&key,node:')
    tests = tests.replace("    assert!(producer.terminal_is_empty());", """    let mut camera=output.camera.take().unwrap();
    assert_eq!(camera.revision,Some(19));
    assert_eq!(camera.controller.as_deref(),Some("camera"));
    let v=camera.viewport;
    println!("Mounted camera {} {} {}",v.x,v.y,v.zoom);
    for _ in 0..32 {
        if camera.next_close_demand().is_none(){break;}
        job.turn(STOCK,|cx|{
            let (result,work)=cx.with_original_source_effect(STOCK,|_,effect|{
                assert!(effect.performed(1)?);
                Ok::<_,semio_framework_value::ValueError>(camera.close_step(effect.grant()).unwrap())
            })?.unwrap();
            let progress=result?;
            semio_framework_job::receive_original_retained_work::<semio_framework_value::ValueError>(cx,
                semio_framework_value::RetainedWorkOutcome{result:Ok(semio_framework_value::RetainedCloneStep::Progress(progress)),work})?;
            Ok(())
        }).unwrap();
    }
    assert!(camera.next_close_demand().is_none());
    assert!(producer.terminal_is_empty());""",1)
    return body, tests
