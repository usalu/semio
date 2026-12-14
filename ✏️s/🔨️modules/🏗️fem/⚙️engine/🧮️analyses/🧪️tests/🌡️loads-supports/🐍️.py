"""🌡️ Independent NumPy oracle of the document loads and supports: CST edge and point loads, thermal loads and stresses of Tri3 and Tri6 (plane stress and plane strain), and a dense solve of a mixed model with an edge traction, a point load, a thermal strain, a prescribed displacement and a grounded spring."""

import importlib.util
import json
import sys
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
SPEC = importlib.util.spec_from_file_location("quadratic_oracle", HERE.parent / "🔺️quadratic-triangle" / "🐍️.py")
QUADRATIC = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(QUADRATIC)

EDGES3 = [(0, 1), (1, 2), (2, 0)]


def cst(positions, d, thickness):
    """📐️ Constant-strain triangle: strain matrix, area and stiffness by the closed form."""
    (x1, y1), (x2, y2), (x3, y3) = positions[:, :2]
    area2 = (x2 - x1) * (y3 - y1) - (x3 - x1) * (y2 - y1)
    b = np.array([y2 - y3, y3 - y1, y1 - y2]) / area2
    c = np.array([x3 - x2, x1 - x3, x2 - x1]) / area2
    strain = np.zeros((3, 6))
    strain[0, 0::2] = b
    strain[1, 1::2] = c
    strain[2, 0::2] = c
    strain[2, 1::2] = b
    area = abs(area2) / 2
    return strain, area, thickness * area * strain.T @ d @ strain


def thermal_free(kind, nu, strain):
    """🌡️ In-plane free strain vector and the `σzz` offset of a uniform thermal strain."""
    if kind == "stress":
        return strain, 0.0
    return (1 + nu) * strain, None


def edge3(positions, edge, start, end):
    a, b = EDGES3[edge]
    length = np.linalg.norm(positions[b, :2] - positions[a, :2])
    loads = np.zeros(6)
    loads[2 * a : 2 * a + 2] = length * (2 * np.array(start) + np.array(end)) / 6
    loads[2 * b : 2 * b + 2] = length * (np.array(start) + 2 * np.array(end)) / 6
    return loads


def point3(positions, at, force):
    matrix = np.vstack([positions[:, 0], positions[:, 1], np.ones(3)])
    weights = np.linalg.solve(matrix, np.array([at[0], at[1], 1.0]))
    loads = np.zeros(6)
    for node, weight in enumerate(weights):
        loads[2 * node : 2 * node + 2] = weight * np.array(force)
    return loads


def plane_stress_vector(d, eps, kind, e, nu, strain):
    """🧮️ Mechanical stress `D (ε − ε₀)` plus `σzz`, von Mises of the plane state."""
    free, _ = thermal_free(kind, nu, strain)
    sigma = d @ (eps - np.array([free, free, 0.0]))
    sxx, syy, sxy = sigma
    szz = 0.0 if kind == "stress" else nu * (sxx + syy) - e * strain
    mises = np.sqrt(sxx**2 + syy**2 + szz**2 - sxx * syy - syy * szz - szz * sxx + 3 * sxy**2)
    return [sxx, syy, sxy, szz, mises]


def tri3_case(name, positions, kind, e, nu, thickness, strain, displacement):
    positions = np.array(positions, dtype=float)
    d = QUADRATIC.constitutive(kind, e, nu)
    b, area, _ = cst(positions, d, thickness)
    free, _ = thermal_free(kind, nu, strain)
    thermal = thickness * area * b.T @ d @ np.array([free, free, 0.0])
    edges = [{"edge": k, "start": [3.0, -1.0], "end": [-2.0, 4.0], "expected": edge3(positions, k, [3.0, -1.0], [-2.0, 4.0]).tolist()} for k in range(3)]
    at = positions.mean(axis=0)[:2] * 0.8 + positions[0, :2] * 0.2
    point = {"at": at.tolist(), "force": [1.5, -2.5], "expected": point3(positions, at, [1.5, -2.5]).tolist()}
    eps = b @ np.array(displacement)
    return {"id": name, "positions": positions.tolist(), "kind": kind, "e": e, "nu": nu, "thickness": thickness, "strain": strain, "displacement": displacement, "edgeLoads": edges, "point": point, "thermalLoad": thermal.tolist(), "thermalStress": [plane_stress_vector(d, eps, kind, e, nu, strain)]}


