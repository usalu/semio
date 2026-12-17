"""Independent numpy/scipy oracle of the ZZ error of THERMALLY loaded models (mechanical stress D(eps - eps0)):
a constrained Tri3 bar and a constrained Tet4 bar, each heated on its left half. Reuses the ws18 oracle's
element matrices and ZZ recovery. Usage: python ws27-thermal-oracle.py <output.json>"""
import importlib.util
import json
import os
import sys

import numpy as np

here = os.path.dirname(os.path.abspath(__file__))
spec = importlib.util.spec_from_file_location("ws18", os.path.join(here, "ws18-adaptive-oracle.py"))
ws18 = importlib.util.module_from_spec(spec)
spec.loader.exec_module(ws18)

STRAIN = 1.0e-3


def tri_bar(nx=4, ny=2, h=0.5):
    ids, coords = {}, []

    def node(i, j):
        if (i, j) not in ids:
            ids[(i, j)] = len(coords)
            coords.append((i * h, j * h))
        return ids[(i, j)]

    tris = []
    for j in range(ny):
        for i in range(nx):
            a, b, c, d = node(i, j), node(i + 1, j), node(i + 1, j + 1), node(i, j + 1)
            tris += [(a, b, c), (a, c, d)]
    pos = np.array(coords)
    left = [n for (i, j), n in ids.items() if i == 0]
    right = [n for (i, j), n in ids.items() if i == nx]
    fixed = [(n, 0) for n in left] + [(n, 1) for n in left] + [(n, 0) for n in right]
    n_dof = 2 * len(coords)
    fixed_dofs = np.array([2 * n + c for n, c in fixed])
    d = ws18.tri_d()
    heated = [k for k, tri in enumerate(tris) if pos[list(tri)][:, 0].mean() < nx * h / 2]
    eps0 = np.array([STRAIN, STRAIN, 0.0])
    force = np.zeros(n_dof)
    for k in heated:
        bm, area = ws18.tri_b(pos[list(tris[k])])
        fe = ws18.T * area * bm.T @ d @ eps0
        for a, n in enumerate(tris[k]):
            force[2 * n] += fe[2 * a]
            force[2 * n + 1] += fe[2 * a + 1]

    def k_of(tri):
        bm, area = ws18.tri_b(pos[list(tri)])
        return [2 * n + c for n in tri for c in (0, 1)], ws18.T * area * bm.T @ d @ bm

    u = ws18.solve(n_dof, tris, k_of, fixed_dofs, force)
    stress, measure, total = [], [], []
    for k, tri in enumerate(tris):
        bm, area = ws18.tri_b(pos[list(tri)])
        strain = bm @ np.array([u[2 * n + c] for n in tri for c in (0, 1)])
        stress.append(d @ (strain - (eps0 if k in heated else 0.0)))
        total.append(d @ strain)
        measure.append(area)
    dinv = np.linalg.inv(d)
    rule = [((0.5, 0.5, 0.0), 1 / 3), ((0.0, 0.5, 0.5), 1 / 3), ((0.5, 0.0, 0.5), 1 / 3)]
    expected = ws18.zz(np.array(measure), tris, np.array(stress), rule, dinv, None, ws18.T, len(coords))
    total_strain = ws18.zz(np.array(measure), tris, np.array(total), rule, dinv, None, ws18.T, len(coords))
    return dict(nodes=[list(c) for c in coords], tris=[list(t) for t in tris], fixed=[[n, c] for n, c in fixed], heated=heated, strain=STRAIN, e=ws18.E, nu=ws18.NU, thickness=ws18.T, expected=expected, totalStrainPercent=total_strain["relativePercent"], maxDisplacement=float(np.abs(u).max()))


def tet_bar(nx=4, ny=1, nz=1, lx=4.0, ly=1.0, lz=1.0):
    ids, coords = {}, []

    def node(i, j, k):
        if (i, j, k) not in ids:
            ids[(i, j, k)] = len(coords)
            coords.append((lx * i / nx, ly * j / ny, lz * k / nz))
        return ids[(i, j, k)]

    tets = []
    for k in range(nz):
        for j in range(ny):
            for i in range(nx):
                c = [node(i + dx, j + dy, k + dz) for dz in (0, 1) for dy in (0, 1) for dx in (0, 1)]
                for t in ([0, 1, 3, 7], [0, 3, 2, 7], [0, 2, 6, 7], [0, 6, 4, 7], [0, 4, 5, 7], [0, 5, 1, 7]):
                    tets.append(tuple(c[v] for v in t))
    pos = np.array(coords)
    fixed = [n for (i, j, k), n in ids.items() if i in (0, nx)]
    n_dof = 3 * len(coords)
    fixed_dofs = np.array([3 * n + c for n in fixed for c in range(3)])
    d = ws18.tet_d()
    heated = [k for k, tet in enumerate(tets) if pos[list(tet)][:, 0].mean() < lx / 2]
    eps0 = np.array([STRAIN, STRAIN, STRAIN, 0.0, 0.0, 0.0])
    force = np.zeros(n_dof)
    for k in heated:
        bm, volume = ws18.tet_b(pos[list(tets[k])])
        fe = volume * bm.T @ d @ eps0
        for a, n in enumerate(tets[k]):
            force[3 * n:3 * n + 3] += fe[3 * a:3 * a + 3]

    def k_of(tet):
        bm, volume = ws18.tet_b(pos[list(tet)])
        return [3 * n + c for n in tet for c in range(3)], volume * bm.T @ d @ bm

    u = ws18.solve(n_dof, tets, k_of, fixed_dofs, force)
    stress, measure = [], []
    for k, tet in enumerate(tets):
        bm, volume = ws18.tet_b(pos[list(tet)])
        strain = bm @ np.array([u[3 * n + c] for n in tet for c in range(3)])
        stress.append(d @ (strain - (eps0 if k in heated else 0.0)))
        measure.append(volume)
    s = 2 * (1 + ws18.NU)
    nu = ws18.NU
    compliance = np.array([[1, -nu, -nu, 0, 0, 0], [-nu, 1, -nu, 0, 0, 0], [-nu, -nu, 1, 0, 0, 0], [0, 0, 0, s, 0, 0], [0, 0, 0, 0, s, 0], [0, 0, 0, 0, 0, s]]) / ws18.E
    a, b = 0.5854101966249685, 0.1381966011250105
    rule = [((a, b, b, b), 0.25), ((b, a, b, b), 0.25), ((b, b, a, b), 0.25), ((b, b, b, a), 0.25)]
    expected = ws18.zz(np.array(measure), tets, np.array(stress), rule, compliance, None, 1.0, len(coords))
    return dict(nodes=[list(c) for c in coords], tets=[list(t) for t in tets], fixed=fixed, heated=heated, strain=STRAIN, e=ws18.E, nu=ws18.NU, expected=expected, maxDisplacement=float(np.abs(u).max()))


if __name__ == "__main__":
    out = dict(triBar=tri_bar(), tetBar=tet_bar())
    with open(sys.argv[1], "w", encoding="utf-8") as handle:
        json.dump(out, handle)
    for key in out:
        print(key, out[key]["expected"]["relativePercent"], len(out[key]["expected"]["eta"]), len(out[key]["heated"]))
