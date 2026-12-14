"""🔺️ Independent NumPy oracle of the six-node quadratic triangle: element matrices from monomial-inverted shape functions integrated on a collapsed Gauss-Legendre rule, and dense cantilever solves."""

import json
import sys
from pathlib import Path

import numpy as np
from numpy.polynomial.legendre import leggauss

REFERENCE = np.array([[0, 0], [1, 0], [0, 1], [0.5, 0], [0.5, 0.5], [0, 0.5]])
EDGES = [(0, 3, 1), (1, 4, 2), (2, 5, 0)]


def monomials(xi, eta):
    """📐️ Quadratic monomials and their parametric derivatives."""
    values = np.array([1, xi, eta, xi * xi, xi * eta, eta * eta])
    d_xi = np.array([0, 1, 0, 2 * xi, eta, 0])
    d_eta = np.array([0, 0, 1, 0, xi, 2 * eta])
    return values, d_xi, d_eta


COEFFICIENTS = np.linalg.inv(np.array([monomials(*node)[0] for node in REFERENCE]))


def shape(xi, eta):
    """📐️ Shape values and derivatives from the inverted monomial Vandermonde matrix."""
    values, d_xi, d_eta = monomials(xi, eta)
    return values @ COEFFICIENTS, np.column_stack((d_xi @ COEFFICIENTS, d_eta @ COEFFICIENTS))


def triangle_rule(order=6):
    """🎯️ Collapsed tensor Gauss rule on the unit triangle, exact far beyond degree 5."""
    nodes, weights = leggauss(order)
    nodes, weights = (nodes + 1) / 2, weights / 2
    return [(u, v * (1 - u), wu * wv * (1 - u)) for u, wu in zip(nodes, weights) for v, wv in zip(nodes, weights)]


def constitutive(kind, e, nu):
    if kind == "stress":
        return e / (1 - nu**2) * np.array([[1, nu, 0], [nu, 1, 0], [0, 0, (1 - nu) / 2]])
    factor = e / ((1 + nu) * (1 - 2 * nu))
    return factor * np.array([[1 - nu, nu, 0], [nu, 1 - nu, 0], [0, 0, (1 - 2 * nu) / 2]])


def geometry(positions, xi, eta):
    values, derivatives = shape(xi, eta)
    jacobian = positions.T @ derivatives
    gradients = derivatives @ np.linalg.inv(jacobian)
    return values, gradients, np.linalg.det(jacobian)


def strain_matrix(gradients):
    b = np.zeros((3, 12))
    b[0, 0::2] = gradients[:, 0]
    b[1, 1::2] = gradients[:, 1]
    b[2, 0::2] = gradients[:, 1]
    b[2, 1::2] = gradients[:, 0]
    return b


def element(case):
    positions = np.array(case["positions"])[:, :2]
    d = constitutive(case["kind"], case["e"], case["nu"])
    displacement = np.array(case["displacement"])
    stiffness, mass, geometric = (np.zeros((12, 12)) for _ in range(3))
    area_load = np.zeros(12)
    for xi, eta, weight in triangle_rule():
        values, gradients, determinant = geometry(positions, xi, eta)
        b = strain_matrix(gradients)
        scale = weight * determinant * case["thickness"]
        stiffness += b.T @ d @ b * scale
        mass += np.kron(np.outer(values, values), np.eye(2)) * scale * case["density"]
        stress = d @ b @ displacement
        sigma = np.array([[stress[0], stress[2]], [stress[2], stress[1]]])
        geometric += np.kron(gradients @ sigma @ gradients.T, np.eye(2)) * scale
        area_load += np.kron(values, case["areaTraction"]) * weight * determinant
    out = {"stiffness": stiffness.ravel(), "mass": mass.ravel(), "geometric": geometric.ravel(), "areaLoad": area_load}
    out["edgeLoadsExpected"] = [edge_load(positions, load["edge"], load["start"], load["end"]) for load in case["edgeLoads"]]
    out["pointLoad"] = point_load(positions, case["point"]["at"], case["point"]["force"])
    return {key: ([v.tolist() for v in value] if key == "edgeLoadsExpected" else value.tolist()) for key, value in out.items()}


def edge_load(positions, edge, start, end):
    """📏️ Line integral on the quadratic edge with a 5-point Gauss-Legendre rule."""
    a, m, b = EDGES[edge]
    load = np.zeros(12)
    nodes, weights = leggauss(5)
    for t, weight in zip((nodes + 1) / 2, weights / 2):
        values = np.array([(1 - t) * (1 - 2 * t), 4 * t * (1 - t), t * (2 * t - 1)])
        slopes = np.array([-3 + 4 * t, 4 - 8 * t, -1 + 4 * t])
        line = np.linalg.norm(slopes @ positions[[a, m, b]])
        traction = (1 - t) * np.array(start) + t * np.array(end)
        for slot, node in enumerate((a, m, b)):
            load[2 * node:2 * node + 2] += values[slot] * traction * line * weight
    return load


