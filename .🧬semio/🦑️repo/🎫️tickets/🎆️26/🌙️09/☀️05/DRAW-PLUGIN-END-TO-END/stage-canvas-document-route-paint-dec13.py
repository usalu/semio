"""🧭 Stage planned document route identity through retained frame freshness and handoff."""
from hashlib import sha256
import json
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
name = "wgpu-mounted-canvas-document-route-candidate-dec13"
parent = "wgpu-mounted-canvas-scene-clip-candidate-dec13"
expected = "4da33f0ad36a907d648ab64df9885e1cecd78082b00b31a3e00dd5be80731b1e"

def sha(value):
    return sha256(value).hexdigest()

def once(code, old, new):
    assert code.count(old) == 1, (old, code.count(old))
    return code.replace(old, new, 1)

packed = generated / (parent + ".zip")
assert sha(packed.read_bytes()) == expected
edits = {}
with ZipFile(packed) as source, ZipFile(generated / (parent + "-final-peer.zip")) as capture:
    manifest = json.loads(source.read("stage.json"))
    guard = json.loads(capture.read("manifest.json"))
    assert not guard["guardFailures"]

    def read(suffix):
        path, = (p for p in manifest["bases"] if p.endswith(suffix))
        assert guard["effective"].get(path, {}).get("sha256") == manifest["bases"][path]
        data = source.read("tree/" + path)
        assert sha(data) == manifest["outputs"][path]
        return path, data.decode()

    path, code = read("🎁️frame-output/🦀️.rs")
    code = once(code, "/// 📐 Carries the effective document viewport", """/// 🪪 Names the entry resolved by the Shell's panel plan.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PanelDocumentEntry {
    Desktop { anchor: u8 },
    Mobile,
}

/// 🧭 Binds panel selection and placement to one Shell publication.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PanelDocumentRoute {
    pub publication: [u64; 2],
    pub entry: PanelDocumentEntry,
}

/// 🗺️ Identifies the Shell plan entry used to paint a retained document.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SceneDocumentRoute {
    Dock(DockDocumentRoute),
    Panel(PanelDocumentRoute),
}

/// 📐 Carries the effective document viewport""")
    code = once(code, "    dock_route: Option<DockDocumentRoute>,", "    route: Option<SceneDocumentRoute>,")
    code = once(code, "Self { rect, level, dock_route: None }", "Self { rect, level, route: None }")
    start = code.index("    /// 🧭 Binds only a main window document")
    end = code.index("    pub fn rect(self)", start)
    code = code[:start] + """    /// 🧭 Associates the viewport with a plan for its owning surface.
    pub fn with_route(mut self, route: Option<SceneDocumentRoute>) -> Option<Self> {
        match route {
            Some(SceneDocumentRoute::Dock(_)) if self.level != Level::Window => return None,
            Some(SceneDocumentRoute::Panel(panel)) if self.level != Level::Panel || panel.publication == [0, 0] => return None,
            _ => {}
        }
        self.route = route;
        Some(self)
    }

    pub fn dock_route(self) -> Option<DockDocumentRoute> {
        let Some(SceneDocumentRoute::Dock(route)) = self.route else { return None };
        Some(route)
    }

    pub fn panel_route(self) -> Option<PanelDocumentRoute> {
        let Some(SceneDocumentRoute::Panel(route)) = self.route else { return None };
        Some(route)
    }

""" + code[end:]
    edits[path] = code

    path, code = read("📨️scene_slots/🦀️.rs")
    code = once(code, "pub use frame_output::{DockDocumentRoute, SceneFrameEffects, SceneFrameOutput, SceneFrameOutputBatch, SceneFrameViewport};",
      "pub use frame_output::{DockDocumentRoute, PanelDocumentEntry, PanelDocumentRoute, SceneDocumentRoute, SceneFrameEffects, SceneFrameOutput, SceneFrameOutputBatch, SceneFrameViewport};")
    edits[path] = code

    path, code = read("🚶️retained-paint-walk-and-hits/🦀️.rs")
    code = once(code, "pub dock_route: Option<semio_ui_wgpu_hosting::scene_slots::DockDocumentRoute>,",
      "pub document_route: Option<semio_ui_wgpu_hosting::scene_slots::SceneDocumentRoute>,")
    edits[path] = code

    path, code = read("⚙️engine/🎞️frame-step/🦀️.rs")
    assert code.count("dock_route") == 2
    edits[path] = code.replace("dock_route", "document_route")

    path, code = read("🖥️frame-into-step-and-frame/🦀️.rs")
    code = code.replace("DockDocumentRoute", "SceneDocumentRoute").replace("dock_route", "document_route")
    code = once(code, "viewport.with_document_route(document_route)", "viewport.with_route(document_route)")
    code = once(code, "        let fresh = frame.owner == owner && frame.document_route == document_route && frame.revision == window.revision && frame.theme_revision == window.theme_revision && frame.viewport_revision == window.viewport_revision && window.viewport == (viewport.w, viewport.h) && frame.viewport_origin == [viewport.x, viewport.y] && frame.interaction_epoch == window.presented_interaction_epoch && Some(frame.layout_witness) == window.tree.layout_publication_witness();",
      "        let fresh = retained_document_frame_is_fresh(window, frame, viewport, owner, document_route);")
    start = code.index("        let fresh = window\n")
    end = code.index("        if let Some(frame) = window.paint_frame.as_mut()", start)
    code = code[:start] + """        let fresh = window.paint_frame.as_ref().is_some_and(|frame|
            retained_document_frame_is_fresh(window, frame, viewport, owner, document_route));
""" + code[end:]
    code = once(code, "fn append_admitted(", """/// 🧭 Uses one freshness law for both the work quote and the retained paint step.
fn retained_document_frame_is_fresh(
    window: &UiWindow, frame: &RetainedPaintFrame, viewport: semio_ui_theme::geometry::Rect,
    owner: semio_ui_theme::Level, document_route: Option<SceneDocumentRoute>,
) -> bool {
    frame.owner == owner
        && frame.document_route == document_route
        && frame.revision == window.revision
        && frame.theme_revision == window.theme_revision
        && frame.viewport_revision == window.viewport_revision
        && window.viewport == (viewport.w, viewport.h)
        && frame.viewport_origin == [viewport.x, viewport.y]
        && frame.interaction_epoch == window.presented_interaction_epoch
        && Some(frame.layout_witness) == window.tree.layout_publication_witness()
}

fn append_admitted(""")
    edits[path] = code

    path, code = read("📄️retained-document-consumer/🦀️.rs")
    code = once(code, "pub use semio_ui_wgpu_hosting::scene_slots::{DockDocumentRoute, SceneFrameOutputBatch, SceneFrameViewport};",
      "pub use semio_ui_wgpu_hosting::scene_slots::{DockDocumentRoute, PanelDocumentEntry, PanelDocumentRoute, SceneDocumentRoute, SceneFrameOutputBatch, SceneFrameViewport};")
    code = once(code, "dock_route: Option<DockDocumentRoute>,", "document_route: Option<SceneDocumentRoute>,")
    assert code.count("dock_route") == 4
    edits[path] = code.replace("dock_route", "document_route")

    path, code = read("🪀️view-panels/🖼️chrome-frame-and-main-window/🦀️.rs")
    code = once(code, "{DockDocumentRoute, render_routed_ui_document_step};",
      "{DockDocumentRoute, SceneDocumentRoute, render_routed_ui_document_step};")
    code = once(code, ".map(|identity| DockDocumentRoute { publication: identity.stamp(), entry: cursor.item });",
      ".map(|identity| SceneDocumentRoute::Dock(DockDocumentRoute { publication: identity.stamp(), entry: cursor.item }));")
    edits[path] = code

    path, code = read("🖱️scene-interaction/🦀️.rs")
    assert code.count("matches_dock_viewport") == 2
    edits[path] = code.replace("matches_dock_viewport", "matches_document_viewport")

    updated = {**manifest, "id": name, "parent": {"name": packed.name, "sha256": expected}}
    updated["outputs"] = {**manifest["outputs"], **{path: sha(code.encode()) for path, code in edits.items()}}
    result = generated / (name + ".zip")
    with ZipFile(result, "x") as archive:
        for record in source.namelist():
            if record == "stage.json":
                value = json.dumps(updated, ensure_ascii=False, sort_keys=True).encode()
            elif record.removeprefix("tree/") in edits:
                value = edits[record.removeprefix("tree/")].encode()
            else:
                value = source.read(record)
            archive.writestr(ZipInfo(record), value, compress_type=ZIP_DEFLATED)
print(name, sha(result.read_bytes()), len(edits))
