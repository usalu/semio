#!/usr/bin/env python3
"""🧊 Generate a closed GLB stock and its focused browser acceptance case."""
import json
import runpy
import struct

m = runpy.run_path("gen-actions-machines.py")
vertices, faces = m["box_tris"](0.045, 0.045, 0.02)
binary = b"".join(struct.pack("<3f", *point) for point in vertices)
binary += b"".join(struct.pack("<3H", *face) for face in faces)
document = {
    "asset": {"version": "2.0"}, "scene": 0,
    "scenes": [{"nodes": [0]}], "nodes": [{"mesh": 0}],
    "meshes": [{"primitives": [{"attributes": {"POSITION": 0}, "indices": 1, "mode": 4}]}],
    "buffers": [{"byteLength": len(binary)}],
    "bufferViews": [{"buffer": 0, "byteOffset": 0, "byteLength": 96, "target": 34962}, {"buffer": 0, "byteOffset": 96, "byteLength": 72, "target": 34963}],
    "accessors": [{"bufferView": 0, "componentType": 5126, "count": 8, "type": "VEC3", "min": [-0.0225, -0.0225, -0.01], "max": [0.0225, 0.0225, 0.01]}, {"bufferView": 1, "componentType": 5123, "count": 36, "type": "SCALAR"}],
}
text = json.dumps(document, separators=(",", ":")).encode()
text += b" " * (-len(text) % 4)
binary += b"\x00" * (-len(binary) % 4)
glb = struct.pack("<4sII", b"glTF", 2, 12 + 8 + len(text) + 8 + len(binary))
glb += struct.pack("<I4s", len(text), b"JSON") + text + struct.pack("<I4s", len(binary), b"BIN\x00") + binary
path = m["writefile"]("closed-stock.glb", glb)
m["S"].clear()
m["preamble"]("await h.stepsNow(s=>s.n===4,150000,'demo steps');return h.json(await window.__m.doc())")
m["request_steps"]("G1 Load Model request for closed GLB", "Load Model…", ".glb", [path])
predicate = "d.steps&&d.steps.n===0&&Number.isFinite(d.steps.vol)&&Math.abs(d.steps.vol-0.0000405)<0.0000005&&d.rows.includes('Imported GLB')"
m["step"]("G2 closed GLB stock displays measurable solid volume", m["settle"](predicate, "closed GLB stock") + "window.__m.k=0;return h.json(d.steps)", timeoutMs=430000, capture=True, minCanvasPixels=100)
m["apply"]("G3", "Generic Saw", "Cut", "cut")
m["save"]("process-actions-machines-closed-glb.json")
