"""🔑 Stage unambiguous texture keys across Canvas image paths."""
from hashlib import sha256
import json
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
name = "wgpu-mounted-canvas-raster-owner-keys-dec13"
packed = generated / "wgpu-mounted-canvas-raster-admission-viewport-dec13.zip"
parent_sha = "efebf351c11b244f0910fca493485b770c2f2b617998ca07de606390e63864cf"
assert sha256(packed.read_bytes()).hexdigest() == parent_sha

def once(code, old, new):
    assert code.count(old) == 1, (old, code.count(old))
    return code.replace(old, new, 1)

with ZipFile(packed) as source:
    manifest = json.loads(source.read("stage.json"))
    edits = {}

    def read(suffix):
        path, = (p for p in manifest["outputs"] if p.endswith(suffix))
        data = source.read("tree/" + path)
        assert sha256(data).hexdigest() == manifest["outputs"][path]
        return path, data.decode()

    path, code = read("🪣️packet-image-and-blend/🦀️.rs")
    before = "fn own_canvas_raster_text(value: &str)"
    code = once(code, before, """/// 🔑 Encodes the byte boundary between Canvas surface and item in a shared texture key.
pub(super) fn canvas_raster_key(prefix: &str, surface: &str, item: &str) -> Result<String, std::collections::TryReserveError> {
    use std::fmt::Write as _;
    let length = surface.len();
    let digits = length.checked_ilog10().unwrap_or(0) as usize + 1;
    let capacity = prefix.len().saturating_add(digits + 1).saturating_add(length).saturating_add(item.len());
    let mut key = String::new();
    key.try_reserve_exact(capacity)?;
    write!(&mut key, "{prefix}{length}:{surface}{item}").expect("writing to a reserved string succeeds");
    Ok(key)
}

""" + before)
    code = once(code, """        let mut key = String::new();
        key.try_reserve_exact("canvas-image:".len() + surface_id.len() + 1 + layer_id.len())
            .map_err(|_| CanvasRasterRequestError::Capacity)?;
        key.push_str("canvas-image:");
        key.push_str(surface_id);
        key.push(':');
        key.push_str(layer_id);""", """        let key = canvas_raster_key("canvas-image:", surface_id, layer_id)
            .map_err(|_| CanvasRasterRequestError::Capacity)?;""")
    edits[path] = once(code, """        let mut key = String::new();
        key.try_reserve_exact("canvas-asset:".len() + 5 + surface.len() + asset.len())
            .map_err(|_| CanvasRasterRequestError::Capacity)?;
        use std::fmt::Write as _;
        write!(&mut key, "canvas-asset:{}:{surface}{asset}", surface.len())
            .map_err(|_| CanvasRasterRequestError::Capacity)?;""", """        let key = canvas_raster_key("canvas-asset:", surface, asset)
            .map_err(|_| CanvasRasterRequestError::Capacity)?;""")

    path, code = read("🖼️scene-nodes-and-image-upload/🦀️.rs")
    code = code.replace("canvas-image:<surface>:<layer>", "canvas-image:<surface byte length>:<surface><layer>")
    edits[path] = once(code, '    let key = format!("canvas-image:{surface_id}:{layer_id}");',
                        '    let key = super::packet_image_and_blend::canvas_raster_key("canvas-image:", surface_id, layer_id)\n'
                        '        .map_err(|_| RasterUploadRefusal::Busy)?;')
    final = {**manifest, "id": name, "parent": {"name": packed.name, "sha256": parent_sha}}
    final["outputs"] = {**manifest["outputs"], **{path: sha256(code.encode()).hexdigest() for path, code in edits.items()}}
    result = generated / (name + ".zip")
    with ZipFile(result, "x") as archive:
        archive.writestr(ZipInfo("stage.json"), json.dumps(final, ensure_ascii=False, sort_keys=True).encode(), compress_type=ZIP_DEFLATED)
        for path, digest in sorted(final["outputs"].items()):
            value = edits[path].encode() if path in edits else source.read("tree/" + path)
            assert sha256(value).hexdigest() == digest
            archive.writestr(ZipInfo("tree/" + path), value, compress_type=ZIP_DEFLATED)
print(name, sha256(result.read_bytes()).hexdigest(), len(edits))
