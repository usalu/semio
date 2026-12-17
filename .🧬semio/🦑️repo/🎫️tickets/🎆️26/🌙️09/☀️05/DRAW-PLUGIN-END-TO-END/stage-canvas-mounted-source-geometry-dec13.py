"""🪪 Stage the same exact scene geometry witness across source custody and Canvas presentation."""
from hashlib import sha256
import json
from pathlib import Path
import re
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
name = "wgpu-mounted-canvas-source-geometry-candidate-dec13"
parent = "wgpu-mounted-canvas-desktop-panel-present-candidate-dec13"
expected = "c2e68c9ef653fccd052dec2420351b0d65150389215461a05a895b954591645c"
packed = generated / (parent + ".zip")

def sha(data):
    return sha256(data).hexdigest()

def once(code, old, new):
    assert code.count(old) == 1, (old, code.count(old))
    return code.replace(old, new, 1)

def replace(code, pattern, replacement):
    result, count = re.subn(pattern, replacement, code)
    assert count == 1, (pattern, count)
    return result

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

    path, code = read("📥️source-acquire/🦀️.rs")
    code = once(code, "use semio_ui_wgpu_hosting", "use semio_ui_theme::geometry::Rect;\nuse semio_ui_wgpu_hosting")
    code = once(code, "whose bytes were acquired.", "whose source and layout geometry are bound.")
    code = once(code, "    pub layout_epoch:u64,\n}", """    pub layout_epoch:u64,
    geometry: [u32; 8],
}

impl CanvasMountedSourceClaim {
    fn from_slot(slot: &SceneSlot<'_>, window_generation: u64, document_generation: u64) -> Option<Self> {
        Some(Self {
            node: slot.node,
            document: slot.document_id?,
            window_generation,
            document_generation,
            component_generation: slot.component_generation,
            content_revision: slot.content_revision,
            source_stamp: slot.source_stamp,
            tree_incarnation: slot.tree_incarnation,
            layout_epoch: slot.layout_epoch,
            geometry: scene_geometry_bits(slot.rect, slot.visible_rect),
        })
    }

    /// 🧾 Checks source identity and the exact laid-out scene bounds and visible clip.
    pub(crate) fn matches_slot(&self, slot: &SceneSlot<'_>, window_generation: u64, document_generation: u64) -> bool {
        Self::from_slot(slot, window_generation, document_generation).as_ref() == Some(self)
    }

    /// 📐 Checks geometry recomputed by the current native presentation pass.
    pub(crate) fn matches_geometry(&self, bounds: Rect, clip: Rect) -> bool {
        self.geometry == scene_geometry_bits(bounds, clip)
    }
}

fn scene_geometry_bits(bounds: Rect, clip: Rect) -> [u32; 8] {
    [bounds.x, bounds.y, bounds.w, bounds.h, clip.x, clip.y, clip.w, clip.h].map(f32::to_bits)
}""")
    code = replace(code, r"    node:semio_ui_arena::NodeId, document:ui_contract::UiNodeId, window_generation:u64,document_generation:u64,\n    component_generation:[^\n]+lengths:", "    claim: CanvasMountedSourceClaim, lengths:")
    code = replace(code, r"\(self.phase==Phase::Ready\).then_some\(CanvasMountedSourceClaim\{[^\n]+\}\)", "(self.phase==Phase::Ready).then_some(self.claim)")
    code = once(code, "let Some(document)=slot.document_id else{return Ok(None)};", "let Some(claim)=CanvasMountedSourceClaim::from_slot(slot,window_generation,document_generation) else{return Ok(None)};")
    code = replace(code, r"Self\{node:slot.node,document,window_generation,[^\n]+?,lengths,index:0", "Self{claim,lengths,index:0")
    code = replace(code, r"if slot.node!=self.node[^\n]+", "if !self.claim.matches_slot(slot,window_generation,document_generation){return None}")
    edits[path] = code

    path, code = read("📤️custody/🦀️.rs")
    code = replace(code, r"let claim = bundle.claim;\n                    let current = slot.node == claim.node[\s\S]+?&& super::sources\(slot\).is_some\(\);",
                         "let current = bundle.claim.matches_slot(slot, window_generation, candidate_document_generation)\n                        && super::sources(slot).is_some();")
    edits[path] = code

    path, code = read("📥️source-acquire/🪪️pointer/🦀️.rs")
    code = replace(code, r"if slot.node != claim.node[\s\S]*?candidate_document_generation != claim.document_generation\n    \{",
                         "if !claim.matches_slot(slot, window_generation, candidate_document_generation) {")
    edits[path] = code

    path, code = read("🏗️producer/🦀️.rs")
    code = replace(code, r"self.claim.is_none_or\(\|claim\|claim.node==slot.node[\s\S]*?claim.document_generation==document_generation\)",
                         "self.claim.is_none_or(|claim|claim.matches_slot(slot,window_generation,document_generation))")
    code = once(code, "document_generation,bounds:slot.rect};", "document_generation};")
    edits[path] = code

    path, code = read("🤝️handoff/🦀️.rs")
    code = replace(code, r"if claim.node!=slot.node[\s\S]*?claim.document_generation!=target.document_generation\n            \{",
                         "if !claim.matches_slot(slot,target.window_generation,target.document_generation) {")
    code = replace(code, r"    pub bounds\s*:\s*Rect,\n", "")
    code = once(code, "source_claim,target.bounds,effect", "source_claim,slot.rect,effect")
    if len(re.findall(r"\bRect\b", code)) == 1:
        code = once(code, "use semio_ui_theme::geometry::Rect;\n", "")
    edits[path] = code

    path, code = read("🖱️scene-interaction/🦀️.rs")
    code = once(code, "        painter.matches_overlay_route(false) && bits(self.bounds) == bits(bounds)",
                      "        self.source_claim.matches_geometry(bounds, clip)\n            && painter.matches_overlay_route(false) && bits(self.bounds) == bits(bounds)")
    code = replace(code, r"            && slot.content_revision == self.source_claim.content_revision\n[\s\S]*?            && slot.layout_epoch == self.source_claim.layout_epoch",
                         """            && self.source_claim.matches_slot(slot, owner.window_generation, self.source_claim.document_generation)""")
    edits[path] = code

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
