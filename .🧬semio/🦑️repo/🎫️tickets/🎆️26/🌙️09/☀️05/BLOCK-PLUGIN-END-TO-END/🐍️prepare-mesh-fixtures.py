import base64
import json
import struct
from pathlib import Path

ticket = Path(__file__).parent


def prepare_mesh_fixtures(out):
    """🔺 Generate each supported binary fixture from the same authored triangle."""
    coordinates = [
        tuple(map(float, line.split()[1:]))
        for line in (ticket / "🧪️smoke-triangle.obj").read_text().splitlines()
        if line.startswith("v ")
    ]
    assert coordinates == [(0, 0, 0), (2, 0, 0), (0, 1, 0)]
    out.mkdir(exist_ok=True)
    binary = struct.pack("<9f", *(coordinate for point in coordinates for coordinate in point))
    gltf = {
        "asset": {"version": "2.0"},
        "buffers": [{"byteLength": len(binary)}],
        "bufferViews": [{"buffer": 0, "byteOffset": 0, "byteLength": len(binary), "target": 34962}],
        "accessors": [{"bufferView": 0, "componentType": 5126, "count": 3, "type": "VEC3", "min": [0, 0, 0], "max": [2, 1, 0]}],
        "meshes": [{"primitives": [{"attributes": {"POSITION": 0}}]}],
        "nodes": [{"mesh": 0}],
        "scenes": [{"nodes": [0]}],
        "scene": 0,
    }
    chunk = json.dumps(gltf, separators=(",", ":")).encode()
    chunk += b" " * (-len(chunk) % 4)
    frame = struct.pack("<I4s", len(chunk), b"JSON") + chunk
    frame += struct.pack("<I4s", len(binary), b"BIN\0") + binary
    (out / "triangle.glb").write_bytes(struct.pack("<4sII", b"glTF", 2, 12 + len(frame)) + frame)
    gltf["buffers"][0]["uri"] = "data:application/octet-stream;base64," + base64.b64encode(binary).decode()
    (out / "triangle.gltf").write_text(json.dumps(gltf, separators=(",", ":")))
    (out / "triangle.stl").write_bytes(bytes(80) + struct.pack("<I12fH", 1, 0, 0, 1, *(coordinate for point in coordinates for coordinate in point), 0))
    ply_header = [
        "ply", "format ascii 1.0", "element vertex 3", "property float x", "property float y",
        "property float z", "element face 1", "property list uchar int vertex_indices", "end_header",
    ]
    vertices = [" ".join(format(coordinate, "g") for coordinate in point) for point in coordinates]
    (out / "triangle.ply").write_text("\n".join([*ply_header, *vertices, "3 0 1 2", ""]))
    for extension in ("glb", "gltf", "stl", "ply"):
        (out / f"invalid.{extension}").write_bytes(b"Invalid mesh data for refusal acceptance.\n")
        print(extension, (out / f"triangle.{extension}").stat().st_size)


if __name__ == "__main__":
    prepare_mesh_fixtures(ticket / "🗑️generated/mesh-formats")
