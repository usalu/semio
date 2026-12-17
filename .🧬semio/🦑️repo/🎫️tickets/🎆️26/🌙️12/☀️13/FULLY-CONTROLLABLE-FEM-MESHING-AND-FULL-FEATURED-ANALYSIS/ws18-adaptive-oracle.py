"""Independent numpy/scipy oracle of the ZZ error indicator on an L-shaped Tri3 mesh and a Tet4 brick:
CST and Tet4 plane/solid solves, volume/area-weighted nodal stress averaging and the energy-norm error of
the recovered against the computed stress. Usage: python ws18-adaptive-oracle.py <output.json>"""
import json
import sys

import numpy as np
import scipy.sparse as sp
import scipy.sparse.linalg as spl

E, NU, T = 1000.0, 0.3, 0.1


def solve(n_dof, elements, k_of, fixed_dofs, force):
    rows, cols, vals = [], [], []
    for dofs, ke in elements_k(elements, k_of):
        for a, da in enumerate(dofs):
            for b, db in enumerate(dofs):
                rows.append(da), cols.append(db), vals.append(ke[a, b])
    k = sp.csr_matrix((vals, (rows, cols)), shape=(n_dof, n_dof))
    free = np.setdiff1d(np.arange(n_dof), fixed_dofs)
    u = np.zeros(n_dof)
    u[free] = spl.spsolve(k[free][:, free].tocsc(), force[free])
    return u


def elements_k(elements, k_of):
    for element in elements:
        yield k_of(element)


def tri_d():
    return E / (1 - NU**2) * np.array([[1, NU, 0], [NU, 1, 0], [0, 0, (1 - NU) / 2]])


def tri_b(xy):
    (x1, y1), (x2, y2), (x3, y3) = xy
    area2 = (x2 - x1) * (y3 - y1) - (x3 - x1) * (y2 - y1)
    b, c = [y2 - y3, y3 - y1, y1 - y2], [x3 - x2, x1 - x3, x2 - x1]
    bm = np.zeros((3, 6))
    for k in range(3):
        bm[0, 2 * k], bm[1, 2 * k + 1], bm[2, 2 * k], bm[2, 2 * k + 1] = b[k], c[k], c[k], b[k]
    return bm / area2, abs(area2) / 2


def zz(measure, corner_nodes, stress, rule, compliance, positions_weight, weight_of, n_nodes):
    comp = stress.shape[1]
    sums, weights = np.zeros((n_nodes, comp)), np.zeros(n_nodes)
    for e, nodes in enumerate(corner_nodes):
        for node in nodes:
            sums[node] += measure[e] * stress[e]
            weights[node] += measure[e]
    nodal = sums / weights[:, None]
    energy = error = 0.0
    eta, element_energy = [], []
    for e, nodes in enumerate(corner_nodes):
        ee = ei = 0.0
        for bary, w in rule:
            star = sum(b * nodal[n] for b, n in zip(bary, nodes))
            delta = star - stress[e]
            ee += w * measure[e] * weight_of * stress[e] @ compliance @ stress[e]
            ei += w * measure[e] * weight_of * delta @ compliance @ delta
        energy += ee
        error += ei
        eta.append(float(np.sqrt(ei)))
        element_energy.append(float(ee))
    return dict(energy=float(energy), errorSquared=float(error), relativePercent=float(100 * np.sqrt(error / (energy + error))), eta=eta, elementEnergy=element_energy)