def point_load(positions, at, force):
    """🎯️ Nodal share `N(at)·F` found by solving the isoparametric map with scipy-free Newton."""
    natural = np.array([1 / 3, 1 / 3])
    for _ in range(60):
        values, derivatives = shape(*natural)
        residual = values @ positions - at
        natural = natural - np.linalg.solve((positions.T @ derivatives), residual)
    return np.kron(shape(*natural)[0], force)


def t3_matrices(positions, d, thickness, density, displacement):
    """🔺️ Closed-form CST stiffness, mass and geometric matrices from affine gradients."""
    affine = np.column_stack((np.ones(3), positions))
    gradients = np.linalg.inv(affine)[1:].T
    area = np.linalg.det(affine) / 2
    b = np.zeros((3, 6))
    b[0, 0::2], b[1, 1::2], b[2, 0::2], b[2, 1::2] = gradients[:, 0], gradients[:, 1], gradients[:, 1], gradients[:, 0]
    stress = d @ b @ displacement
    sigma = np.array([[stress[0], stress[2]], [stress[2], stress[1]]])
    stiffness = b.T @ d @ b * area * thickness
    mass = np.kron((np.ones((3, 3)) + np.eye(3)) / 12, np.eye(2)) * density * thickness * area
    geometric = np.kron(gradients @ sigma @ gradients.T, np.eye(2)) * area * thickness
    return stiffness, mass, geometric


def t6_matrices(positions, d, thickness, density, displacement):
    stiffness, mass, geometric = (np.zeros((12, 12)) for _ in range(3))
    for xi, eta, weight in triangle_rule():
        values, gradients, determinant = geometry(positions, xi, eta)
        b = strain_matrix(gradients)
        scale = weight * determinant * thickness
        stiffness += b.T @ d @ b * scale
        mass += np.kron(np.outer(values, values), np.eye(2)) * scale * density
        stress = d @ b @ displacement
        sigma = np.array([[stress[0], stress[2]], [stress[2], stress[1]]])
        geometric += np.kron(gradients @ sigma @ gradients.T, np.eye(2)) * scale
    return stiffness, mass, geometric


