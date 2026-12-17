"""🔟️ Independent NumPy/SciPy oracle of the ten-node quadratic tetrahedron: element matrices from monomial-inverted shape functions integrated on a collapsed Gauss-Legendre rule, the exactness of the engine's tetrahedron rules, and sparse cantilever solves with modal analysis."""

import itertools
import json
import sys
from math import factorial
from pathlib import Path

import numpy as np
import scipy.sparse as sp
import scipy.sparse.linalg as spla
from numpy.polynomial.legendre import leggauss
from scipy.optimize import least_squares

EDGES = [(0, 1), (1, 2), (2, 0), (0, 3), (1, 3), (2, 3)]
CORNERS = np.array([[0, 0, 0], [1, 0, 0], [0, 1, 0], [0, 0, 1]], dtype=float)
REFERENCE = np.vstack([CORNERS, [(CORNERS[a] + CORNERS[b]) / 2 for a, b in EDGES]])


def monomials(x, y, z):
    """📐️ Quadratic monomials and their parametric derivatives."""
    values = np.array([1, x, y, z, x * x, y * y, z * z, x * y, y * z, x * z])
    dx = np.array([0, 1, 0, 0, 2 * x, 0, 0, y, 0, z])
    dy = np.array([0, 0, 1, 0, 0, 2 * y, 0, x, z, 0])
    dz = np.array([0, 0, 0, 1, 0, 0, 2 * z, 0, y, x])
    return values, dx, dy, dz


COEFFICIENTS = np.linalg.inv(np.array([monomials(*node)[0] for node in REFERENCE]))


def shape(x, y, z):
    """📐️ Shape values and derivatives from the inverted monomial Vandermonde matrix."""
    values, dx, dy, dz = monomials(x, y, z)
    return values @ COEFFICIENTS, np.column_stack((dx @ COEFFICIENTS, dy @ COEFFICIENTS, dz @ COEFFICIENTS))


def collapsed_rule(order=6):
    """🎯️ Collapsed tensor Gauss rule on the unit tetrahedron, exact far beyond degree 5."""
    nodes, weights = leggauss(order)
    nodes, weights = (nodes + 1) / 2, weights / 2
    rule = []
    for u, wu in zip(nodes, weights):
        for v, wv in zip(nodes, weights):
            for w, ww in zip(nodes, weights):
                rule.append((u, v * (1 - u), w * (1 - u) * (1 - v), wu * wv * ww * (1 - u) ** 2 * (1 - v)))
    return rule


def triangle_rule(order=6):
    nodes, weights = leggauss(order)
    nodes, weights = (nodes + 1) / 2, weights / 2
    return [(u, v * (1 - u), wu * wv * (1 - u)) for u, wu in zip(nodes, weights) for v, wv in zip(nodes, weights)]


def exact_monomial(a, b, c):
    return factorial(a) * factorial(b) * factorial(c) / factorial(a + b + c + 3)


def rule_residual(points, weights, degree):
    worst = 0.0
    for a, b, c in itertools.product(range(degree + 1), repeat=3):
        if a + b + c <= degree:
            value = sum(w * x**a * y**b * z**c for (x, y, z), w in zip(points, weights))
            worst = max(worst, abs(value - exact_monomial(a, b, c)))
    return worst


def four_point_rule():
    a = (5 - np.sqrt(5)) / 20
    b = 1 - 3 * a
    bary = [(b, a, a, a), (a, b, a, a), (a, a, b, a), (a, a, a, b)]
    return [(l[1], l[2], l[3]) for l in bary], [1 / 24] * 4


def orbit4(a):
    b = 1 - 3 * a
    return [(b, a, a, a), (a, b, a, a), (a, a, b, a), (a, a, a, b)]


def orbit6(a):
    b = 0.5 - a
    return [(a, a, b, b), (a, b, a, b), (a, b, b, a), (b, a, a, b), (b, a, b, a), (b, b, a, a)]


def fourteen_point_rule():
    """🎯️ The positive-weight degree-5 rule with 14 points (two 4-point orbits, one 6-point orbit), refined to machine precision on the moment equations."""
    def build(parameters):
        a1, a2, a3, w1, w2, w3 = parameters
        bary = orbit4(a1) + orbit4(a2) + orbit6(a3)
        weights = [w1] * 4 + [w2] * 4 + [w3] * 6
        return [(l[1], l[2], l[3]) for l in bary], weights

    def residual(parameters):
        points, weights = build(parameters)
        rows = []
        for a, b, c in itertools.product(range(6), repeat=3):
            if a + b + c <= 5:
                rows.append(sum(w * x**a * y**b * z**c for (x, y, z), w in zip(points, weights)) - exact_monomial(a, b, c))
        return rows

    start = [0.0927352503108912, 0.3108859192633006, 0.0455037041256496, 0.0734930431163619 / 6, 0.1126879257180158 / 6, 0.0425460207770814 / 6]
    fit = least_squares(lambda p: np.array(residual(p)), start, xtol=1e-15, ftol=1e-15, gtol=1e-15)
    return fit.x, build(fit.x)


