"""🧪 Keep only the WGPU storage ports isolated in the mounted producer diagnostic."""

def with_handoff(body, handoff, ticket):
    scene = body[body.index("pub mod scene_prepare {"):]
    body = body[:body.index("pub mod scene_prepare {")]
    start = body.index("mod handoff {")
    body = body[:start] + "mod handoff {\n" + handoff.split('#[path = "📷️scene/🦀️.rs"]', 1)[0] + scene
    start = body.index("pub struct CanvasMountedHandoffTarget")
    end = body.index("mod indexed_scope_planner", start)
    ports = (ticket / "check-canvas-mounted-handoff-dec13.rs").read_text()
    ports = ports[ports.index("pub trait CanvasMountedPayload"):ports.index("use handoff::{CanvasMountedHandoff")]
    ports = ports.replace("struct Payload(CanvasMountedSourceClaim,CanvasSceneUpdate,String);",
                          "struct Payload(CanvasMountedSourceClaim,Option<CanvasSceneUpdate>,String,Option<CanvasGroupPainter>);")
    ports = ports.replace("Some(&mut self.1)", "self.1.as_mut()")
    ports = ports.replace("    if output.0.is_none(){output.0=spare.take();}\n    output.0.as_mut().unwrap().0=pending.take();",
        """    if output.container.is_none(){output.container=spare.take();}
    let mut payload=pending.take().unwrap();
    let painter=payload.painter().take().unwrap();
    output.layers=painter.layers.len();
    output.rasters=painter.rasters.len();
    output.held=Some(painter);
    output.camera=payload.camera().take();
    output.container.as_mut().unwrap().0=Some(payload);""")
    ports = ports.replace("    fn source_claim(&self)->CanvasMountedSourceClaim;", """    fn source_claim(&self)->CanvasMountedSourceClaim;
    fn painter(&mut self)->&mut Option<CanvasGroupPainter>;
    fn camera(&mut self)->&mut Option<CanvasSceneUpdate>;""")
    ports = ports.replace("    fn source_claim(&self)->CanvasMountedSourceClaim{self.0}", """    fn source_claim(&self)->CanvasMountedSourceClaim{self.0}
    fn painter(&mut self)->&mut Option<CanvasGroupPainter>{&mut self.3}
    fn camera(&mut self)->&mut Option<CanvasSceneUpdate>{&mut self.1}""")
    ports = ports.replace("Payload(CLAIM,CanvasSceneUpdate{owner:None},String::new())",
        "Payload(CanvasMountedSourceClaim{node:0,document:0,window_generation:0,document_generation:0,component_generation:0,content_revision:0},None,String::new(),None)")
    ports = ports.replace("*payload=Payload(claim.take().unwrap(),update.take().unwrap(),hit.take().unwrap());\n        painter.take().unwrap();",
                          "*payload=Payload(claim.take().unwrap(),update.take(),hit.take().unwrap(),painter.take());")
    body = body[:start] + "pub use handoff::{CanvasMountedHandoff,CanvasMountedHandoffTarget};\nuse semio_framework_value::RetainedAllocationEffect;\n" + ports + body[end:]
    body = body.replace("pub camera:Option<CanvasSceneUpdate>}", "pub camera:Option<CanvasSceneUpdate>,pub container:Option<Box<CanvasMountedFrameEffects>>}\n    impl SceneFrameOutput {pub fn can_install(&self)->bool{self.container.is_none()}}")
    return body
