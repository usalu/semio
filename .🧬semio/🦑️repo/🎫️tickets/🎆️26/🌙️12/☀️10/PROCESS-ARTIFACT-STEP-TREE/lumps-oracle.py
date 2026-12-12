import json, sys, pathlib
import numpy as np
import manifold3d as m3d

FIXTURE = pathlib.Path(__file__).resolve().parents[7] / "🧰️framework/🔨️modules/🧊️3d/📐️brep/⚙️engine/🧪️tests/🧫️fixtures/🪓️lumps/🔣️.json"
if len(sys.argv) > 1:
    FIXTURE = pathlib.Path(sys.argv[1])

def cube(size, origin):
    return m3d.Manifold.cube(tuple(size), center=False).translate(tuple(origin))

fixture = json.loads(FIXTURE.read_text())
tol = fixture["tolerance"]
failures = 0
for case in fixture["cases"]:
    solid = cube(case["box"], (0, 0, 0))
    for tool in case["tools"]:
        solid = solid - cube(tool["size"], tool["min"])
    parts = sorted(solid.decompose(), key=lambda p: (round(p.to_mesh().vert_properties[:, :3].mean(axis=0)[0], 6), p.volume()))
    got = []
    for part in parts:
        mesh = part.to_mesh()
        v = mesh.vert_properties[:, :3].astype(np.float64)
        f = mesh.tri_verts
        a, b, c = v[f[:, 0]], v[f[:, 1]], v[f[:, 2]]
        signed = np.einsum("ij,ij->i", a, np.cross(b, c)) / 6.0
        volume = signed.sum()
        centre = ((a + b + c + 0) * signed[:, None] / 4.0).sum(axis=0) / volume
        parent = list(range(len(v)))
        def find(x):
            while parent[x] != x:
                parent[x] = parent[parent[x]]
                x = parent[x]
            return x
        for tri in f:
            parent[find(tri[1])] = find(tri[0])
            parent[find(tri[2])] = find(tri[0])
        shells = len({find(i) for i in set(f.flatten().tolist())})
        got.append((volume, centre, shells))
    got.sort(key=lambda g: (round(g[1][0], 5), round(g[1][1], 5), round(g[1][2], 5), g[0]))
    want = case["lumps"]
    ok = len(got) == len(want)
    if ok:
        for (volume, centre, shells), row in zip(got, want):
            ok &= shells == row["shells"] and abs(volume - row["volume"]) < 1e-4 and np.allclose(centre, row["center"], atol=1e-4)
    failures += not ok
    print(("PASS" if ok else "FAIL"), case["name"], "lumps", len(got), "expected", len(want), [(round(float(v), 6), n, [round(float(x), 6) for x in c]) for v, c, n in got])
sys.exit(1 if failures else 0)
