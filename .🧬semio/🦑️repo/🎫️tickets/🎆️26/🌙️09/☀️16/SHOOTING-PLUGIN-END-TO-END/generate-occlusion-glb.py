import json, struct
from pathlib import Path

out = Path(__file__).parent / "🗑️generated" / "occlusion"
out.mkdir(parents=True, exist_ok=True)
fixture = Path('🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑\u200d🎨engine/🧱️elements/🖼️IconRenderHost/🧪️tests/🧫️fixtures/📤️svg-export/🔣️.json')
projection = json.loads(fixture.read_text())["projectionCases"]
positions = [coordinate for point in projection["positions"] for coordinate in point]
geometry = struct.pack("<15f", *positions)
for name in ("mesh", "brep", "depth", "wire", "large", "perspective", "reflected"):
    binary = bytearray(geometry)
    doc = {"asset": {"version": "2.0"}, "scene": 0, "scenes": [{"nodes": [0]}], "nodes": [{"mesh": 0}], "meshes": [{"primitives": [{"attributes": {"POSITION": 0}, "mode": 4}, {"attributes": {"POSITION": 1}, "mode": 1}]}], "buffers": [{"byteLength": 0}], "bufferViews": [{"buffer": 0, "byteOffset": 0, "byteLength": 36}, {"buffer": 0, "byteOffset": 36, "byteLength": 24}], "accessors": [{"bufferView": 0, "componentType": 5126, "count": 3, "type": "VEC3", "min": [-2,-2,0], "max": [2,2,0]}, {"bufferView": 1, "componentType": 5126, "count": 2, "type": "VEC3", "min": [-6,0,-1], "max": [6,0,-1]}]}
    if name == "reflected":
        doc["nodes"][0]["scale"] = projection[name]["scale"]
    if name == "wire":
        doc["meshes"][0]["primitives"].pop(0)
    source = projection["brep" if name == "large" else name].get("source")
    if source is not None:
        doc["meshes"][0]["primitives"] = doc["meshes"][0]["primitives"][:1]
        payload = json.dumps(source, separators=(",", ":")).encode()
        doc["bufferViews"].append({"buffer": 0, "byteOffset": len(binary), "byteLength": len(payload)})
        binary.extend(payload)
        doc["extensionsUsed"] = ["SEMIO_brep"]
        doc["extensions"] = {"SEMIO_brep": {"bufferView": 2}}
    if name == "large":
        binary.extend(bytes(96 * 1024))
    while len(binary) % 4: binary.append(0)
    doc["buffers"][0]["byteLength"] = len(binary)
    text = json.dumps(doc, separators=(",",":")).encode()
    text += b" " * (-len(text) % 4)
    data = struct.pack("<4sII", b"glTF", 2, 12 + 8 + len(text) + 8 + len(binary)) + struct.pack("<I4s", len(text), b"JSON") + text + struct.pack("<I4s", len(binary), b"BIN\0") + binary
    (out / (name + ".glb")).write_bytes(data)
