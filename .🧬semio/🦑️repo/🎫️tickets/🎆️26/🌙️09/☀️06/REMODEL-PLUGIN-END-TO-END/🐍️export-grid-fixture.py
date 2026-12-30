"""🔬 Generates a large indexed GLB without normals for the browser export probe."""

import array
import json
import math
from pathlib import Path
import random
import struct
import sys
import zlib


width, height = 320, 251
textured = "--textured" in sys.argv[2:]
positions = array.array("f")
indices = array.array("I")
uv = array.array("f")
for row in range(height):
    z = 2 * row / (height - 1) - 1
    for column in range(width):
        x = 2 * column / (width - 1) - 1
        positions.extend((x, 0.2 * math.sin(5 * x) * math.cos(5 * z), z))
        if textured:
            uv.extend((column / (width - 1), row / (height - 1)))
        if row + 1 < height and column + 1 < width:
            i = row * width + column
            indices.extend((i, i + width, i + 1, i + 1, i + width, i + width + 1))

if "--shuffled" in sys.argv[2:]:
    order = list(range(width * height))
    random.Random(4300).shuffle(order)
    inverse = [0] * len(order)
    for new, old in enumerate(order):
        inverse[old] = new
    positions = array.array("f", (positions[3 * old + axis] for old in order for axis in range(3)))
    indices = array.array("I", (inverse[index] for index in indices))
    if textured:
        uv = array.array("f", (uv[2 * old + axis] for old in order for axis in range(2)))

bounds = [[function(positions[axis::3]) for axis in range(3)] for function in (min, max)]

if sys.byteorder != "little":
    positions.byteswap()
    indices.byteswap()
    uv.byteswap()
vertices, elements = positions.tobytes(), indices.tobytes()
data = vertices + elements
model = {
    "asset": {"version": "2.0"},
    "scene": 0,
    "scenes": [{"nodes": [0]}],
    "nodes": [{"mesh": 0}],
    "meshes": [{"primitives": [{"attributes": {"POSITION": 0}, "indices": 1}]}],
    "buffers": [{"byteLength": len(data)}],
    "bufferViews": [
        {"buffer": 0, "byteLength": len(vertices), "target": 34962},
        {"buffer": 0, "byteOffset": len(vertices), "byteLength": len(elements), "target": 34963},
    ],
    "accessors": [
        {"bufferView": 0, "componentType": 5126, "count": width * height, "type": "VEC3",
         "min": bounds[0], "max": bounds[1]},
        {"bufferView": 1, "componentType": 5125, "count": len(indices), "type": "SCALAR"},
    ],
}
if textured:
    edge = 2048
    pixels = b"".join(
        b"\0" + bytes((column * 13 + row * 17 + (column * row >> 6)) % 256 for column in range(edge * 3))
        for row in range(edge)
    )
    signature = b"\x89PNG\r\n\x1a\n"
    chunks = [(b"IHDR", struct.pack(">IIBBBBB", edge, edge, 8, 2, 0, 0, 0)), (b"IDAT", zlib.compress(pixels)), (b"IEND", b"")]
    texture = signature + b"".join(
        struct.pack(">I", len(payload)) + kind + payload + struct.pack(">I", zlib.crc32(kind + payload))
        for kind, payload in chunks
    )
    mapping = uv.tobytes()
    model["bufferViews"].extend([
        {"buffer": 0, "byteOffset": len(data), "byteLength": len(mapping), "target": 34962},
        {"buffer": 0, "byteOffset": len(data) + len(mapping), "byteLength": len(texture)},
    ])
    model["accessors"].append({"bufferView": 2, "componentType": 5126, "count": width * height, "type": "VEC2"})
    model["images"] = [{"bufferView": 3, "mimeType": "image/png"}]
    model["textures"] = [{"source": 0}]
    model["materials"] = [{"pbrMetallicRoughness": {"baseColorTexture": {"index": 0}}}]
    primitive = model["meshes"][0]["primitives"][0]
    primitive["attributes"]["TEXCOORD_0"] = 2
    primitive["material"] = 0
    data += mapping + texture
    model["buffers"][0]["byteLength"] = len(data)
    data += b"\0" * (-len(data) % 4)

description = json.dumps(model, separators=(",", ":")).encode("utf-8")
description += b" " * (-len(description) % 4)
length = 12 + 8 + len(description) + 8 + len(data)
Path(sys.argv[1]).write_bytes(
    struct.pack("<4sII", b"glTF", 2, length)
    + struct.pack("<I4s", len(description), b"JSON")
    + description
    + struct.pack("<I4s", len(data), b"BIN\0")
    + data
)
print(f"{width * height} vertices, {len(indices) // 3} triangles, {length} bytes")
