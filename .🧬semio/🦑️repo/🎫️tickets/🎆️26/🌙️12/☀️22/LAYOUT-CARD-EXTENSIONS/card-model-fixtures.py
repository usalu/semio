"""Writes the mesh fixtures of the model card. Run from the repository root."""
import base64, json, math, pathlib, struct

root = pathlib.Path("✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🔨️modules/🃏️card/🧩️extensions/🧊️model/🧫️fixtures")

def box(x0, y0, z0, x1, y1, z1):
    v = [(x1 if i & 1 else x0, y1 if i & 2 else y0, z1 if i & 4 else z0) for i in range(8)]
    f = [(0, 4, 6, 2), (1, 3, 7, 5), (0, 1, 5, 4), (2, 6, 7, 3), (0, 2, 3, 1), (4, 5, 7, 6)]
    return v, f

def triangles(v, f):
    return [(v[face[0]], v[face[i]], v[face[i + 1]]) for face in f for i in range(1, len(face) - 1)]

torus_v, torus_f = [], []
M, N = 32, 16
for i in range(M):
    for j in range(N):
        a, b = 2 * math.pi * i / M, 2 * math.pi * j / N
        r = 1 + 0.4 * math.cos(b)
        torus_v.append((round(r * math.cos(a), 6), round(0.4 * math.sin(b), 6), round(r * math.sin(a), 6)))
for i in range(M):
    for j in range(N):
        p = lambda i, j: (i % M) * N + j % N
        torus_f.append((p(i, j), p(i, j + 1), p(i + 1, j + 1), p(i + 1, j)))
(root / "torus.obj").write_text("# torus, quads\no torus\n" + "".join("v %g %g %g\n" % v for v in torus_v) + "".join("f " + " ".join(str(k + 1) for k in f) + "\n" for f in torus_f))

outline = [(0, 0), (3, 0), (3, 1), (1, 1), (1, 3), (0, 3)]
n = len(outline)
bracket_v = [(x, y, 0) for x, y in outline] + [(x, y, 1) for x, y in outline]
front = [i + n for i in range(n)]
back = [0] + list(reversed(range(1, n)))
sides = [(i, (i + 1) % n, (i + 1) % n + n, i + n) for i in range(n)]
(root / "bracket.obj").write_text("".join("v %g %g %g\n" % v for v in bracket_v) + "".join("f " + " ".join("%d//1" % (k + 1) for k in f) + "\n" for f in [front, back] + sides))

def stl_ascii(name, tris):
    out = "solid %s\n" % name
    for t in tris:
        out += " facet normal 0 0 0\n  outer loop\n" + "".join("   vertex %g %g %g\n" % p for p in t) + "  endloop\n endfacet\n"
    return out + "endsolid %s\n" % name

stairs = sum((triangles(*box(i, 0, 0, i + 1, i + 1, 2)) for i in range(3)), [])
(root / "stairs.stl").write_text(stl_ascii("stairs", stairs))
portal = sum((triangles(*box(*b)) for b in [(0, 0, 0, 1, 3, 1), (3, 0, 0, 4, 3, 1), (0, 3, 0, 4, 4, 1)]), [])
(root / "portal.stl").write_bytes(b"portal".ljust(80, b"\0") + struct.pack("<I", len(portal)) + b"".join(struct.pack("<12fH", 0, 0, 0, *[c for p in t for c in p], 0) for t in portal))

S, R = 24, 12
sphere_v = [(0.0, 1.0, 0.0)]
for j in range(1, R):
    for i in range(S):
        a, b = 2 * math.pi * i / S, math.pi * j / R
        sphere_v.append((round(math.sin(b) * math.sin(a), 6), round(math.cos(b), 6), round(math.sin(b) * math.cos(a), 6)))
sphere_v.append((0.0, -1.0, 0.0))
q = lambda j, i: 1 + (j - 1) * S + i % S
sphere_f = [(0, q(1, i), q(1, i + 1)) for i in range(S)]
sphere_f += [(q(j, i), q(j + 1, i), q(j + 1, i + 1), q(j, i + 1)) for j in range(1, R - 1) for i in range(S)]
sphere_f += [(len(sphere_v) - 1, q(R - 1, i + 1), q(R - 1, i)) for i in range(S)]
header = lambda kind, v, f: "ply\nformat %s 1.0\ncomment fixture\nelement vertex %d\nproperty float x\nproperty float y\nproperty float z\nelement face %d\nproperty list uchar int vertex_indices\nend_header\n" % (kind, len(v), len(f))
(root / "sphere.ply").write_text(header("ascii", sphere_v, sphere_f) + "".join("%g %g %g\n" % v for v in sphere_v) + "".join("%d %s\n" % (len(f), " ".join(map(str, f))) for f in sphere_f))
pyramid_v = [(-1, 0, -1), (1, 0, -1), (1, 0, 1), (-1, 0, 1), (0, 1.5, 0)]
pyramid_f = [(0, 1, 2, 3), (0, 4, 1), (1, 4, 2), (2, 4, 3), (3, 4, 0)]
for name, kind, e in [("pyramid-le.ply", "binary_little_endian", "<"), ("pyramid-be.ply", "binary_big_endian", ">")]:
    data = header(kind, pyramid_v, pyramid_f).encode()
    data += b"".join(struct.pack(e + "3f", *v) for v in pyramid_v) + b"".join(struct.pack(e + "B%di" % len(f), len(f), *f) for f in pyramid_f)
    (root / name).write_bytes(data)

