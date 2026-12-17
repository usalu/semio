"""🔟️ SciPy oracle of the 3D plugin's quadratic tetrahedron model.

Reads the model the plugin built (`SEMIO_TET10_DUMP`, see `dump_the_quadratic_model` in the sibling Rust test), assembles ten-node tetrahedra with shape functions obtained by inverting the monomial Vandermonde matrix and a collapsed 4x4x4 Gauss-Legendre rule (nothing shared with the Rust element), solves with a sparse direct solver and writes the fixture `../🧫️fixtures/🔟️tet10/🔣️.json`.

usage: python 🐍️.py <dump.json>
"""
import json
import pathlib
import sys

import numpy as np
import scipy.sparse as sp
import scipy.sparse.linalg as spla

EXPONENTS = [(i, j, k) for degree in range(3) for i in range(degree + 1) for j in range(degree + 1 - i) for k in [degree - i - j]]
NATURAL = np.array([[0, 0, 0], [1, 0, 0], [0, 1, 0], [0, 0, 1], [.5, 0, 0], [.5, .5, 0], [0, .5, 0], [0, 0, .5], [.5, 0, .5], [0, .5, .5]], dtype=float)


def monomials(point):
    x, y, z = point
    return np.array([x ** i * y ** j * z ** k for i, j, k in EXPONENTS])


def monomial_gradients(point):
    x, y, z = point
    rows = []
    for i, j, k in EXPONENTS:
        rows.append([i * x ** max(i - 1, 0) * y ** j * z ** k if i else 0.0, j * x ** i * y ** max(j - 1, 0) * z ** k if j else 0.0, k * x ** i * y ** j * z ** max(k - 1, 0) if k else 0.0])
    return np.array(rows)


COEFFICIENTS = np.linalg.inv(np.array([monomials(node) for node in NATURAL]))


def rule():
    nodes, weights = np.polynomial.legendre.leggauss(4)
    nodes, weights = (nodes + 1) / 2, weights / 2
    points = []
    for a, wa in zip(nodes, weights):
        for b, wb in zip(nodes, weights):
            for c, wc in zip(nodes, weights):
                x = a
                y = (1 - a) * b
                z = (1 - a) * (1 - b) * c
                points.append(((x, y, z), wa * wb * wc * (1 - a) ** 2 * (1 - b)))
    return points


def d_matrix(e, nu):
    c = e / ((1 + nu) * (1 - 2 * nu))
    d = np.zeros((6, 6))
    d[:3, :3] = c * nu
    for i in range(3):
        d[i, i] = c * (1 - nu)
        d[3 + i, 3 + i] = c * (1 - 2 * nu) / 2
    return d


def stiffness(coords, e, nu):
    k = np.zeros((30, 30))
    d = d_matrix(e, nu)
    for point, weight in rule():
        shape_gradient = COEFFICIENTS.T @ monomial_gradients(point)
        jacobian = coords.T @ shape_gradient
        gradients = shape_gradient @ np.linalg.inv(jacobian)
        b = np.zeros((6, 30))
        for n, (gx, gy, gz) in enumerate(gradients):
            b[0, 3 * n] = gx
            b[1, 3 * n + 1] = gy
            b[2, 3 * n + 2] = gz
            b[3, 3 * n], b[3, 3 * n + 1] = gy, gx
            b[4, 3 * n + 1], b[4, 3 * n + 2] = gz, gy
            b[5, 3 * n], b[5, 3 * n + 2] = gz, gx
        k += b.T @ d @ b * weight * abs(np.linalg.det(jacobian))
    return k


def main():
    dump = json.loads(pathlib.Path(sys.argv[1]).read_text(encoding="utf-8"))
    nodes = np.array(dump["nodes"])
    order = len(nodes) * 3
    rows, columns, values = [], [], []
    for element in dump["elements"]:
        k = stiffness(nodes[element], dump["e"], dump["nu"])
        dofs = [3 * n + a for n in element for a in range(3)]
        for r in range(30):
            for c in range(30):
                rows.append(dofs[r])
                columns.append(dofs[c])
                values.append(k[r, c])
    matrix = sp.csr_matrix((values, (rows, columns)), shape=(order, order))
    load = np.zeros(order)
    for node, dof, value in dump["loads"]:
        load[3 * node + dof] += value
    fixed = sorted({3 * node + dof for node, dof in dump["fixed"]})
    free = np.setdiff1d(np.arange(order), fixed)
    u = np.zeros(order)
    u[free] = spla.spsolve(matrix[free][:, free].tocsc(), load[free])
    out = {key: dump[key] for key in ("length", "size", "layers", "traction", "e", "nu", "nodes")}
    out["displacements"] = u.reshape(-1, 3).tolist()
    out["oracle"] = f"numpy {np.__version__} scipy {__import__('scipy').__version__}"
    target = pathlib.Path(__file__).resolve().parent.parent / "🧫️fixtures" / "🔟️tet10" / "🔣️.json"
    target.parent.mkdir(parents=True, exist_ok=True)
    lines = [f" {json.dumps(key)}: {json.dumps(value, ensure_ascii=False, separators=(',', ':'))}" for key, value in out.items()]
    target.write_text("{\n" + ",\n".join(lines) + "\n}\n", encoding="utf-8")
    print("tet10 fixture", len(nodes), "nodes", len(dump["elements"]), "elements", "max |u|", float(np.abs(u).max()))


if __name__ == "__main__":
    main()