def constitutive(e, nu):
    s = e / ((1 + nu) * (1 - 2 * nu))
    d = np.zeros((6, 6))
    d[:3, :3] = s * nu
    d[np.arange(3), np.arange(3)] = s * (1 - nu)
    d[3:, 3:] = np.eye(3) * s * (1 - 2 * nu) / 2
    return d


def geometry(positions, x, y, z):
    values, derivatives = shape(x, y, z)
    jacobian = positions.T @ derivatives
    gradients = derivatives @ np.linalg.inv(jacobian)
    return values, gradients, abs(np.linalg.det(jacobian))


def strain_matrix(gradients):
    b = np.zeros((6, 3 * len(gradients)))
    gx, gy, gz = gradients.T
    b[0, 0::3], b[1, 1::3], b[2, 2::3] = gx, gy, gz
    b[3, 0::3], b[3, 1::3] = gy, gx
    b[4, 1::3], b[4, 2::3] = gz, gy
    b[5, 0::3], b[5, 2::3] = gz, gx
    return b


def element_matrices(positions, e, nu, density, displacement, strain0=0.0, rule=None):
    rule = rule or collapsed_rule()
    d = constitutive(e, nu)
    stiffness, mass, geometric = (np.zeros((30, 30)) for _ in range(3))
    thermal = np.zeros(30)
    volume = 0.0
    for x, y, z, weight in rule:
        values, gradients, determinant = geometry(positions, x, y, z)
        b = strain_matrix(gradients)
        scale = weight * determinant
        volume += scale
        stiffness += b.T @ d @ b * scale
        mass += np.kron(np.outer(values, values), np.eye(3)) * scale * density
        stress = d @ b @ displacement
        sigma = np.array([[stress[0], stress[3], stress[5]], [stress[3], stress[1], stress[4]], [stress[5], stress[4], stress[2]]])
        geometric += np.kron(gradients @ sigma @ gradients.T, np.eye(3)) * scale
        thermal += b.T @ d @ np.array([strain0] * 3 + [0, 0, 0]) * scale
    return stiffness, mass, geometric, thermal, volume


def face_load(positions, face, traction):
    """📏️ Consistent load of a uniform traction on the quadratic face spanned by three corners: a six-node triangle through the corners and the element's own midside nodes."""
    a, b, c = face
    mid = {frozenset(edge): 4 + slot for slot, edge in enumerate(EDGES)}
    nodes = [a, b, c, mid[frozenset((a, b))], mid[frozenset((b, c))], mid[frozenset((c, a))]]
    load = np.zeros(30)
    for xi, eta, weight in triangle_rule():
        l1 = 1 - xi - eta
        values = np.array([l1 * (2 * l1 - 1), xi * (2 * xi - 1), eta * (2 * eta - 1), 4 * l1 * xi, 4 * xi * eta, 4 * eta * l1])
        derivatives = np.array([[1 - 4 * l1, 1 - 4 * l1], [4 * xi - 1, 0], [0, 4 * eta - 1], [4 * (l1 - xi), -4 * xi], [4 * eta, 4 * xi], [-4 * eta, 4 * (l1 - eta)]])
        tangents = derivatives.T @ positions[nodes]
        area = np.linalg.norm(np.cross(tangents[0], tangents[1]))
        for slot, node in enumerate(nodes):
            load[3 * node:3 * node + 3] += values[slot] * np.array(traction) * area * weight
    return load


def point_load(positions, at, force):
    natural = np.array([0.25, 0.25, 0.25])
    for _ in range(60):
        values, derivatives = shape(*natural)
        natural = natural - np.linalg.solve(positions.T @ derivatives, values @ positions - at)
    return np.kron(shape(*natural)[0], force)


def gauss_stress(positions, e, nu, displacement, points):
    d = constitutive(e, nu)
    return [(d @ strain_matrix(geometry(positions, *p)[1]) @ displacement).tolist() for p in points]


KUHN = [permutation for permutation in itertools.permutations(range(3))]


