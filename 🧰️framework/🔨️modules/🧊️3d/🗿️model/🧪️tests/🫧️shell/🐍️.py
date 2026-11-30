"""🫧️ Oracle of the kernel outline shell: trimesh re-derives, from the very triangles the kernel tessellated, what `shellOf` claims.

Input: the path of a JSON document `{"cases": [...]}`; a case has a `name`, the base triangles (`positions`, `indices`), the `offset`, the `hull` triangles (`positions`, `indices`) and the `naive` hull positions (every vertex pushed along its own normal, the shell before the crease fix).
Output: JSON `{name: {...}}` with
- `hullWatertight`, `hullWindingConsistent`, `hullVolume` (signed, negative: the hull is wound inward) and `naiveWatertight`, of the position-welded meshes;
- `directionError`: the largest distance between a hull vertex and the base vertex pushed `offset` along trimesh's angle-weighted vertex normal of the welded base.
"""
import json
import sys

import numpy as np
import trimesh
from trimesh import grouping


def welded(positions, indices):
    vertices = np.array(positions, dtype=float).reshape(-1, 3)
    faces = np.array(indices, dtype=np.int64).reshape(-1, 3)
    unique, inverse = grouping.unique_rows(vertices, digits=7)
    return trimesh.Trimesh(vertices=vertices[unique], faces=inverse[faces], process=False), inverse


def answer(case):
    base, inverse = welded(case["positions"], case["indices"])
    hull, _ = welded(case["hull"]["positions"], case["hull"]["indices"])
    naive, _ = welded(case["naive"], case["hull"]["indices"])
    direction = base.vertex_normals[inverse]
    wanted = np.array(case["positions"], dtype=float).reshape(-1, 3) + direction * case["offset"]
    given = np.array(case["hull"]["positions"], dtype=float).reshape(-1, 3)
    return {
        "hullWatertight": bool(hull.is_watertight),
        "hullWindingConsistent": bool(hull.is_winding_consistent),
        "hullVolume": float(hull.volume),
        "naiveWatertight": bool(naive.is_watertight),
        "directionError": float(np.max(np.linalg.norm(given - wanted, axis=1))),
    }


if __name__ == "__main__":
    with open(sys.argv[1], encoding="utf8") as handle:
        cases = json.load(handle)["cases"]
    print(json.dumps({case["name"]: answer(case) for case in cases}))