cube_v, cube_f = box(-0.5, -0.5, -0.5, 0.5, 0.5, 0.5)
indices = [k for face in cube_f for i in (1, 2) for k in (face[0], face[i], face[i + 1])]
blob = b"".join(struct.pack("<3f", *v) for v in cube_v) + struct.pack("<%dH" % len(indices), *indices)
document = {
    "asset": {"version": "2.0"}, "scene": 0, "scenes": [{"nodes": [0]}],
    "nodes": [{"children": [1, 2], "rotation": [0, round(math.sin(math.pi / 12), 9), 0, round(math.cos(math.pi / 12), 9)]}, {"mesh": 0}, {"mesh": 0, "translation": [1.25, 0.25, 0.5], "scale": [0.5, 1.5, 0.5]}],
    "meshes": [{"primitives": [{"attributes": {"POSITION": 0}, "indices": 1}]}],
    "accessors": [{"bufferView": 0, "componentType": 5126, "count": 8, "type": "VEC3", "min": [-0.5] * 3, "max": [0.5] * 3}, {"bufferView": 1, "componentType": 5123, "count": len(indices), "type": "SCALAR"}],
    "bufferViews": [{"buffer": 0, "byteOffset": 0, "byteLength": 96}, {"buffer": 0, "byteOffset": 96, "byteLength": len(indices) * 2}],
    "buffers": [{"byteLength": len(blob)}],
}
text = json.dumps(document, separators=(",", ":")).encode()
text += b" " * (-len(text) % 4)
blob += b"\0" * (-len(blob) % 4)
(root / "blocks.glb").write_bytes(struct.pack("<4sII", b"glTF", 2, 28 + len(text) + len(blob)) + struct.pack("<I4s", len(text), b"JSON") + text + struct.pack("<I4s", len(blob), b"BIN\0") + blob)
document["buffers"][0]["uri"] = "data:application/octet-stream;base64," + base64.b64encode(blob).decode()
document["nodes"] = [{"mesh": 0, "matrix": [2, 0, 0, 0, 0, 0.5, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1]}]
(root / "slab.gltf").write_text(json.dumps(document, indent=1))

(root / "broken.obj").write_text("v 0 0 0\nv 1 0 0\nf 1 2 3\n")
(root / "empty.obj").write_text("v 0 0 0\n# no faces\n")
(root / "truncated.glb").write_bytes((root / "blocks.glb").read_bytes()[:200])
(root / "truncated.stl").write_bytes((root / "portal.stl").read_bytes()[:-7])
(root / "truncated.ply").write_bytes((root / "pyramid-le.ply").read_bytes()[:-3])
document["buffers"][0]["uri"] = "slab.bin"
(root / "external.gltf").write_text(json.dumps(document))

cases = {
    "default": ("{}", None),
    "cube lines": ('{"style":"lines"}', None),
    "cube perspective shaded": ('{"projection":"perspective","style":"shaded","yaw":30}', None),
    "torus": ('{"pitch":40}', "torus.obj"),
    "torus lines": ('{"pitch":40,"style":"lines"}', "torus.obj"),
    "bracket perspective": ('{"projection":"perspective","style":"lines","yaw":-40}', "bracket.obj"),
    "stairs": ('{"background":"#f1f5f9ff","yaw":-30}', "stairs.stl"),
    "portal perspective": ('{"color":"#fbbf24ff","lineColor":"#7c2d12ff","lineWidth":2,"projection":"perspective","yaw":20,"pitch":15}', "portal.stl"),
    "sphere shaded": ('{"color":"#60a5faff","style":"shaded"}', "sphere.ply"),
    "pyramid little endian": ('{"roll":15,"style":"lines"}', "pyramid-le.ply"),
    "pyramid big endian zoomed": ('{"zoom":1.8}', "pyramid-be.ply"),
    "blocks glb": ('{"pitch":20,"yaw":25}', "blocks.glb"),
    "slab gltf lines": ('{"creaseAngle":10,"style":"lines"}', "slab.gltf"),
}
for name, pick in [("cases.json", 0), ("assets.json", 1)]:
    (root / ("🔣️" + name)).write_text(json.dumps({k: v[pick] for k, v in cases.items() if v[pick] is not None}, indent=2) + "\n")