def kuhn_mesh(nx, ny, nz, quadratic, lengths):
    """🧱️ Conforming Kuhn split of a box into six tetrahedra per cell, on a doubled integer lattice so shared edge midpoints coincide exactly."""
    tets = []
    for i, j, k in itertools.product(range(nx), range(ny), range(nz)):
        for permutation in KUHN:
            corner = np.array([2 * i, 2 * j, 2 * k])
            path = [corner.copy()]
            for axis in permutation:
                step = np.zeros(3, dtype=int)
                step[axis] = 2
                path.append(path[-1] + step)
            ids = [tuple(int(v) for v in p) for p in path]
            if quadratic:
                ids += [tuple(int(v) for v in (np.array(ids[a]) + np.array(ids[b])) // 2) for a, b in EDGES]
            tets.append(ids)
    used = {}
    for ids in tets:
        for node in ids:
            used.setdefault(node, len(used))
    scale = np.array([lengths[0] / (2 * nx), lengths[1] / (2 * ny), lengths[2] / (2 * nz)])
    coordinates = np.zeros((len(used), 3))
    for node, index in used.items():
        coordinates[index] = np.array(node) * scale
    return coordinates, [[used[node] for node in ids] for ids in tets]


def assemble(coordinates, tets, e, nu, density):
    n = len(coordinates)
    rows, columns, k_values, m_values = [], [], [], []
    d = constitutive(e, nu)
    for ids in tets:
        positions = coordinates[ids]
        if len(ids) == 4:
            affine = np.column_stack((np.ones(4), positions))
            gradients = np.linalg.inv(affine)[1:].T
            volume = abs(np.linalg.det(affine)) / 6
            b = strain_matrix(gradients)
            local_k = b.T @ d @ b * volume
            local_m = np.kron((np.ones((4, 4)) + np.eye(4)) / 20, np.eye(3)) * density * volume
        else:
            local_k, local_m, _, _, _ = element_matrices(positions, e, nu, density, np.zeros(30))
        index = np.array([3 * node + axis for node in ids for axis in range(3)])
        rr, cc = np.meshgrid(index, index, indexing="ij")
        rows.append(rr.ravel())
        columns.append(cc.ravel())
        k_values.append(local_k.ravel())
        m_values.append(local_m.ravel())
    rows, columns = np.concatenate(rows), np.concatenate(columns)
    k = sp.coo_matrix((np.concatenate(k_values), (rows, columns)), shape=(3 * n, 3 * n)).tocsc()
    m = sp.coo_matrix((np.concatenate(m_values), (rows, columns)), shape=(3 * n, 3 * n)).tocsc()
    return k, m


def cantilever(nx, ny, nz, quadratic, lengths, e, nu, density, shear):
    """🏗️ Box cantilever clamped at x=0, a uniform shear traction (total `shear`, -z) on the x=L face, sparse solve and lowest frequencies."""
    coordinates, tets = kuhn_mesh(nx, ny, nz, quadratic, lengths)
    k, m = assemble(coordinates, tets, e, nu, density)
    n = len(coordinates)
    force = np.zeros(3 * n)
    traction = np.array([0.0, 0.0, -shear / (lengths[1] * lengths[2])])
    tip_nodes = set()
    for ids in tets:
        positions = coordinates[ids]
        for face in itertools.combinations(range(4), 3):
            if all(abs(positions[corner][0] - lengths[0]) < 1e-12 for corner in face):
                tip_nodes.update(ids[c] for c in face)
                if quadratic:
                    load = face_load(positions, face, traction)
                    for slot, node in enumerate(ids):
                        force[3 * node:3 * node + 3] += load[3 * slot:3 * slot + 3]
                else:
                    area = np.linalg.norm(np.cross(positions[face[1]] - positions[face[0]], positions[face[2]] - positions[face[0]])) / 2
                    for corner in face:
                        force[3 * ids[corner]:3 * ids[corner] + 3] += area * traction / 3
    if quadratic:
        tip_nodes = {node for node in range(n) if abs(coordinates[node][0] - lengths[0]) < 1e-12}
    fixed = np.array([3 * node + axis for node in range(n) if abs(coordinates[node][0]) < 1e-12 for axis in range(3)])
    free = np.setdiff1d(np.arange(3 * n), fixed)
    kf, mf = k[free][:, free], m[free][:, free]
    u = np.zeros(3 * n)
    u[free] = spla.spsolve(kf, force[free])
    omega2 = spla.eigsh(kf, k=3, M=mf, sigma=0, which="LM", return_eigenvectors=False)
    tip = float(np.mean([u[3 * node + 2] for node in sorted(tip_nodes)]))
    return {"nx": nx, "ny": ny, "nz": nz, "nodes": n, "elements": len(tets), "freeDofs": int(len(free)), "tip": tip, "frequenciesHz": sorted(float(np.sqrt(w) / (2 * np.pi)) for w in omega2), "volume": float(sum(abs(np.linalg.det(np.column_stack((np.ones(4), coordinates[ids[:4]])))) / 6 for ids in tets))}


def main():
    four, four_weights = four_point_rule()
    parameters, (points14, weights14) = fourteen_point_rule()
    rules = {
        "four": {"degree": 2, "residual": rule_residual(four, four_weights, 2), "negativeWeights": 0},
        "fourteen": {"degree": 5, "residual": rule_residual(points14, weights14, 5), "negativeWeights": int(sum(w < 0 for w in weights14)),
                     "orbitParameters": parameters[:3].tolist(), "orbitWeights": parameters[3:].tolist(), "weightSum": float(sum(weights14))},
        "fourIsInexactAtDegree3": rule_residual(four, four_weights, 3),
    }
    cases = [
        {"id": "skewed-steel", "e": 210.0, "nu": 0.3, "density": 7.8, "corners": [[0.1, 0.0, 0.2], [2.2, 0.4, -0.1], [0.5, 1.7, 0.3], [0.7, 0.6, 1.9]]},
        {"id": "sliver-soft", "e": 3.5, "nu": 0.42, "density": 1.2, "corners": [[-1.0, -0.5, 0.0], [1.5, -0.2, 0.3], [0.2, 0.3, 0.1], [0.4, -0.1, 0.9]]},
    ]
    displacement = np.array([0.011, -0.004, 0.02, 0.013, -0.007, 0.001, 0.006, -0.012, -0.003, 0.009, 0.015, -0.002, 0.004, 0.008, -0.006, -0.01, 0.003, 0.012, 0.007, -0.009, 0.002, -0.005, 0.014, -0.001, 0.016, 0.002, -0.008, 0.001, -0.013, 0.005])
    for case in cases:
        c = np.array(case["corners"])
        positions = np.vstack([c, [(c[a] + c[b]) / 2 for a, b in EDGES]])
        case["positions"] = positions.tolist()
        case["displacement"] = displacement.tolist()
        case["strain"] = 0.0007
        stiffness, mass, geometric, thermal, volume = element_matrices(positions, case["e"], case["nu"], case["density"], displacement, case["strain"])
        case.update({"stiffness": stiffness.ravel().tolist(), "mass": mass.ravel().tolist(), "geometric": geometric.ravel().tolist(), "thermalLoad": thermal.tolist(), "volume": volume})
        case["faceTraction"] = [0.7, -1.9, 0.4]
        case["faces"] = [{"face": list(face), "load": face_load(positions, face, case["faceTraction"]).tolist()} for face in [(0, 1, 2), (1, 3, 2), (0, 3, 1), (0, 2, 3)]]
        inside = 0.2 * c[0] + 0.3 * c[1] + 0.1 * c[2] + 0.4 * c[3]
        case["point"] = {"at": inside.tolist(), "force": [3.0, -4.0, 1.5]}
        case["pointLoad"] = point_load(positions, inside, [3.0, -4.0, 1.5]).tolist()
        case["gaussStress"] = gauss_stress(positions, case["e"], case["nu"], displacement, four)
        del case["corners"]
    lengths, e, nu, density, shear = (6.0, 1.0, 1.0), 1000.0, 0.3, 1.0, 1.0
    meshes = [{"order": order, **cantilever(nx, ny, nz, order == 10, lengths, e, nu, density, shear)} for (nx, ny, nz) in [(6, 1, 1), (12, 2, 2)] for order in (4, 10)]
    out = {"oracle": f"NumPy {np.__version__} / SciPy {__import__('scipy').__version__}: monomial-inverted Tet10 shapes, collapsed 6x6x6 Gauss-Legendre, sparse solve and shift-invert eigsh",
           "rules": rules, "elements": cases,
           "cantilever": {"lengths": list(lengths), "e": e, "nu": nu, "density": density, "shear": shear, "meshes": meshes}}
    target = Path(sys.argv[1]) if len(sys.argv) > 1 else Path(__file__).resolve().parents[1] / "🧫️fixtures" / "🔟️tet10" / "🔣️.json"
    target.write_text(json.dumps(out, indent=1), encoding="utf-8")
    print("fixture written", json.dumps(rules))
    for mesh in meshes:
        print(mesh["order"], mesh["nx"], mesh["freeDofs"], mesh["tip"], mesh["frequenciesHz"])


if __name__ == "__main__":
    main()
