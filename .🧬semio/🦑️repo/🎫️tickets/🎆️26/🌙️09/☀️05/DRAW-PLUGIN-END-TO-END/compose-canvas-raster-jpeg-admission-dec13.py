"""📦 Stage canonical JPEG admission and update PNG error consumers."""
from hashlib import sha256
import difflib
import json
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
name = "wgpu-mounted-canvas-raster-jpeg-admitted-dec13"
packed = generated / "wgpu-mounted-canvas-raster-malformed-dec13.zip"
capture = generated / "wgpu-mounted-canvas-raster-malformed-dec13-codec-ports-dependencies-peer.zip"
expected_parent = "33165c94369da39a78f6fcd87f0eaf0194d80af894bee68232773a8efce84d9c"

def digest(data):
    return sha256(data).hexdigest()

def replace(text, old, updated, count=1):
    assert text.count(old) == count, (old, text.count(old))
    return text.replace(old, updated)

assert digest(packed.read_bytes()) == expected_parent
with ZipFile(packed) as source, ZipFile(capture) as peer:
    manifest = json.loads(source.read("stage.json"))
    guard = json.loads(peer.read("manifest.json"))
    assert not guard["guardFailures"]
    targets = ("🎟️png-texture/🦀️.rs", "🎞️reserved-import/🪜️base64/🦀️.rs")
    inputs = {}
    for suffix in targets:
        path, = (part for part in guard["supplemental"] if part.endswith(suffix))
        previous_hash = guard["effective"][path]["sha256"]
        prior = peer.read("peer/" + previous_hash)
        assert digest(prior) == previous_hash and path not in manifest["bases"]
        inputs[path] = (previous_hash, prior)
    glb, raster = inputs
    txt = inputs[glb][1].decode()
    glb_pattern = "        PngDecodeError::Invalid(message) => (ValueRefusalKind::InvalidValue, message),"
    glb_updated = replace(txt, glb_pattern, glb_pattern.replace("PngDecodeError::Invalid(message)", "PngDecodeError::Content(message) | PngDecodeError::Invalid(message)"))
    txt = inputs[raster][1].decode()
    png_error = "semio_framework_pixels::png_decoding::PngDecodeError"
    txt = replace(txt, f"Self::Png({png_error}::Invalid(_))", f"Self::Png({png_error}::Content(_) | {png_error}::Invalid(_))")
    txt = replace(txt, f"Self::Png({png_error}::Invalid(message))", f"Self::Png({png_error}::Content(message) | {png_error}::Invalid(message))", 2)
    raster_updated = replace(txt, "match error{PngDecodeError::Invalid(message)=>", "match error{PngDecodeError::Content(message)|PngDecodeError::Invalid(message)=>")
    packet, = (part for part in manifest["outputs"] if part.endswith("🪣️packet-image-and-blend/🦀️.rs"))
    previous_packet = source.read("tree/" + packet)
    assert digest(previous_packet) == manifest["outputs"][packet]
    old = 'let mime = if request.source.starts_with("data:image/png;") { Some("image/png") } else { None };'
    new = 'let mime = if request.source.starts_with("data:image/png;") { Some("image/png") } else if request.source.starts_with("data:image/jpeg;") { Some("image/jpeg") } else { None };'
    packet_updated = replace(previous_packet.decode(), old, new)
    gated_classification = 'let failure_kind = if decoder.is_some() { None } else if request.source.starts_with("data:image/jpeg;") { Some(CanvasRasterFailureKind::Infrastructure) } else { Some(CanvasRasterFailureKind::Content) };'
    packet_updated = replace(packet_updated, gated_classification, 'let failure_kind = fault.map(|_| CanvasRasterFailureKind::Content);')
    changes = {glb: glb_updated.encode(), raster: raster_updated.encode(), packet: packet_updated.encode()}
    previous = {glb: inputs[glb][1], raster: inputs[raster][1], packet: previous_packet}
    final = {**manifest, "id": name, "parent": {"name": packed.name, "sha256": expected_parent}}
    final["bases"] = {**manifest["bases"], **{path: entry[0] for path, entry in inputs.items()}}
    final["outputs"] = {**manifest["outputs"], **{path: digest(data) for path, data in changes.items()}}
    result = generated / f"{name}.zip"
    with ZipFile(result, "x") as archive:
        archive.writestr(ZipInfo("stage.json"), json.dumps(final, ensure_ascii=False, sort_keys=True).encode(), compress_type=ZIP_DEFLATED)
        for part, expected in sorted(final["outputs"].items()):
            value = changes[part] if part in changes else source.read("tree/" + part)
            assert digest(value) == expected
            archive.writestr(ZipInfo("tree/" + part), value, compress_type=ZIP_DEFLATED)
    with (ticket / "canvas-jpeg-admission-and-png-ports-dec13.guarded.patch").open("x", encoding="utf-8") as patch:
        for path, data in sorted(changes.items()):
            patch.writelines(difflib.unified_diff(
                previous[path].decode().splitlines(keepends=True), data.decode().splitlines(keepends=True),
                "a/" + path, "b/" + path
            ))
print(name, digest(result.read_bytes()))
