import sys,io
root=sys.argv[1]
P=root+"/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin"
def sub(path,old,new,count=1):
    s=open(path,encoding="utf-8").read()
    assert s.count(old)==count,(path,old,s.count(old))
    open(path,"w",encoding="utf-8").write(s.replace(old,new))
w=P+"/🪟️window/🦀️.rs"
s=open(w,encoding="utf-8").read()
assert s.count("SceneRoom::new()")==3, s.count("SceneRoom::new()")
lines=s.split("\n")
# within credits
sub(w,"usage.nodes > TREE_WINDOW_BODY_NODE_BUDGET || !SceneRoom::new().fits(usage)","usage.nodes + trace_reserve(T::SCHEMA)?.nodes > TREE_WINDOW_BODY_NODE_BUDGET || !SceneRoom::new(T::SCHEMA)?.fits(usage)")
sub(w,"    let mut room = SceneRoom::new();\n    room.spend(surface_usage(surface(","    let mut room = SceneRoom::new(T::SCHEMA)?;\n    room.spend(surface_usage(surface(")
sub(w,"SceneRoom::new();","SceneRoom::new(<semio_ui_scene::Canvas2dScene as semio_ui_scene::SceneDoc>::SCHEMA)?;")
sub(w,"content_carrier(&pages.content, id, requests, &carriers, room)?","content_carrier(&pages.content, id, requests, &carriers, room, trace_reserve(T::SCHEMA)?.nodes)?")
sub(w,"content_carrier(content, id, requests, &carriers, room)?","content_carrier(content, id, requests, &carriers, room, trace_reserve(<semio_ui_scene::Canvas2dScene as semio_ui_scene::SceneDoc>::SCHEMA)?.nodes)?")
sub(w,"""/// 🧮️ The credits one publication of a scene surface may still spend: every reconcile limit less an eighth left to what a window puts around its surface.""",
"""/// 📎️ What the trace lane of a scene of `schema` may charge beside the lanes its window publishes; nothing for a scene without that lane.
fn trace_reserve(schema: &str) -> UiAssemblyResult<semio_ui_runtime::SurfaceReconcileUsage> {
    if ![<semio_ui_scene::World3dScene as semio_ui_scene::SceneDoc>::SCHEMA, <semio_ui_scene::Canvas2dScene as semio_ui_scene::SceneDoc>::SCHEMA, <semio_ui_scene::Board2dScene as semio_ui_scene::SceneDoc>::SCHEMA].contains(&schema) { return Ok(Default::default()); }
    static USAGE: std::sync::OnceLock<semio_ui_runtime::SurfaceReconcileUsage> = std::sync::OnceLock::new();
    if let Some(usage) = USAGE.get() { return Ok(*usage); }
    let usage = surface_usage(paged_text_carrier("trace", &"x".repeat(TOOL_RUN_TRACE_LANE_TEXT_BYTES))?)?;
    Ok(*USAGE.get_or_init(|| usage))
}

/// 🧮️ The credits one publication of a scene surface may still spend: every reconcile limit less an eighth left to what a window puts around its surface and less what the host appends to it.""")
sub(w,"""    fn new() -> Self {
        let limits = semio_ui_runtime::SurfaceReconcileLimits::default();
        Self { items: limits.max_items - limits.max_items / 8, bytes: limits.max_bytes - limits.max_bytes / 8 }
    }
""","""    fn new(schema: &str) -> UiAssemblyResult<Self> {
        let limits = semio_ui_runtime::SurfaceReconcileLimits::default();
        let mut room = Self { items: limits.max_items - limits.max_items / 8, bytes: limits.max_bytes - limits.max_bytes / 8 };
        room.spend(trace_reserve(schema)?);
        Ok(room)
    }
""")
sub(w,"carriers: &[BuiltNode], room: SceneRoom) -> UiAssemblyResult<Option<BuiltNode>> {\n    let used = 2 + ","carriers: &[BuiltNode], room: SceneRoom, appended: usize) -> UiAssemblyResult<Option<BuiltNode>> {\n    let used = 2 + appended + ")
