"""🎛️ Stage frame-local raster reuse against the exact guarded mounted painter."""
from hashlib import sha256
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo
import json
import subprocess

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
source = "wgpu-mounted-canvas-stable-preparation-dec13"
checksum = "897e09b45e9dfec104a5a2913e3b99e14eb06f092f364dd32e9a279c3743065b"
archive = generated / (source + ".zip")
name = "wgpu-canvas-raster-reuse-dec13"
assert sha256(archive.read_bytes()).hexdigest() == checksum

def replace_once(text, old, new):
    assert text.count(old) == 1, old[:150]
    return text.replace(old, new, 1)

with ZipFile(archive) as base:
    manifest = json.loads(base.read("stage.json"))
    packet, = (p for p in manifest["bases"] if p.endswith("🪣️packet-image-and-blend/🦀️.rs"))
    node, = (p for p in manifest["bases"] if p.endswith("🖼️scene-nodes-and-image-upload/🦀️.rs"))
    before = {p: base.read("tree/" + p).decode() for p in (packet, node)}

text = before[packet]
text = replace_once(text, "    key: String,\n}", "    key: String,\n    asset_source: Option<usize>,\n}")
collector = (ticket / "canvas-raster-collector-reuse-dec13.rs").read_text()
start = text.index("    pub fn collect(&mut self, surface_id:")
stop = text.index("    pub fn restore_next_owned(", start)
text = text[:start] + collector + text[stop:]
anchor = "impl CanvasRasterRequests {"
helper = """fn own_canvas_raster_text(value: &str) -> Result<String, CanvasRasterRequestError> {
    let mut owned = String::new();
    owned.try_reserve_exact(value.len()).map_err(|_| CanvasRasterRequestError::Capacity)?;
    owned.push_str(value);
    Ok(owned)
}

"""
text = replace_once(text, anchor, helper + anchor)
anchor = "        let Some(request) = self.requests.front() else { return Ok(false) };"
text = replace_once(text, anchor, anchor + '''
        if request.asset_source.is_some() {
            return Err(RasterUploadRefusal::Invalid("shared Canvas raster requires the prepared frame"));
        }''')
before_node = before[node]
old = "        if let Some(key) = match requests.as_deref_mut() { Some(requests) => Some(requests.collect(&scene.host_id, &layer.id, src)?), None => queue_canvas_image_upload(&scene.host_id, &layer.id, src) } {"
new = """        use std::borrow::Cow;
        let asset = layer.image.as_ref().and_then(|image| image.asset_id.as_deref());
        let key = match (requests.as_deref_mut(), asset) {
            (Some(requests), Some(asset)) => Some(Cow::Borrowed(requests.collect_asset(&scene.host_id, asset, src)?)),
            (Some(requests), None) => Some(Cow::Owned(requests.collect(&scene.host_id, &layer.id, src)?)),
            (None, _) => queue_canvas_image_upload(&scene.host_id, &layer.id, src).map(Cow::Owned),
        };
        if let Some(key) = key {"""
outputs = {packet: text, node: replace_once(before_node, old, new)}
entries = {"tree/" + path: body.encode() for path, body in outputs.items()}
index = dict(version=1, id=name, lane="agent",
             parent=dict(name=source + ".zip", sha256=checksum),
             bases={p: manifest["bases"][p] for p in outputs},
             dependencies={p: sha256(before[p].encode()).hexdigest() for p in outputs},
             requires=["immutable frame raster source directory", "prepared raster frame publication"])
entries["stage.json"] = json.dumps(index, ensure_ascii=False, sort_keys=True).encode()
parse = "\n".join(f"mod source_{k} {{\n{text}\n}}" for k, text in enumerate(outputs.values()))
subprocess.run(["repo", "tools", "exec", "--light", "rustc", "--", "--edition=2024", "-Zparse-crate-root-only", "-"],
               input=parse, text=True, check=True)
result = generated / (name + ".zip")
with ZipFile(result, "w") as stage:
    for key, data in sorted(entries.items()):
        stage.writestr(ZipInfo(key), data, compress_type=ZIP_DEFLATED)
with ZipFile(result) as stage:
    assert stage.testzip() is None
print(name, sha256(result.read_bytes()).hexdigest(), len(outputs))
