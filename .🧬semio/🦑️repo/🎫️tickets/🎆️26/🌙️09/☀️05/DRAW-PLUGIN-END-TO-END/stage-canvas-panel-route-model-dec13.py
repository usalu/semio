"""🪪 Stage a bounded panel-route carrier; callers still fail closed."""
from hashlib import sha256
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile
import json

generated = Path(__file__).parent / "🗑️generated"
parent = generated / "wgpu-mounted-canvas-scene-clip-candidate-dec13.zip"
peer = generated / "wgpu-mounted-canvas-scene-clip-candidate-dec13-final-peer.zip"
assert sha256(parent.read_bytes()).hexdigest() == "4da33f0ad36a907d648ab64df9885e1cecd78082b00b31a3e00dd5be80731b1e"
assert sha256(peer.read_bytes()).hexdigest() == "24dc290757dffdc6a3a12a4fccb748206ed5cde54d72e981bb5e39ad8ce0ba73"
with ZipFile(parent) as archive:
    manifest = json.loads(archive.read("stage.json"))
    path, = (p for p in manifest["outputs"] if p.endswith("/📨️scene_slots/🎁️frame-output/🦀️.rs"))
    original = archive.read("tree/" + path)
    assert sha256(original).hexdigest() == manifest["outputs"][path]

def replace(source, old, new):
    assert source.count(old) == 1, old
    return source.replace(old, new)

source = original.decode()
source = replace(source, "/// 📐 Carries the effective document viewport across the retained scene handoff.", """/// 🪪 Names a panel route without borrowing a Dock plan identity.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PanelDocumentRoute {
    Desktop { anchor: u8 },
    Mobile,
}

/// 📐 Carries the effective document viewport across the retained scene handoff.""")
source = replace(source, "    dock_route: Option<DockDocumentRoute>,\n}", "    dock_route: Option<DockDocumentRoute>,\n    panel_route: Option<PanelDocumentRoute>,\n}")
source = replace(source, "Self { rect, level, dock_route: None }", "Self { rect, level, dock_route: None, panel_route: None }")
source = replace(source, "if route.is_some() && self.level != Level::Window { return None; }", "if route.is_some() && (self.level != Level::Window || self.panel_route.is_some()) { return None; }")
source = replace(source, "    pub fn dock_route(self) -> Option<DockDocumentRoute> { self.dock_route }", """    /// 🧭 Binds a panel route only to a panel viewport, excluding Dock routes.
    pub fn with_panel_route(mut self, route: Option<PanelDocumentRoute>) -> Option<Self> {
        if route.is_some() && (self.level != Level::Panel || self.dock_route.is_some()) { return None; }
        self.panel_route = route;
        Some(self)
    }

    pub fn panel_route(self) -> Option<PanelDocumentRoute> { self.panel_route }

    pub fn dock_route(self) -> Option<DockDocumentRoute> { self.dock_route }""")
output = source.encode()
index = {"version": 1, "id": "wgpu-canvas-panel-route-model-dec13", "lane": "agent",
         "parent": {"name": parent.name, "sha256": sha256(parent.read_bytes()).hexdigest()},
         "bases": {path: manifest["bases"][path]}, "dependencies": {path: sha256(original).hexdigest()},
         "requires": ["route issuance and paint-frame freshness", "bounded current panel authority", "same-borrow presentation validation", "native and wasm integration"]}
out = generated / "wgpu-canvas-panel-route-model-dec13.zip"
with ZipFile(out, "w", compression=ZIP_DEFLATED) as archive:
    archive.writestr("stage.json", json.dumps(index, ensure_ascii=False, sort_keys=True))
    archive.writestr("tree/" + path, output)
print(out.name, sha256(out.read_bytes()).hexdigest())
