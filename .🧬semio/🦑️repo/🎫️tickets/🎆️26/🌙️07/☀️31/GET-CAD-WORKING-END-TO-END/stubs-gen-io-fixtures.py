"""Generates the language-agnostic cad io fixtures (mesh import, analyzer sniff, declared formats) under the artifact subset's 🧪️tests/🧫️fixtures/🚪️io."""
import json
import pathlib
import struct

ROOT = pathlib.Path("/Users/ueli/Documents/semio/✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🚪️io")
MAGIC = bytes([0x89, 0x53, 0x45, 0x4D, 0x0D, 0x0A, 0x1A, 0x0A])


def write(name, document):
    target = ROOT / name / "🔣️.json"
    target.parent.mkdir(parents=True, exist_ok=True)
    target.write_text(json.dumps(document, ensure_ascii=False, indent=2) + "\n", encoding="utf8")


def cube(size, origin):
    ox, oy, oz = origin
    corners = [(0, 0, 0), (1, 0, 0), (1, 1, 0), (0, 1, 0), (0, 0, 1), (1, 0, 1), (1, 1, 1), (0, 1, 1)]
    positions = [coordinate for (x, y, z) in corners for coordinate in (ox + x * size[0], oy + y * size[1], oz + z * size[2])]
    indices = [0, 2, 1, 0, 3, 2, 4, 5, 6, 4, 6, 7, 0, 1, 5, 0, 5, 4, 1, 2, 6, 1, 6, 5, 2, 3, 7, 2, 7, 6, 3, 0, 4, 3, 4, 7]
    return positions, indices


def signed_volume(positions, indices):
    total = 0.0
    for start in range(0, len(indices), 3):
        a, b, c = [positions[3 * index:3 * index + 3] for index in indices[start:start + 3]]
        total += (a[0] * (b[1] * c[2] - b[2] * c[1]) - a[1] * (b[0] * c[2] - b[2] * c[0]) + a[2] * (b[0] * c[1] - b[1] * c[0])) / 6
    return round(total, 9)


def case(name, positions, indices, expect):
    return {"name": name, "positions": positions, "indices": indices, "expect": expect}


unit_positions, unit_indices = cube((1, 1, 1), (0, 0, 0))
box_positions, box_indices = cube((2, 3, 4), (-1, 5, 0.5))
write("📥️mesh-import", {
    "schema": "cad.io.mesh-import",
    "note": "A mesh converts into one object whose extent is the mesh's bounding box and whose solid the kernel owns; anything else is refused with the named code.",
    "cases": [
        case("unit cube", unit_positions, unit_indices, {"objectCount": 1, "extent": [1, 1, 1], "volume": signed_volume(unit_positions, unit_indices)}),
        case("offset 2x3x4 box", box_positions, box_indices, {"objectCount": 1, "extent": [2, 3, 4], "volume": signed_volume(box_positions, box_indices)}),
        case("no triangles", unit_positions, [], {"refusal": "cad.mesh.invalid"}),
        case("incomplete triangle", unit_positions, unit_indices[:-1], {"refusal": "cad.mesh.invalid"}),
        case("index past the positions", unit_positions, unit_indices[:-1] + [8], {"refusal": "cad.mesh.invalid"}),
        case("no positions", [], [0, 1, 2], {"refusal": "cad.mesh.invalid"}),
        case("positions not a multiple of three", unit_positions[:-1], unit_indices, {"refusal": "cad.mesh.invalid"}),
    ],
})


def text_case(name, text, confidence):
    return {"name": name, "kind": "text", "text": text, "confidence": confidence}


def binary_case(name, data, confidence):
    return {"name": name, "kind": "binary", "hex": data.hex(), "confidence": confidence}


def envelope(token, payload=b"\x01\x02\x03"):
    raw = token.encode()
    return MAGIC + struct.pack("<I", len(raw)) + raw + payload


write("🔍️analyzer-sniff", {
    "schema": "cad.io.analyzer-sniff",
    "note": "sniff reads only the container identity: the exact cad dsl/pack envelope is high, the same artifact at another version or a bare cad.document body is medium, everything else is low.",
    "cases": [
        text_case("native dsl preamble", "semio cad.cad.dsl v1\nschema=cad.document id=fixture", "high"),
        text_case("native dsl preamble with CRLF", "semio cad.cad.dsl v1\r\nschema=cad.document id=fixture", "high"),
        text_case("native dsl at another version", "semio cad.cad.dsl v2\nschema=cad.document id=fixture", "medium"),
        text_case("bare cad.document body without preamble", "schema=cad.document id=fixture", "medium"),
        text_case("another artifact's dsl", "semio gis.gismap.dsl v1\nschema=gis.map id=m", "low"),
        text_case("pack component named in a text preamble", "semio cad.cad.pack v1\nschema=cad.document", "low"),
        text_case("plain json", "{\"schema\":\"cad.document\"}", "low"),
        text_case("empty", "", "low"),
        binary_case("native pack envelope", envelope("cad.cad.pack v1"), "high"),
        binary_case("native pack at another version", envelope("cad.cad.pack v3"), "medium"),
        binary_case("another artifact's pack", envelope("gis.gismap.pack v1"), "low"),
        binary_case("dsl component in a binary envelope", envelope("cad.cad.dsl v1"), "low"),
        binary_case("magic only", MAGIC, "low"),
        binary_case("token longer than the file", MAGIC + struct.pack("<I", 4000) + b"cad.cad.pack v1", "low"),
        binary_case("bad magic", b"\x00" + MAGIC[1:] + struct.pack("<I", 15) + b"cad.cad.pack v1", "low"),
        binary_case("empty", b"", "low"),
    ],
})

write("🧾️declared-formats", {
    "schema": "cad.io.declared-formats",
    "note": "The stdio formats the cad io declares per direction. Each has a route in the io crate; ifc, png, glb export and gltf-text import have none and are not declared.",
    "import": ["dwg", "glb", "json", "obj", "step", "stl"],
    "export": ["dwg", "gltf", "json", "obj", "step", "stl"],
})
print("fixtures written")
