"""Oracle of ws9: fixtures for the eigen admission budget, the factor envelope and the 20 000 equation modal solve.

usage:
  python ws9-eigen-scaling.py budget   <sparse-fixtures-dir>
  python ws9-eigen-scaling.py envelope <sparse-fixtures-dir>
  python ws9-eigen-scaling.py plate    <mesh.json> <session-fixture.json>
"""
import json
import sys
from pathlib import Path

import numpy as np
import scipy
import scipy.sparse as sp
import scipy.sparse.linalg as spla

SCALAR, INDEX, FACTOR_ENTRY, MATRICES, COPIES = 8, 4, 16, 5, 3


def block_columns(order, modes):
    return max(1, min(order, max(modes + 8, 2 * modes)))


def block_ceiling(order, modes):
    return min(order, max(64, 4 * (modes + 8)))


def storage(order, modes, entries, factor_entries):
    blocks = order * block_ceiling(order, modes) * MATRICES * SCALAR
    matrices = COPIES * (entries * (INDEX + SCALAR) + (order + 1) * INDEX)
    return blocks + matrices + factor_entries * FACTOR_ENTRY


def design_limit():
    nodes = (50_000 + 2) // 3 * 2 + 4_096
    order = 2 * nodes + 4_096
    return storage(order, 8, order * 24, 24 << 20)


def budget(directory):
    limit = design_limit()
    cases = []
    for order, modes, entries, factor in [
        (950, 3, 950 * 16, 950 * 120), (21_000, 3, 21_000 * 14, 21_000 * 250), (21_000, 3, 21_000 * 14, 21_000 * 5_000),
        (78_956, 8, 78_956 * 14, 78_956 * 100), (78_956, 8, 78_956 * 14, 78_956 * 600), (500_000, 3, 500_000 * 14, 500_000 * 100),
        (10, 10, 100, 55), (10, 11, 100, 55), (1, 1, 1, 0), (200_000, 40, 200_000 * 14, 0), (30, 3, 400, 400),
    ]:
        cases.append({"order": order, "modes": modes, "entries": entries, "factorEntries": factor,
                      "blockColumns": block_columns(order, modes), "blockCeiling": block_ceiling(order, modes),
                      "bytes": storage(order, modes, entries, factor), "admitted": storage(order, modes, entries, factor) <= limit})
    out = {"scalarBytes": SCALAR, "indexBytes": INDEX, "factorEntryBytes": FACTOR_ENTRY, "blockMatrices": MATRICES, "matrixCopies": COPIES,
           "limitBytes": limit, "cases": cases}
    Path(directory, "🔣️.json").write_text(json.dumps(out, indent=1) + "\n", encoding="utf-8")


def grid(nx, ny, order):
    n = nx * ny
    rows, cols = [], []
    for x in range(nx):
        for y in range(ny):
            i = x * ny + y
            for dx, dy in ((0, 0), (1, 0), (0, 1), (1, 1), (-1, 1)):
                a, b = x + dx, y + dy
                if 0 <= a < nx and 0 <= b < ny:
                    j = a * ny + b
                    rows += [i, j]
                    cols += [j, i]
    rng = np.random.default_rng(7)
    perm = np.arange(n) if order == "natural" else rng.permutation(n)
    data = np.ones(len(rows))
    base = sp.coo_matrix((data, (perm[rows], perm[cols])), shape=(n, n)).tocsr()
    base.sum_duplicates()
    degree = np.asarray(abs(base).sum(axis=1)).ravel()
    return (base * -1 + sp.diags(degree + 1.0)).tocsr()


def envelope_of(matrix):
    csr = matrix.tocsr()
    total = 0
    for row in range(csr.shape[0]):
        columns = csr.indices[csr.indptr[row]:csr.indptr[row + 1]]
        total += row - min(int(columns.min()), row)
    return total


def envelope(directory):
    cases = []
    for name, nx, ny, order in [("natural", 9, 7, "natural"), ("scrambled", 9, 7, "scrambled"), ("natural-wide", 30, 12, "natural")]:
        a = grid(nx, ny, order)
        lu = spla.splu(a.tocsc(), permc_spec="NATURAL", diag_pivot_thresh=0.0, options={"SymmetricMode": True})
        lower = sp.tril(lu.L, k=-1).nnz
        cases.append({"name": name, "order": a.shape[0], "indptr": a.indptr.tolist(), "indices": a.indices.tolist(),
                      "envelope": envelope_of(a), "luLowerEntries": int(lower)})
    out = {"scipy": scipy.__version__, "cases": cases}
    Path(directory, "🔣️.json").write_text(json.dumps(out) + "\n", encoding="utf-8")


def plate(mesh_path, out_path):
    mesh = json.loads(Path(mesh_path).read_text())
    points = np.array(mesh["points"])
    tris = np.array(mesh["tris"])
    e, nu, rho, t = mesh["e"], mesh["nu"], mesh["rho"], mesh["thickness"]
    n = len(points)
    d = e / (1 - nu * nu) * np.array([[1, nu, 0], [nu, 1, 0], [0, 0, (1 - nu) / 2]])
    rows, cols, kv, mv = [], [], [], []
    for tri in tris:
        (x1, y1), (x2, y2), (x3, y3) = points[tri]
        det = (x2 - x1) * (y3 - y1) - (x3 - x1) * (y2 - y1)
        area = abs(det) / 2
        b = np.array([y2 - y3, y3 - y1, y1 - y2])
        c = np.array([x3 - x2, x1 - x3, x2 - x1])
        bm = np.zeros((3, 6))
        bm[0, 0::2], bm[1, 1::2], bm[2, 0::2], bm[2, 1::2] = b, c, c, b
        bm /= det
        ke = t * area * bm.T @ d @ bm
        me = rho * t * area / 12 * np.kron(np.array([[2, 1, 1], [1, 2, 1], [1, 1, 2]]), np.eye(2))
        dofs = np.array([[2 * v, 2 * v + 1] for v in tri]).ravel()
        r, cc = np.meshgrid(dofs, dofs, indexing="ij")
        rows += r.ravel().tolist(); cols += cc.ravel().tolist(); kv += ke.ravel().tolist(); mv += me.ravel().tolist()
    k = sp.coo_matrix((kv, (rows, cols)), shape=(2 * n, 2 * n)).tocsr()
    m = sp.coo_matrix((mv, (rows, cols)), shape=(2 * n, 2 * n)).tocsr()
    fixed = sorted({2 * i + a for i, p in enumerate(points) if any(np.allclose(p, s) for s in mesh["supports"]) for a in (0, 1)})
    free = np.setdiff1d(np.arange(2 * n), fixed)
    k, m = k[free][:, free].tocsc(), m[free][:, free].tocsc()
    values = np.sort(spla.eigsh(k, k=6, M=m, sigma=0.0, which="LM", return_eigenvectors=False))
    x, y = points[:, 0], points[:, 1]
    digest = float(np.sum(x * np.arange(1, n + 1)) + np.sum(y * np.arange(n, 0, -1)))
    out = {"scipy": scipy.__version__, "method": "scipy.sparse.linalg.eigsh shift-invert sigma=0", "equations": int(len(free)),
           "nodes": n, "triangles": len(tris), "coordinateDigest": digest, "eigenvalues": values.tolist()}
    Path(out_path).write_text(json.dumps(out, indent=1) + "\n", encoding="utf-8")
    print(json.dumps(out))


if __name__ == "__main__":
    {"budget": budget, "envelope": envelope, "plate": plate}[sys.argv[1]](*sys.argv[2:])
