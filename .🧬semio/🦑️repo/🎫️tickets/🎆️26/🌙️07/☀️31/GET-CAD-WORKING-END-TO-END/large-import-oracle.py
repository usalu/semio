#!/usr/bin/env python3
"""Third-party oracle of the large CAD import corpus: generates every `large` case of the
import-admission fixture from its language-agnostic generator spec with the Python standard
library only (struct, hashlib, json) and prints or checks its byte length and SHA-256.

  python3 large-import-oracle.py print   -> JSON `large` rows computed from the specs
  python3 large-import-oracle.py check   -> compares them to the checked-in fixture
"""
import hashlib, json, struct, sys, os

FIXTURE_DIR = "/Users/ueli/Documents/semio/✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/📥️import-admission"
FIXTURE = os.path.join(FIXTURE_DIR, "🔣️.json")

def cube_surface(n):
    index = {}
    vertices = []
    for z in range(n + 1):
        for y in range(n + 1):
            for x in range(n + 1):
                if x in (0, n) or y in (0, n) or z in (0, n):
                    vertices.append((x, y, z))
                    index[(x, y, z)] = len(vertices)
    triangles = []
    for fixed in range(3):
        a1, a2 = [axis for axis in range(3) if axis != fixed]
        sign = 1 if (a1, a2) in ((0, 1), (1, 2)) else -1
        for side in (0, n):
            outward = 1 if side == n else -1
            flip = sign != outward
            for u in range(n):
                for v in range(n):
                    def point(du, dv):
                        p = [0, 0, 0]
                        p[fixed] = side
                        p[a1] = u + du
                        p[a2] = v + dv
                        return index[tuple(p)]
                    a, b, c, d = point(0, 0), point(1, 0), point(1, 1), point(0, 1)
                    if flip:
                        triangles.append((a, c, b)); triangles.append((a, d, c))
                    else:
                        triangles.append((a, b, c)); triangles.append((a, c, d))
    return vertices, triangles

def obj(cells):
    vertices, triangles = cube_surface(cells)
    text = "".join(f"v {x} {y} {z}\n" for x, y, z in vertices)
    text += "".join(f"f {a} {b} {c}\n" for a, b, c in triangles)
    return text.encode()

def stl_binary(cells):
    vertices, triangles = cube_surface(cells)
    header = b"semio cad large import fixture".ljust(80, b"\0")
    out = bytearray(header + struct.pack("<I", len(triangles)))
    for triangle in triangles:
        out += struct.pack("<3f", 0.0, 0.0, 0.0)
        for corner in triangle:
            out += struct.pack("<3f", *map(float, vertices[corner - 1]))
        out += b"\0\0"
    return bytes(out)

def glb(cells):
    vertices, triangles = cube_surface(cells)
    positions = b"".join(struct.pack("<3f", *map(float, vertex)) for vertex in vertices)
    indices = b"".join(struct.pack("<3I", a - 1, b - 1, c - 1) for a, b, c in triangles)
    body = positions + indices
    v, t = len(vertices), len(triangles)
    text = (
        '{"asset":{"version":"2.0"},"scene":0,"scenes":[{"nodes":[0]}],"nodes":[{"mesh":0}],'
        '"meshes":[{"primitives":[{"attributes":{"POSITION":0},"indices":1,"mode":4}]}],'
        f'"accessors":[{{"bufferView":0,"componentType":5126,"count":{v},"type":"VEC3","min":[0,0,0],"max":[{cells},{cells},{cells}]}},'
        f'{{"bufferView":1,"componentType":5125,"count":{t * 3},"type":"SCALAR"}}],'
        f'"bufferViews":[{{"buffer":0,"byteOffset":0,"byteLength":{v * 12},"target":34962}},'
        f'{{"buffer":0,"byteOffset":{v * 12},"byteLength":{t * 12},"target":34963}}],'
        f'"buffers":[{{"byteLength":{len(body)}}}]}}'
    ).encode()
    text += b" " * (-len(text) % 4)
    body += b"\0" * (-len(body) % 4)
    total = 12 + 8 + len(text) + 8 + len(body)
    return b"glTF" + struct.pack("<II", 2, total) + struct.pack("<I", len(text)) + b"JSON" + text + struct.pack("<I", len(body)) + b"BIN\0" + body

def step_padded(base, entities):
    text = open(os.path.join(FIXTURE_DIR, base), "rb").read()
    tail = b"ENDSEC;\nEND-ISO-10303-21;\n"
    assert text.endswith(tail)
    padding = b"".join(f"#{1000000 + i}=CARTESIAN_POINT('',(0.,0.,0.));\n".encode() for i in range(entities))
    return text[: -len(tail)] + padding + tail

def padded_text(base, pad, total):
    data = base.encode()
    return data + pad.encode() * (total - len(data))

def padded_bytes(head, fill, total):
    data = head.encode()
    return data + bytes([fill]) * (total - len(data))

def generate(spec):
    kind = spec["kind"]
    if kind == "cube-surface-obj": return obj(spec["cells"])
    if kind == "cube-surface-stl-binary": return stl_binary(spec["cells"])
    if kind == "cube-surface-glb": return glb(spec["cells"])
    if kind == "step-padded": return step_padded(spec["base"], spec["padEntities"])
    if kind == "padded-text": return padded_text(spec["base"], spec["padByte"], spec["bytes"])
    if kind == "padded-bytes": return padded_bytes(spec["head"], spec["fill"], spec["bytes"])
    raise SystemExit(f"unknown generator {kind}")

SPECS = [
    {"id": "obj", "format": "obj", "decode": "object", "generator": {"kind": "cube-surface-obj", "cells": 64}},
    {"id": "stl-binary", "format": "stl", "decode": "object", "generator": {"kind": "cube-surface-stl-binary", "cells": 48}},
    {"id": "glb", "format": "glb", "decode": "object", "generator": {"kind": "cube-surface-glb", "cells": 72}},
    {"id": "step", "format": "step", "decode": "object", "generator": {"kind": "step-padded", "base": "📦️base.step", "padEntities": 30000}},
    {"id": "scene", "format": "scene", "decode": "document", "generator": {"kind": "padded-text", "base": "{\"schema\":\"spatial.model\",\"revision\":1,\"objects\":[]}", "padByte": "\n", "bytes": 1100000}},
    {"id": "dwg", "format": "dwg", "decode": "unreadable", "generator": {"kind": "padded-bytes", "head": "AC1024", "fill": 0, "bytes": 1100000}},
]

def rows(specs):
    out = []
    for spec in specs:
        data = generate(spec["generator"])
        out.append({**spec, "bytes": len(data), "sha256": hashlib.sha256(data).hexdigest()})
    return out

if __name__ == "__main__":
    mode = sys.argv[1] if len(sys.argv) > 1 else "print"
    if mode == "print":
        print(json.dumps(rows(SPECS), ensure_ascii=False, indent=2))
    elif mode == "check":
        fixture = json.load(open(FIXTURE, encoding="utf-8"))
        computed = rows([{k: v for k, v in row.items() if k not in ("bytes", "sha256")} for row in fixture["large"]])
        ok = computed == fixture["large"]
        for row in computed:
            assert row["bytes"] > 1024 * 1024, row["id"]
        print("oracle matches fixture" if ok else "MISMATCH")
        sys.exit(0 if ok else 1)
