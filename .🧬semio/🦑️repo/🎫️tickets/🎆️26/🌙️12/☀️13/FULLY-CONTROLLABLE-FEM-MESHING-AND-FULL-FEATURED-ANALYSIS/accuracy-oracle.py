"""Independent numpy oracle of the engine accuracy tests: CST plane stress/strain solve, principal
stresses, area-weighted stress recovery and the Zienkiewicz-Zhu indicator on a small structured mesh.
Usage: python accuracy-oracle.py <output.json>"""
import json
import sys

import numpy as np

E, NU, T = 1000.0, 0.3, 0.1
L, H, NX, NY = 3.0, 2.0, 3, 2


def node_id(i, j):
    return f"n{i}_{j}"


nodes = {node_id(i, j): (L * i / NX, H * j / NY) for j in range(NY + 1) for i in range(NX + 1)}
order = list(nodes)
slot = {name: k for k, name in enumerate(order)}
triangles = []
for j in range(NY):
    for i in range(NX):
        a, b, c, d = node_id(i, j), node_id(i + 1, j), node_id(i + 1, j + 1), node_id(i, j + 1)
        triangles.append((a, b, c))
        triangles.append((a, c, d))
fixed = [node_id(0, j) for j in range(NY + 1)]
loads = {node_id(NX, j): (0.5, -1.5) for j in range(NY + 1)}


def d_matrix(kind):
    if kind == "planeStress":
        return E / (1 - NU**2) * np.array([[1, NU, 0], [NU, 1, 0], [0, 0, (1 - NU) / 2]])
    f = E / ((1 + NU) * (1 - 2 * NU))
    return f * np.array([[1 - NU, NU, 0], [NU, 1 - NU, 0], [0, 0, (1 - 2 * NU) / 2]])


def b_matrix(xy):
    (x1, y1), (x2, y2), (x3, y3) = xy
    area2 = (x2 - x1) * (y3 - y1) - (x3 - x1) * (y2 - y1)
    b = [y2 - y3, y3 - y1, y1 - y2]
    c = [x3 - x2, x1 - x3, x2 - x1]
    bm = np.zeros((3, 6))
    for k in range(3):
        bm[0, 2 * k] = b[k]
        bm[1, 2 * k + 1] = c[k]
        bm[2, 2 * k] = c[k]
        bm[2, 2 * k + 1] = b[k]
    return bm / area2, abs(area2) / 2


def principal(s):
    sxx, syy, sxy, szz = s
    centre, radius = (sxx + syy) / 2, np.hypot((sxx - syy) / 2, sxy)
    s1, s2 = centre + radius, centre - radius
    tau = (max(s1, szz) - min(s2, szz)) / 2
    return {"s1": s1, "s2": s2, "s3": szz, "maxShear": tau, "angleDeg": float(np.degrees(0.5 * np.arctan2(2 * sxy, sxx - syy)))}


def solve(kind):
    d = d_matrix(kind)
    compliance = np.linalg.inv(d)
    n = 2 * len(order)
    k = np.zeros((n, n))
    pieces = []
    for tri in triangles:
        xy = [nodes[name] for name in tri]
        bm, area = b_matrix(xy)
        ke = bm.T @ d @ bm * area * T
        dofs = [2 * slot[name] + c for name in tri for c in range(2)]
        k[np.ix_(dofs, dofs)] += ke
        pieces.append((tri, xy, bm, area, dofs))
    f = np.zeros(n)
    for name, (fx, fy) in loads.items():
        f[2 * slot[name]] += fx
        f[2 * slot[name] + 1] += fy
    free = [i for name in order if name not in fixed for i in (2 * slot[name], 2 * slot[name] + 1)]
    u = np.zeros(n)
    u[free] = np.linalg.solve(k[np.ix_(free, free)], f[free])
    elements, sigma_h = [], []
    for tri, xy, bm, area, dofs in pieces:
        s = d @ (bm @ u[dofs])
        szz = NU * (s[0] + s[1]) if kind == "planeStrain" else 0.0
        sigma_h.append(s)
        elements.append({"stress": [s[0], s[1], s[2], szz], "principal": principal((s[0], s[1], s[2], szz))})
    sums, weights = {}, {}
    for (tri, xy, bm, area, dofs), s in zip(pieces, sigma_h):
        for name in tri:
            sums[name] = sums.get(name, 0) + area * s
            weights[name] = weights.get(name, 0) + area
    star = {name: sums[name] / weights[name] for name in sums}
    rule = [((2 / 3, 1 / 6, 1 / 6), 1 / 6), ((1 / 6, 2 / 3, 1 / 6), 1 / 6), ((1 / 6, 1 / 6, 2 / 3), 1 / 6)]
    energy, err2, etas = 0.0, 0.0, []
    for (tri, xy, bm, area, dofs), s in zip(pieces, sigma_h):
        e_el = e_err = 0.0
        for bary, w in rule:
            sstar = sum(bary[c] * star[tri[c]] for c in range(3))
            delta = sstar - s
            e_el += w * 2 * area * T * s @ compliance @ s
            e_err += w * 2 * area * T * delta @ compliance @ delta
        energy += e_el
        err2 += e_err
        etas.append(float(np.sqrt(e_err)))
    return {
        "displacements": {name: [u[2 * slot[name]], u[2 * slot[name] + 1]] for name in order},
        "elements": elements,
        "zz": {"etas": etas, "energy": energy, "errorSquared": err2, "relativePercent": 100 * float(np.sqrt(err2 / (energy + err2)))},
    }


tensors = [[120.0, -40.0, 15.0, 30.0, -20.0, 10.0], [50.0, 50.0, 50.0, 0.0, 0.0, 0.0], [10.0, -30.0, 0.0, 25.0, 0.0, 0.0], [-5.0, 80.0, 20.0, 12.0, -33.0, 41.0]]
solid = []
for sxx, syy, szz, sxy, syz, sxz in tensors:
    w = np.sort(np.linalg.eigvalsh(np.array([[sxx, sxy, sxz], [sxy, syy, syz], [sxz, syz, szz]])))[::-1]
    solid.append({"tensor": [sxx, syy, szz, sxy, syz, sxz], "s1": w[0], "s2": w[1], "s3": w[2], "maxShear": (w[0] - w[2]) / 2})

fixture = {
    "oracle": f"NumPy {np.__version__} dense CST assembly, numpy.linalg.solve and numpy.linalg.eigvalsh; independent ZZ recovery",
    "material": {"e": E, "nu": NU, "thickness": T},
    "nodes": [{"id": name, "x": nodes[name][0], "y": nodes[name][1]} for name in order],
    "triangles": [list(tri) for tri in triangles],
    "fixed": fixed,
    "loads": [{"node": name, "fx": fx, "fy": fy} for name, (fx, fy) in loads.items()],
    "planeStress": solve("planeStress"),
    "planeStrain": solve("planeStrain"),
    "solidPrincipal": solid,
}
with open(sys.argv[1], "w", encoding="utf-8", newline="\n") as handle:
    json.dump(fixture, handle, indent=2)
    handle.write("\n")
