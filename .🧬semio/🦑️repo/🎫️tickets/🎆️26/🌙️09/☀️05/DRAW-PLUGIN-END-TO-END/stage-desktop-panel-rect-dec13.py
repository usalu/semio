"""🧭 Stage bounded, allocation-free desktop panel geometry."""
from hashlib import sha256
import json
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
parent = generated / "wgpu-mounted-canvas-desktop-panel-config-candidate-dec13.zip"
name = "wgpu-mounted-canvas-desktop-panel-rect-candidate-dec13"
path = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🍱️view-chrome/🖼️chrome-frame-and-main-window/🦀️.rs"
assert sha256(parent.read_bytes()).hexdigest() == "0f03f7f0658482b4e3a451062ee1d85baae2d463a3122908281e126e0f960f49"
old = '''    pub fn anchor_rect(&self, anchor: PanelAnchor, body: Rect, theme: &Theme) -> Rect {
        let body = panel_band(anchor, body, theme);
        let column: Vec<PanelAnchor> = ANCHOR_COLUMN_ORDER.into_iter().filter(|candidate| candidate.horizontal() == anchor.horizontal() && self.dock.anchor_open(*candidate)).collect();
        let index = column.iter().position(|candidate| *candidate == anchor).unwrap_or(0);
        anchor_panel_rect(anchor, self.dock.anchor_state(anchor).size, self.dock.anchor_content_height(anchor, theme), column.len().max(1), index, body, theme)
    }'''
new = '''    pub fn anchor_rect(&self, anchor: PanelAnchor, body: Rect, theme: &Theme) -> Rect {
        Self::desktop_panel_rect(self.dock, anchor, body, theme, self.dock.anchor_content_height(anchor, theme))
    }'''
helper = '''    /// 🧭 Computes a desktop panel rectangle from bounded current geometry inputs.
    pub fn desktop_panel_rect(dock: &ShellDockState, anchor: PanelAnchor, body: Rect, theme: &Theme, content_height: Option<f32>) -> Rect {
        let mut count = 0;
        let mut index = 0;
        for candidate in ANCHOR_COLUMN_ORDER {
            if candidate.horizontal() == anchor.horizontal() && dock.anchor_open(candidate) {
                if candidate == anchor {
                    index = count;
                }
                count += 1;
            }
        }
        anchor_panel_rect(anchor, dock.anchor_state(anchor).size, content_height, count.max(1), index, panel_band(anchor, body, theme), theme)
    }

'''
with ZipFile(parent) as archive:
    manifest = json.loads(archive.read("stage.json"))
    data = archive.read("tree/" + path)
    assert sha256(data).hexdigest() == manifest["outputs"][path]
    text = data.decode()
    assert text.count(old) == 1
    text = text.replace(old, helper + new, 1)
    data = text.encode()
    manifest["outputs"][path] = sha256(data).hexdigest()
    manifest["id"] = name
    manifest["parent"] = dict(name=parent.name, sha256=sha256(parent.read_bytes()).hexdigest())
    output = generated / (name + ".zip")
    with ZipFile(output, "x") as result:
        for record in archive.namelist():
            value = json.dumps(manifest, ensure_ascii=False, sort_keys=True).encode() if record == "stage.json" else data if record == "tree/" + path else archive.read(record)
            result.writestr(ZipInfo(record), value, compress_type=ZIP_DEFLATED)
print(name, sha256(output.read_bytes()).hexdigest())
