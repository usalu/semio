"""🧩 Restore shared immediate Canvas frame resolution against the preserved coordinator cut."""
from hashlib import sha256
import json
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

generated = Path(__file__).parent / "🗑️generated"
parent = "wgpu-mounted-canvas-dock-native-candidate-dec13"
parent_digest = "cebc8e04b4a5a03a7c69de4f8642f24e9a565472cec2ea98a8d199cf8c9938b0"
name = "wgpu-canvas-effective-frame-dec13"

def digest(data):
    return sha256(data).hexdigest()

def once(text, before, after):
    assert text.count(before) == 1, before
    return text.replace(before, after, 1)

def source(archive, suffix):
    entry, = (entry for entry in archive.namelist() if entry.endswith(suffix))
    return entry.removeprefix("tree/"), archive.read(entry)

with ZipFile(generated / (parent + "-effective-frame-base-dependencies-peer.zip")) as cut:
    captured = json.loads(cut.read("manifest.json"))
    assert not captured["guardFailures"]
    gestures, = captured["supplemental"]
    peer = captured["effective"][gestures]["sha256"]
    assert peer == "4e2019e6688aaa292cb2e7c759a1f712a78140f2cbee3addae39cd286446adbb"
    base = cut.read("peer/" + peer)
    assert digest(base) == peer

donor = generated / "wgpu-shared-frame-dec13.zip"
assert digest(donor.read_bytes()) == "8386b8c73aa9997fffd3b2a4a92d5ca07ac601f894743eeb81b3b9d72131d4f1"
with ZipFile(donor) as archive:
    text = archive.read("tree/" + gestures).decode()
    start = text.index("#[derive(serde::Deserialize)]", text.index("pub const MAP_MARQUEE_THRESHOLD_PX"))
    end = text.index("pub fn request_canvas_pointer", start)
    resolver = text[start:end]
snapshot = """    if canvas.snapshot.is_some() {
        return serde_json::from_str(&canvas.layers_json).unwrap_or_default();
    }
"""
resolver = once(resolver, snapshot, """    if canvas.snapshot.is_some() {
        return serde_json::from_str(&canvas.folded_layers_json()).unwrap_or_default();
    }
""")
resolver = once(resolver, "            let committed = serde_json::from_str(&canvas.layers_json).unwrap_or_default();",
                "            let Ok(committed) = serde_json::from_str(&canvas.layers_json) else { return Vec::new() };")
text = base.decode()
start = text.index("pub fn canvas_active_utility(")
end = text.index("pub fn request_canvas_pointer", start)
assert "folded_layers_json()" in text[start:end]
edits = {gestures: (text[:start] + resolver + text[end:]).encode()}

packed = generated / (parent + ".zip")
assert digest(packed.read_bytes()) == parent_digest
with ZipFile(packed) as archive:
    manifest = json.loads(archive.read("stage.json"))
    painter, painter_bytes = source(archive, "🔷️shape-fills-and-render/🦀️.rs")
    host, host_bytes = source(archive, "📐️Canvas2dHost/🎯️targets/🧊️wgpu/🦀️.rs")
    dependencies = {painter: digest(painter_bytes), host: digest(host_bytes)}
    assert all(manifest["outputs"][path] == checksum for path, checksum in dependencies.items())

    paint = once(painter_bytes.decode(),
                 "let layers: Vec<CanvasLayer> = serde_json::from_str(&canvas.folded_layers_json()).unwrap_or_default();",
                 "let layers = semio_renderer_wgpu_scene_state::canvas_scene_layers(scene);")
    edits[painter] = once(paint,
        "    semio_renderer_wgpu_canvas2d_host::paint(scene, inner, (f64::from(viewport.x), f64::from(viewport.y), f64::from(viewport.zoom)), ctx.theme, ctx.draw);\n    order.close(ctx.draw);",
        "    semio_renderer_wgpu_canvas2d_host::paint_layers(scene, &layers, inner, (f64::from(viewport.x), f64::from(viewport.y), f64::from(viewport.zoom)), ctx.theme, ctx.draw);\n    order.close(ctx.draw);").encode()
    edits[host] = once(host_bytes.decode(),
        """    let Some(canvas) = scene.canvas_2d.as_ref() else { return };
    let Ok(layers) = serde_json::from_str::<Vec<semio_renderer_wgpu_scene_state::CanvasLayer>>(&canvas.folded_layers_json()) else { return };
    paint_layers(scene, &layers, inner, camera, theme, draw);""",
        """    let layers = semio_renderer_wgpu_scene_state::canvas_scene_layers(scene);
    paint_layers(scene, &layers, inner, camera, theme, draw);""").encode()

index = dict(version=1, id=name, lane="agent",
    parent=dict(name=packed.name, sha256=parent_digest),
    bases={gestures: peer, **{path: manifest["bases"][path] for path in dependencies}},
    dependencies=dependencies,
    requires=["bind managed Canvas gesture metadata to successful atomic presentation", "share immediate read-only pan admission and dispatch resolution"])
members = {"stage.json": json.dumps(index, ensure_ascii=False, sort_keys=True).encode(),
           **{"tree/" + path: after for path, after in edits.items()}}
destination = generated / (name + ".zip")
with ZipFile(destination, "x") as archive:
    for key, data in sorted(members.items()):
        archive.writestr(ZipInfo(key), data, compress_type=ZIP_DEFLATED)
print(destination.name, digest(destination.read_bytes()))
