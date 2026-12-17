"""🪟 Stage raster admission only when the effective nested scissor can show pixels."""
from hashlib import sha256
import json
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
name = "wgpu-mounted-canvas-empty-raster-scissor-dec13"
parent = "wgpu-mounted-canvas-present-gate-custody-dec13"
parent_sha = "87438a533b45eecf61ab13484ea17a0218970b250b91e0febbb22f3f68271356"
packed = generated / (parent + ".zip")

def sha(data):
    return sha256(data).hexdigest()

def once(code, old, new):
    assert code.count(old) == 1, (old,code.count(old))
    return code.replace(old,new,1)

assert sha(packed.read_bytes()) == parent_sha
edits = {}
with ZipFile(packed) as source, ZipFile(generated / (parent + "-final-peer.zip")) as capture:
    manifest = json.loads(source.read("stage.json"))
    guard = json.loads(capture.read("manifest.json"))
    assert not guard["guardFailures"]

    def read(suffix):
        path, = (p for p in manifest["bases"] if p.endswith(suffix))
        assert guard["effective"].get(path,{}).get("sha256") == manifest["bases"][path]
        data = source.read("tree/" + path)
        assert sha(data) == manifest["outputs"][path]
        return path,data.decode()

    path, code = read("🖊️draw-list-queries-and-push/🦀️.rs")
    code = once(code, "    pub fn push_scissor(&mut self, rect: semio_ui_theme::geometry::Rect) {",
    """    /// 🪟 Whether the effective nested scissor excludes every pixel.
    pub fn has_empty_scissor(&self) -> bool {
        self.scissor_stack.last().is_some_and(|clip| clip.w == 0 || clip.h == 0)
    }

    pub fn push_scissor(&mut self, rect: semio_ui_theme::geometry::Rect) {""")
    edits[path] = code

    path, code = read("🖼️scene-nodes-and-image-upload/🦀️.rs")
    code = once(code, """    let raster_result = image_source.filter(|src| src.starts_with("data:")).map_or(Ok(()), |src| {""",
    """    let raster_result = image_source
        .filter(|src| src.starts_with("data:") && !ctx.draw.has_empty_scissor())
        .map_or(Ok(()), |src| {""")
    start = code.index("        .map_or(Ok(()), |src| {") + len("        .map_or(Ok(()), |src| {\n")
    end = code.index("    });\n    if clip_bands",start)
    code = code[:start] + "".join("    "+line for line in code[start:end].splitlines(keepends=True)) + code[end:].replace("    });","        });",1)
    edits[path] = code

    path, code = read("🔷️shape-fills-and-render/🦀️.rs")
    old = """            if let Some(data_url) = layer.data_url.as_deref().filter(|src| src.starts_with("data:")) {"""
    new = """            if let Some(data_url) = layer.data_url.as_deref()
                .filter(|src| src.starts_with("data:") && !ctx.draw.has_empty_scissor()) {"""
    assert code.count(old) == 2
    edits[path] = code.replace(old,new)

    final = {**manifest,"id":name,"parent":{"name":packed.name,"sha256":parent_sha}}
    final["outputs"] = {**manifest["outputs"],**{path:sha(code.encode()) for path,code in edits.items()}}
    result = generated / (name + ".zip")
    with ZipFile(result,"x") as archive:
        for record in source.namelist():
            if record == "stage.json":
                value = json.dumps(final,ensure_ascii=False,sort_keys=True).encode()
            elif record.removeprefix("tree/") in edits:
                value = edits[record.removeprefix("tree/")].encode()
            else:
                value = source.read(record)
            archive.writestr(ZipInfo(record),value,compress_type=ZIP_DEFLATED)
print(name,sha(result.read_bytes()),len(edits))