def lattice(nx, ny, mode):
    """🧱️ The triangles of the engine test lattice as lists of lattice points, six-node when `mode` is `t6`."""
    triangles = []
    for j in range(ny):
        for i in range(nx):
            a, b, c, d = (2 * i, 2 * j), (2 * i + 2, 2 * j), (2 * i + 2, 2 * j + 2), (2 * i, 2 * j + 2)
            for p, q, r in ((a, b, c), (a, c, d)):
                if mode == "t6":
                    mid = lambda u, v: ((u[0] + v[0]) // 2, (u[1] + v[1]) // 2)
                    triangles.append([p, q, r, mid(p, q), mid(q, r), mid(r, p)])
                else:
                    triangles.append([p, q, r])
    return triangles


def assemble(nx, ny, mode, length, height, e, nu, thickness, density, traction):
    """🏗️ Dense cantilever clamped at x=0 with a consistent uniform edge traction (total force `traction`) on x=L."""
    columns, rows = 2 * nx, 2 * ny
    coords = lambda point: (length * point[0] / columns, height * point[1] / rows)
    triangles = lattice(nx, ny, mode)
    used = {}
    for ids in triangles:
        for node in ids:
            used.setdefault(node, len(used))
    count = len(used)
    d = constitutive("stress", e, nu)
    zero = np.zeros(12)
    k, m = np.zeros((2 * count, 2 * count)), np.zeros((2 * count, 2 * count))
    for ids in triangles:
        positions = np.array([coords(node) for node in ids])
        build = t6_matrices if len(ids) == 6 else t3_matrices
        local_k, local_m, _ = build(positions, d, thickness, density, zero[:2 * len(ids)])
        index = np.array([2 * used[node] + axis for node in ids for axis in (0, 1)])
        k[np.ix_(index, index)] += local_k
        m[np.ix_(index, index)] += local_m
    force = np.zeros(2 * count)
    q = np.array(traction) / height
    for j in range(ny):
        span = height / ny
        carriers = [ids for ids in triangles if ids[1] == (columns, 2 * j) and ids[2] == (columns, 2 * j + 2)]
        if carriers and len(carriers[0]) == 6:
            nodes, shares = [(columns, 2 * j), (columns, 2 * j + 1), (columns, 2 * j + 2)], [span / 6, 4 * span / 6, span / 6]
        else:
            nodes, shares = [(columns, 2 * j), (columns, 2 * j + 2)], [span / 2, span / 2]
        for node, share in zip(nodes, shares):
            force[2 * used[node]:2 * used[node] + 2] += share * q
    fixed = [2 * used[node] + axis for node in used if node[0] == 0 for axis in (0, 1)]
    free = np.setdiff1d(np.arange(2 * count), fixed)
    u = np.zeros(2 * count)
    u[free] = np.linalg.solve(k[np.ix_(free, free)], force[free])
    kg = np.zeros_like(k)
    for ids in triangles:
        positions = np.array([coords(node) for node in ids])
        index = np.array([2 * used[node] + axis for node in ids for axis in (0, 1)])
        build = t6_matrices if len(ids) == 6 else t3_matrices
        kg[np.ix_(index, index)] += build(positions, d, thickness, density, u[index])[2]
    edge = [node for node in used if node[0] == columns]
    return {"k": k, "m": m, "kg": kg, "u": u, "free": free, "tip": float(np.mean([u[2 * used[node] + 1] for node in edge])), "tipX": float(np.mean([u[2 * used[node]] for node in edge]))}


def spectra(system):
    """🎵️ Lowest frequencies (Hz, unit density) and the lowest positive buckling factor of an assembled system."""
    from scipy.linalg import eig, eigh
    free = system["free"]
    k, m, kg = (system[name][np.ix_(free, free)] for name in ("k", "m", "kg"))
    omega2 = eigh(k, m, eigvals_only=True)[:3]
    values = eig(k, -kg)[0]
    factors = sorted(v.real for v in values if abs(v.imag) < 1e-9 * abs(v) and np.isfinite(v) and v.real > 0)
    return [float(np.sqrt(w) / (2 * np.pi)) for w in omega2], float(factors[0])


def main():
    cases = [
        {"id": "plane-stress-skewed", "kind": "stress", "e": 210.0, "nu": 0.3, "thickness": 0.25, "density": 7.8,
         "corners": [[0.1, 0.0], [2.2, 0.4], [0.5, 1.7]]},
        {"id": "plane-strain-thin", "kind": "strain", "e": 70.0, "nu": 0.33, "thickness": 1.5, "density": 2.7,
         "corners": [[-1.0, -0.5], [1.5, -0.2], [0.2, 0.3]]},
    ]
    for case in cases:
        c = np.array(case["corners"])
        mids = [(c[0] + c[1]) / 2, (c[1] + c[2]) / 2, (c[2] + c[0]) / 2]
        case["positions"] = [[*p, 0.0] for p in [*c, *mids]]
        case["displacement"] = [0.011, -0.004, 0.02, 0.013, -0.007, 0.001, 0.006, -0.012, -0.003, 0.009, 0.015, -0.002]
        case["areaTraction"] = [0.7, -1.9]
        case["edgeLoads"] = [{"edge": 0, "start": [1.0, 2.0], "end": [3.0, -1.0]}, {"edge": 1, "start": [0.5, 0.5], "end": [0.5, 0.5]}, {"edge": 2, "start": [-2.0, 0.0], "end": [0.0, 4.0]}]
        inside = 0.2 * c[0] + 0.5 * c[1] + 0.3 * c[2]
        case["point"] = {"at": inside.tolist(), "force": [3.0, -4.0]}
        case.update(element(case))
        del case["corners"]
    length, height, shear, e, nu, thickness, density = 6.0, 1.0, 1.0, 1000.0, 0.3, 0.1, 1.0
    meshes = []
    for nx, ny, mode in [(6, 1, "t6"), (12, 2, "t6"), (18, 1, "t3"), (12, 2, "t3"), (30, 3, "t3")]:
        bending = assemble(nx, ny, mode, length, height, e, nu, thickness, density, [0.0, -shear])
        frequencies, _ = spectra(bending)
        entry = {"nx": nx, "ny": ny, "mode": mode, "freeDofs": len(bending["free"]), "tip": bending["tip"], "frequenciesHz": frequencies}
        meshes.append(entry)
    column_length, column_height = 10.0, 1.0
    columns = []
    for nx, ny, mode in [(10, 1, "t6"), (20, 2, "t3")]:
        axial = assemble(nx, ny, mode, column_length, column_height, e, nu, thickness, density, [-1.0, 0.0])
        columns.append({"nx": nx, "ny": ny, "mode": mode, "factor": spectra(axial)[1], "tipX": axial["tipX"]})
    out = {"oracle": f"NumPy {np.__version__}: monomial-inverted Tri6 shapes, collapsed 6x6 Gauss-Legendre, dense solve",
           "cantilever": {"length": length, "height": height, "shear": shear, "e": e, "nu": nu, "thickness": thickness, "density": density, "meshes": meshes},
           "column": {"length": column_length, "height": column_height, "meshes": columns},
           "elements": cases}
    target = Path(sys.argv[1]) if len(sys.argv) > 1 else Path(__file__).resolve().parents[1] / "🧫️fixtures" / "🔺️quadratic-triangle" / "🔣️.json"
    target.write_text(json.dumps(out, indent=1), encoding="utf-8")
    print("fixture written")


if __name__ == "__main__":
    main()