def tri6_case(name, positions, kind, e, nu, thickness, strain, displacement):
    positions = np.array(positions, dtype=float)
    d = QUADRATIC.constitutive(kind, e, nu)
    free, _ = thermal_free(kind, nu, strain)
    initial = d @ np.array([free, free, 0.0])
    loads = np.zeros(12)
    stresses = []
    rule = QUADRATIC.triangle_rule()
    for xi, eta, weight in rule:
        _, gradients, det = QUADRATIC.geometry(positions[:, :2], xi, eta)
        loads += weight * det * thickness * QUADRATIC.strain_matrix(gradients).T @ initial
    for xi, eta, _ in [(1 / 6, 1 / 6, 0), (2 / 3, 1 / 6, 0), (1 / 6, 2 / 3, 0)]:
        _, gradients, _ = QUADRATIC.geometry(positions[:, :2], xi, eta)
        eps = QUADRATIC.strain_matrix(gradients) @ np.array(displacement)
        stresses.append(plane_stress_vector(d, eps, kind, e, nu, strain))
    return {"id": name, "positions": positions.tolist(), "kind": kind, "e": e, "nu": nu, "thickness": thickness, "strain": strain, "displacement": displacement, "thermalLoad": loads.tolist(), "thermalStress": stresses}


def mixed():
    """🧩️ A 2 x 1 plane-stress plate of two CSTs: an edge traction, a point load, a thermal strain in one triangle, a prescribed settlement and a grounded spring, solved densely by elimination."""
    e, nu, thickness = 1000.0, 0.3, 0.1
    nodes = np.array([[0.0, 0.0], [2.0, 0.0], [2.0, 1.0], [0.0, 1.0]])
    triangles = [(0, 1, 2), (0, 2, 3)]
    d = QUADRATIC.constitutive("stress", e, nu)
    n = 8
    k = np.zeros((n, n))
    f = np.zeros(n)
    strain_th = 1e-3
    for index, tri in enumerate(triangles):
        positions = np.zeros((3, 3))
        positions[:, :2] = nodes[list(tri)]
        b, area, ke = cst(positions, d, thickness)
        dofs = [2 * node + axis for node in tri for axis in range(2)]
        k[np.ix_(dofs, dofs)] += ke
        if index == 0:
            f[dofs] += thickness * area * b.T @ d @ np.array([strain_th, strain_th, 0.0])
            f[dofs] += edge3(positions, 1, [10.0, 0.0], [0.0, 5.0])
        else:
            f[dofs] += point3(positions, [0.5, 0.7], [3.0, -2.0])
    spring = 50.0
    k[3, 3] += spring
    prescribed = {6: 0.002}
    fixed = [0, 1, 6]
    values = np.zeros(n)
    for dof, value in prescribed.items():
        values[dof] = value
    free = [i for i in range(n) if i not in fixed]
    u = values.copy()
    u[free] = np.linalg.solve(k[np.ix_(free, free)], f[free] - k[np.ix_(free, fixed)] @ values[fixed])
    reactions = k @ u - f
    positions0 = np.zeros((3, 3))
    positions0[:, :2] = nodes[list(triangles[0])]
    b0, _, _ = cst(positions0, d, thickness)
    stress0 = plane_stress_vector(d, b0 @ u[[0, 1, 2, 3, 4, 5]], "stress", e, nu, strain_th)
    return {"e": e, "nu": nu, "thickness": thickness, "nodes": nodes.tolist(), "triangles": triangles, "thermalStrain": strain_th, "edgeTraction": {"triangle": 0, "edge": 1, "start": [10.0, 0.0], "end": [0.0, 5.0]}, "point": {"triangle": 1, "at": [0.5, 0.7], "force": [3.0, -2.0]}, "spring": {"node": 1, "dof": "Ty", "k": spring}, "prescribed": {"node": 3, "dof": "Tx", "value": 0.002}, "fixed": [[0, "Tx"], [0, "Ty"], [3, "Tx"]], "displacement": u.tolist(), "reactions": {"n0Tx": reactions[0], "n0Ty": reactions[1], "n3Tx": reactions[6]}, "triangle0Stress": stress0}


def main():
    skew3 = [[0.1, 0.0, 0.0], [2.3, 0.4, 0.0], [0.7, 1.9, 0.0]]
    skew6 = skew3 + [[(skew3[0][i] + skew3[1][i]) / 2 for i in range(3)], [(skew3[1][i] + skew3[2][i]) / 2 for i in range(3)], [(skew3[2][i] + skew3[0][i]) / 2 for i in range(3)]]
    rng = np.random.default_rng(7)
    result = {"tri3": [], "tri6": []}
    for kind in ("stress", "strain"):
        result["tri3"].append(tri3_case(f"tri3-{kind}", skew3, kind, 210.0e3, 0.3, 0.12, 8.0e-4, rng.normal(size=6).tolist()))
        result["tri6"].append(tri6_case(f"tri6-{kind}", skew6, kind, 210.0e3, 0.3, 0.12, 8.0e-4, rng.normal(size=12).tolist()))
    result["mixed"] = mixed()
    target = Path(sys.argv[1]) if len(sys.argv) > 1 else HERE.parent / "🧫️fixtures" / "🌡️loads-supports" / "🔣️.json"
    target.write_text(json.dumps(result, indent=1, ensure_ascii=False) + "\n", encoding="utf-8")
    print("wrote", target.name)


if __name__ == "__main__":
    main()
