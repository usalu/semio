"""🌀️ NumPy/SciPy oracle of the uniform stress states in `../🧫️fixtures/🌀️uniform-states/🔣️.json`.

Meshes each block with its own Kuhn tetrahedra, assembles the four-node elements with consistent face tractions, consistent face springs and thermal loads, solves with a sparse direct solver and checks the closed-form numbers of the fixture.

usage: python 🐍️.py
"""
import itertools
import json
import pathlib

import numpy as np
import scipy.sparse as sp
import scipy.sparse.linalg as spla

FIXTURE = pathlib.Path(__file__).parent.parent / "🧫️fixtures" / "🌀️uniform-states" / "🔣️.json"
DOFS = ["Tx", "Ty", "Tz"]


def mesh(length, width, height, cells):
    axes = [np.linspace(0.0, size, count + 1) for size, count in zip((length, width, height), cells)]
    index = {key: n for n, key in enumerate(itertools.product(*(range(count + 1) for count in cells)))}
    points = np.array([[axes[d][key[d]] for d in range(3)] for key in index])
    tets = []
    for corner in itertools.product(*(range(count) for count in cells)):
        for order in itertools.permutations(range(3)):
            walk = [np.array(corner)]
            for d in order:
                walk.append(walk[-1] + np.eye(3, dtype=int)[d])
            tets.append([index[tuple(step)] for step in walk])
    return points, tets


def face_triangles(tets, points, x):
    return [tri for tet in tets for tri in itertools.combinations(tet, 3) if np.all(np.abs(points[list(tri), 0] - x) < 1e-12)]


def elasticity(e, nu):
    lam, mu = e * nu / ((1 + nu) * (1 - 2 * nu)), e / (2 * (1 + nu))
    d = np.zeros((6, 6))
    d[:3, :3] = lam
    d[:3, :3] += 2 * mu * np.eye(3)
    d[3:, 3:] = mu * np.eye(3)
    return d


def solve(document):
    solid, material = document["solids"][0], document["materials"][0]
    length, width = solid["outline"][2]
    points, tets = mesh(length, width, solid["height"], (4, 2, 2))
    d = elasticity(material["e"], material["nu"])
    size = 3 * len(points)
    stiffness, load = sp.lil_matrix((size, size)), np.zeros(size)
    heating = sum(item["deltaT"] for item in document["loadCases"][0]["loads"] if item["kind"] == "thermal")
    strain = material["alpha"] * heating * np.array([1, 1, 1, 0, 0, 0])
    for tet in tets:
        shape = np.column_stack([np.ones(4), points[tet]])
        grad = np.linalg.inv(shape)[1:].T
        volume = abs(np.linalg.det(shape)) / 6
        b = np.zeros((6, 12))
        for n, (gx, gy, gz) in enumerate(grad):
            b[:, 3 * n:3 * n + 3] = [[gx, 0, 0], [0, gy, 0], [0, 0, gz], [gy, gx, 0], [0, gz, gy], [gz, 0, gx]]
        dofs = [3 * node + axis for node in tet for axis in range(3)]
        stiffness[np.ix_(dofs, dofs)] += volume * b.T @ d @ b
        load[dofs] += volume * b.T @ d @ strain
    external = load.copy()
    at = {0: 0.0, 1: None, 3: length, 5: 0.0}
    for item in document["loadCases"][0]["loads"]:
        if item["kind"] == "face":
            for tri in face_triangles(tets, points, at[item["face"]]):
                a, b_, c = points[list(tri)]
                area = np.linalg.norm(np.cross(b_ - a, c - a)) / 2
                for node in tri:
                    external[3 * node:3 * node + 3] += area / 3 * np.array([item["fx"], item["fy"], item["fz"]])
    fixed = set()
    nodes = {node["id"]: np.array([node["x"], node["y"], node["z"]]) for node in document["nodes"]}
    for support in document["supports"]:
        if support["nodeId"]:
            members = [int(np.argmin(np.linalg.norm(points - nodes[support["nodeId"]], axis=1)))]
        else:
            x = at[support["face"]["index"]]
            members = [n for n, point in enumerate(points) if abs(point[0] - x) < 1e-12]
            spring = support.get("spring", {})
            for tri in face_triangles(tets, points, x):
                a, b_, c = points[list(tri)]
                area = np.linalg.norm(np.cross(b_ - a, c - a)) / 2
                for i, j in itertools.product(range(3), repeat=2):
                    for axis, key in enumerate(("tx", "ty", "tz")):
                        stiffness[3 * tri[i] + axis, 3 * tri[j] + axis] += spring.get(key, 0.0) * area / 12 * (2 if i == j else 1)
        fixed.update(3 * node + DOFS.index(dof) for node in members for dof in support["fixed"])
    free = [n for n in range(size) if n not in fixed]
    matrix = stiffness.tocsr()
    u = np.zeros(size)
    u[free] = spla.spsolve(matrix[free][:, free].tocsc(), external[free])
    reactions = matrix @ u - external
    start = [3 * n for n, point in enumerate(points) if abs(point[0]) < 1e-12 and 3 * n in fixed]
    return points, u.reshape(-1, 3), float(reactions[start].sum())


for case in json.loads(FIXTURE.read_text(encoding="utf-8"))["cases"]:
    points, u, reaction = solve(case["document"])
    probe = int(np.argmin(np.linalg.norm(points - np.array(case["probe"]), axis=1)))
    np.testing.assert_allclose(u[probe], case["displacement"], rtol=1e-9, atol=1e-12, err_msg=case["id"])
    np.testing.assert_allclose(reaction, case["reactionXAtStart"], rtol=1e-9, atol=1e-9, err_msg=case["id"])
    print(case["id"], "ok")
