"""🪟 Carry an exact Dock plan entry through managed document paint and the paid output seal."""
from hashlib import sha256
import json
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

generated = Path(__file__).parent / "🗑️generated"
name = "wgpu-canvas-dock-document-route-owned-dec13"
parent = "wgpu-mounted-canvas-captured-motion-reconciled-dec13"
parent_sha = "31bbb52fe92d014052f92fb7fe3160c32554f7e06468bff7e641743b88c87358"
packed = generated / (parent + ".zip")

def digest(data):
    return sha256(data).hexdigest()

def once(text, before, after):
    assert text.count(before) == 1, (before, text.count(before))
    return text.replace(before, after, 1)

assert digest(packed.read_bytes()) == parent_sha
bases, dependencies, edits = {}, {}, {}
with ZipFile(packed) as archive, ZipFile(generated / (parent + "-final-peer.zip")) as guard:
    manifest = json.loads(archive.read("stage.json"))
    captured = json.loads(guard.read("manifest.json"))
    assert not captured["guardFailures"]
    def source(suffix):
        path, = (path for path in manifest["bases"] if path.endswith(suffix))
        bases[path] = captured["effective"].get(path, {}).get("sha256")
        assert bases[path] == manifest["bases"][path]
        content = archive.read("tree/" + path)
        dependencies[path] = digest(content)
        assert dependencies[path] == manifest["outputs"][path]
        return path, content.decode()

    path, code = source("📨️scene_slots/🎁️frame-output/🦀️.rs")
    code = once(code, """/// 📐 Carries the effective document viewport across the retained scene handoff.""",
        """/// 🪟 Identifies the guarded Dock publication and entry that supplied a document viewport.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DockDocumentRoute {
    pub publication: [u64; 2],
    pub entry: usize,
}

/// 📐 Carries the effective document viewport across the retained scene handoff.""")
    code = once(code, "    level: Level,\n}", "    level: Level,\n    dock_route: Option<DockDocumentRoute>,\n}")
    code = once(code, "then_some(Self { rect, level })", "then_some(Self { rect, level, dock_route: None })")
    code = once(code, "    pub fn rect(self) -> Rect { self.rect }",
        """    /// 🧭 Binds only a main window document to a Dock plan entry.
    pub fn with_dock_route(mut self, route: Option<DockDocumentRoute>) -> Option<Self> {
        if route.is_some() && self.level != Level::Window { return None; }
        self.dock_route = route;
        Some(self)
    }

    pub fn dock_route(self) -> Option<DockDocumentRoute> { self.dock_route }

    pub fn rect(self) -> Rect { self.rect }""")
    edits[path] = code

    path, code = source("📨️scene_slots/🦀️.rs")
    edits[path] = once(code, "pub use frame_output::{SceneFrameEffects,", "pub use frame_output::{DockDocumentRoute, SceneFrameEffects,")

    path, code = source("⚙️engine/🪟️surfaces/🚶️retained-paint-walk-and-hits/🦀️.rs")
    edits[path] = once(code, "    pub viewport_origin: [f32; 2],", "    pub viewport_origin: [f32; 2],\n    pub dock_route: Option<semio_ui_wgpu_hosting::scene_slots::DockDocumentRoute>,")

    path, code = source("⚙️engine/🎞️frame-step/🦀️.rs")
    start = code.index("RetainedPaintFrame {")
    end = code.index("viewport_origin:", start)
    end = code.index("\n",end)
    assert code[end-1]==","
    code = code[:end]+"\n                dock_route: None,"+code[end:]
    edits[path] = once(code, """        self.set_viewport(window_id, viewport_width, viewport_height);""",
        """        if self.windows.get(window_id).and_then(|window| window.paint_frame.as_ref()).is_some_and(|frame| frame.dock_route.is_some()) {
            return UiFrameStep::Fault;
        }
        self.set_viewport(window_id, viewport_width, viewport_height);""")

    path, code = source("⚙️engine/🖥️frame-into-step-and-frame/🦀️.rs")
    code = once(code, "{SceneFrameOutput, SceneFrameViewport};", "{DockDocumentRoute, SceneFrameOutput, SceneFrameViewport};")
    a = code.index("    pub fn frame_into_next_retained_demand(")
    b = code.index("\n        let Some(window)",a)
    decl = code[a:b]
    extra = decl.replace("frame_into_next_retained_demand(", "frame_into_next_routed_retained_demand(").replace("target: &DrawList)", "target: &DrawList, dock_route: Option<DockDocumentRoute>)")
    code = code[:b] + "\n        self.frame_into_next_routed_retained_demand(window_id, viewport, owner, target, None)\n    }\n\n"+extra+code[b:]
    code = once(code, "let fresh = frame.owner == owner && frame.revision", "let fresh = frame.owner == owner && frame.dock_route == dock_route && frame.revision")
    a = code.index("    pub fn frame_into_step<H: SceneHost>")
    b = code.index("\n        let mut progress",a)
    decl = code[a:b]
    extra = decl.replace("frame_into_step<H:", "frame_into_routed_step<H:").replace("grant: semio_framework_job::RetainedCloneGrant)", "grant: semio_framework_job::RetainedCloneGrant, dock_route: Option<DockDocumentRoute>)")
    code = code[:b]+"\n        self.frame_into_routed_step(window_id, viewport, owner, atlas, icons, scene_host, target, grant, None)\n    }\n\n"+extra+code[b:]
    code = once(code, "scene_host, target, grant, &mut progress);", "scene_host, target, grant, dock_route, &mut progress);")
    code = once(code, "RetainedCloneGrant, progress: &mut semio_framework_job", "RetainedCloneGrant, dock_route: Option<DockDocumentRoute>, progress: &mut semio_framework_job")
    code = once(code, "SceneFrameViewport::from_paint(viewport, owner) else", "SceneFrameViewport::from_paint(viewport, owner).and_then(|viewport| viewport.with_dock_route(dock_route)) else")
    code = once(code, "viewport_origin: [offset_x, offset_y],", "viewport_origin: [offset_x, offset_y],\n                dock_route,")
    code = once(code, "                frame.owner == owner\n", "                frame.owner == owner\n                    && frame.dock_route == dock_route\n")
    edits[path] = code

    path, code = source("📄️retained-document-consumer/🦀️.rs")
    code = once(code, "pub use semio_ui_wgpu_hosting::scene_slots::SceneFrameOutputBatch;", "pub use semio_ui_wgpu_hosting::scene_slots::{DockDocumentRoute, SceneFrameOutputBatch};")
    a = code.index("pub fn render_ui_document_step(")
    b = code.index("\n    cursor.own_work = false;",a)
    decl = code[a:b]
    extra = decl.replace("render_ui_document_step(", "render_routed_ui_document_step(").replace("    step:&mut", "    dock_route: Option<DockDocumentRoute>,\n    step:&mut")
    code = code[:b]+"\n    render_routed_ui_document_step(cursor, document, bounds, owner, ctx, window_id, controller_id, driver_drag, hosts, frame_effects, None, step)\n}\n\n"+extra+code[b:]
    code = once(code, "frame_into_next_retained_demand(window_id, viewport, owner, ctx.draw)", "frame_into_next_routed_retained_demand(window_id, viewport, owner, ctx.draw, dock_route)")
    assert code.count("engine.frame_into_step(")==3
    code=code.replace("engine.frame_into_step(", "engine.frame_into_routed_step(")
    code=once(code,"Some(&mut scene_host),ctx.draw,frame_grant);","Some(&mut scene_host),ctx.draw,frame_grant,dock_route);")
    assert code.count("Some(&mut scene_host), ctx.draw, grant);")==2
    code=code.replace("Some(&mut scene_host), ctx.draw, grant);","Some(&mut scene_host), ctx.draw, grant, dock_route);")
    edits[path] = code

    path, code = source("⚓️dock/🧬️component/🦀️.rs")
    code=once(code,"pub struct DockWindowPlanIdentity { issuer: u64, epoch: u64 }",
        """pub struct DockWindowPlanIdentity { issuer: u64, epoch: u64 }

impl DockWindowPlanIdentity {
    /// 🧾 Provides the structured stamp carried by a sealed document.
    pub fn stamp(self) -> [u64; 2] { [self.issuer, self.epoch] }
}""")
    edits[path]=code

    path, code = source("🪀️view-panels/🖼️chrome-frame-and-main-window/🦀️.rs")
    a="                    render_ui_document_step(&mut cursor.document, &document, document_rect, semio_ui_theme::Level::Window, &mut ctx, window_id.as_str(), controller.as_str(), self.chrome.chrome_build.driver.drag, &mut hosts, Some(frame_effects), cx)"
    code=once(code,a,
        """                    use semio_renderer_wgpu_ui_engine::retained_document_consumer::{DockDocumentRoute, render_routed_ui_document_step};
                    let route = cursor.rect.and_then(|bounds| self.dock.dock_plan_identity(bounds))
                        .map(|identity| DockDocumentRoute { publication: identity.stamp(), entry: cursor.item });
                    render_routed_ui_document_step(&mut cursor.document, &document, document_rect, semio_ui_theme::Level::Window, &mut ctx, window_id.as_str(), controller.as_str(), self.chrome.chrome_build.driver.drag, &mut hosts, Some(frame_effects), route, cx)""")
    edits[path] = code

index = dict(version=1, id=name, lane="agent",
    parent=dict(name=packed.name, sha256=parent_sha), bases=bases, dependencies=dependencies,
    requires=["validate Dock document window, current entry and authoritative body bounds at presentation", "prove route-specific overlay and other frame geometry"])
with ZipFile(generated/(name+".zip"), "x") as archive:
    entries={"stage.json":json.dumps(index,ensure_ascii=False,sort_keys=True).encode(),
        **{"tree/"+path:after.encode() for path,after in edits.items()}}
    for key, data in sorted(entries.items()):
        archive.writestr(ZipInfo(key), data, compress_type=ZIP_DEFLATED)
print(name, digest((generated/(name+".zip")).read_bytes()), len(edits))