def l_shape(h=0.25):
    cells = int(round(1 / h))
    ids, coords = {}, []

    def node(i, j):
        if (i, j) not in ids:
            ids[(i, j)] = len(coords)
            coords.append((i * h, j * h))
        return ids[(i, j)]

    tris = []
    for j in range(2 * cells):
        for i in range(2 * cells):
            if i >= cells and j >= cells:
                continue
            a, b, c, d = node(i, j), node(i + 1, j), node(i + 1, j + 1), node(i, j + 1)
            tris += [(a, b, c), (a, c, d)]
    fixed = [ids[(i, 2 * cells)] for i in range(cells + 1) if (i, 2 * cells) in ids]
    right = sorted(j for (i, j) in ids if i == 2 * cells)
    loads = {}
    for j0, j1 in zip(right, right[1:]):
        for j in (j0, j1):
            loads[ids[(2 * cells, j)]] = loads.get(ids[(2 * cells, j)], 0.0) - 0.5 * h
    n_dof = 2 * len(coords)
    fixed_dofs = np.array([2 * n + c for n in fixed for c in (0, 1)])
    force = np.zeros(n_dof)
    for n, f in loads.items():
        force[2 * n + 1] += f
    d = tri_d()
    pos = np.array(coords)

    def k_of(tri):
        bm, area = tri_b(pos[list(tri)])
        dofs = [2 * n + c for n in tri for c in (0, 1)]
        return dofs, T * area * bm.T @ d @ bm

    u = solve(n_dof, tris, k_of, fixed_dofs, force)
    stress, measure = [], []
    for tri in tris:
        bm, area = tri_b(pos[list(tri)])
        stress.append(d @ bm @ np.array([u[2 * n + c] for n in tri for c in (0, 1)]))
        measure.append(area)
    dinv = np.linalg.inv(d)
    rule = [((0.5, 0.5, 0.0), 1 / 3), ((0.0, 0.5, 0.5), 1 / 3), ((0.5, 0.0, 0.5), 1 / 3)]
    result = zz(np.array(measure), tris, np.array(stress), rule, dinv, None, T, len(coords))
    return dict(nodes=[list(c) for c in coords], tris=[list(t) for t in tris], fixed=fixed, loads=[[n, 0.0, f] for n, f in loads.items()], e=E, nu=NU, thickness=T, expected=result, maxDisplacement=float(np.abs(u).max()))


def tet_d():
    f = E / ((1 + NU) * (1 - 2 * NU))
    d = np.zeros((6, 6))
    d[:3, :3] = f * NU
    for i in range(3):
        d[i, i] = f * (1 - NU)
        d[3 + i, 3 + i] = f * (1 - 2 * NU) / 2
    return d


def tet_b(xyz):
    m = np.hstack([np.ones((4, 1)), xyz])
    inv = np.linalg.inv(m)
    grads = inv[1:, :].T
    volume = abs(np.linalg.det(m)) / 6
    bm = np.zeros((6, 12))
    for k in range(4):
        gx, gy, gz = grads[k]
        bm[0, 3 * k], bm[1, 3 * k + 1], bm[2, 3 * k + 2] = gx, gy, gz
        bm[3, 3 * k], bm[3, 3 * k + 1] = gy, gx
        bm[4, 3 * k + 1], bm[4, 3 * k + 2] = gz, gy
        bm[5, 3 * k], bm[5, 3 * k + 2] = gz, gx
    return bm, volume


def brick(nx=4, ny=1, nz=1, lx=4.0, ly=1.0, lz=1.0):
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
    fixed = [n for (i, j, k), n in ids.items() if i == 0]
    tip = [n for (i, j, k), n in ids.items() if i == nx]
    n_dof = 3 * len(coords)
    fixed_dofs = np.array([3 * n + c for n in fixed for c in range(3)])
    force = np.zeros(n_dof)
    loads = []
    for n in tip:
        force[3 * n + 2] = -1.0 / len(tip)
        loads.append([n, 0.0, 0.0, -1.0 / len(tip)])
    d = tet_d()

    def k_of(tet):
        bm, v = tet_b(pos[list(tet)])
        dofs = [3 * n + c for n in tet for c in range(3)]
        return dofs, v * bm.T @ d @ bm

    u = solve(n_dof, tets, k_of, fixed_dofs, force)
    stress, measure = [], []
    for tet in tets:
        bm, v = tet_b(pos[list(tet)])
        stress.append(d @ bm @ np.array([u[3 * n + c] for n in tet for c in range(3)]))
        measure.append(v)
    s = 2 * (1 + NU)
    compliance = np.array([[1, -NU, -NU, 0, 0, 0], [-NU, 1, -NU, 0, 0, 0], [-NU, -NU, 1, 0, 0, 0], [0, 0, 0, s, 0, 0], [0, 0, 0, 0, s, 0], [0, 0, 0, 0, 0, s]]) / E
    a, b = 0.5854101966249685, 0.1381966011250105
    rule = [((a, b, b, b), 0.25), ((b, a, b, b), 0.25), ((b, b, a, b), 0.25), ((b, b, b, a), 0.25)]
    result = zz(np.array(measure), tets, np.array(stress), rule, compliance, None, 1.0, len(coords))
    return dict(nodes=[list(c) for c in coords], tets=[list(t) for t in tets], fixed=fixed, loads=loads, e=E, nu=NU, expected=result, maxDisplacement=float(np.abs(u).max()))


if __name__ == "__main__":
    out = dict(lShape=l_shape(), brick=brick())
    with open(sys.argv[1], "w", encoding="utf-8") as handle:
        json.dump(out, handle)
    for key in out:
        print(key, out[key]["expected"]["relativePercent"], len(out[key]["expected"]["eta"]))
