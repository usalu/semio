"""📐 Stage panel tab geometry with one borrowed traversal of the active path."""
from hashlib import sha256
import json
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
name = "wgpu-mounted-canvas-panel-row-geometry-candidate-dec13"
parent = "wgpu-mounted-canvas-document-route-candidate-dec13"
packed = generated / (parent + ".zip")
capture = generated / (parent + "-selection-dependencies-peer.zip")
expected = "6fb0ad8cb1520f9db04d3706cb6f0e7eba6a8d0616e9a02767f7325e0f89c226"
path = json.loads((ticket/"canvas-panel-selection-authority-paths-dec13.json").read_text())[0]

def sha(data):
    return sha256(data).hexdigest()

assert sha(packed.read_bytes()) == expected
assert sha(capture.read_bytes()) == "ee35770c24c648f5fdd21878059a9681dc500f71ce7fcbde6b7e9b3f8885dac4"
with ZipFile(packed) as source, ZipFile(capture) as peer:
    guard = json.loads(peer.read("manifest.json"))
    assert not guard["guardFailures"]
    record = guard["effective"][path]
    assert record["operation"] == "put"
    base = record["sha256"]
    data = peer.read("peer/" + base)
    assert sha(data) == base
    code = data.decode()
    start = code.index("    pub fn anchor_tab_rows(")
    end = code.index("    /// 🧭️ The box the anchor's active leaf", start)
    assert "let mut rows = vec![self.dock_tabs.tabs(anchor).to_vec()];" in code[start:end]
    revised = """
    pub fn anchor_tab_rows(&self, anchor: PanelAnchor) -> Vec<Vec<DockTabNode>> {
        self.anchor_tab_row_slices(anchor).map(|row| row.to_vec()).collect()
    }

    fn anchor_tab_row_slices(&self, anchor: PanelAnchor) -> impl Iterator<Item = &[DockTabNode]> {
        let root = self.dock_tabs.tabs(anchor);
        let mut row = root;
        std::iter::once(root).chain(self.anchor_state(anchor).path.iter().map_while(move |id| {
            let node = row.iter().find(|node| &node.id == id)?;
            if !node.is_branch() || self.dock_branch_collapsed(anchor, &node.id) {
                return None;
            }
            row = &node.children;
            Some(row)
        }))
    }

    pub fn anchor_tab_bar_height(&self, anchor: PanelAnchor, theme: &Theme) -> f32 {
        self.anchor_panel_tab_row_slices(anchor).count() as f32 * theme.control_height
    }

    /// 📑️ Rows owned by the open panel body. A top/bottom anchor's root row stays in the bonded
    /// navbar/footer chrome, so the floating panel begins at the first selected branch row. Middle
    /// side anchors have no bonded shell row and therefore retain their root row here.
    pub fn anchor_panel_tab_rows(&self, anchor: PanelAnchor) -> Vec<Vec<DockTabNode>> {
        self.anchor_panel_tab_row_slices(anchor).map(|row| row.to_vec()).collect()
    }

    fn anchor_panel_tab_row_slices(&self, anchor: PanelAnchor) -> impl Iterator<Item = &[DockTabNode]> {
        self.anchor_tab_row_slices(anchor).skip(usize::from(matches!(anchor.vertical(), "top" | "bottom")))
    }

"""
    code = code[:start] + revised.removeprefix("\n") + code[end:]
    manifest = json.loads(source.read("stage.json"))
    assert path not in manifest["bases"]
    manifest["id"] = name
    manifest["parent"] = dict(name=packed.name,sha256=expected)
    manifest["bases"][path] = base
    manifest["outputs"][path] = sha(code.encode())
    out = generated / (name+".zip")
    with ZipFile(out,"x") as archive:
        for record in source.namelist():
            value = json.dumps(manifest,ensure_ascii=False,sort_keys=True).encode() if record=="stage.json" else source.read(record)
            archive.writestr(ZipInfo(record),value,compress_type=ZIP_DEFLATED)
        archive.writestr(ZipInfo("tree/"+path),code.encode(),compress_type=ZIP_DEFLATED)
print(name,sha(out.read_bytes()))
