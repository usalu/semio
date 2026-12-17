"""Third-party reference of the direct static solve: SciPy `spsolve` on a seeded, randomly renumbered 3D system.

Usage: python -I 🐍️scipy.py <🔣️.json to write>

K is the 7-point Laplacian of an 11 x 11 x 9 grid with a 0.05 reaction term and seeded positive coupling weights (positive definite), renumbered by a seeded random permutation so
the ordering of the solver has fill to save; b is seeded. `solution` is `spsolve(K, b)`, `superluFill` the strict lower fill of SuperLU with minimum degree on K + K^T. The Rust law rebuilds
K from the triplets and compares the solution entry by entry.
"""
import json
import sys

import numpy
import scipy.sparse
import scipy.sparse.linalg

NX, NY, NZ = 11, 11, 9


def build():
    n = NX * NY * NZ
    generator = numpy.random.default_rng(20261216)
    renumber = generator.permutation(n)
    index = lambda x, y, z: int(renumber[(z * NY + y) * NX + x])
    rows, cols, values = [], [], []
    for z in range(NZ):
        for y in range(NY):
            for x in range(NX):
                i = index(x, y, z)
                diagonal = 0.05
                for dx, dy, dz in ((1, 0, 0), (0, 1, 0), (0, 0, 1)):
                    if x + dx < NX and y + dy < NY and z + dz < NZ:
                        j = index(x + dx, y + dy, z + dz)
                        weight = float(generator.uniform(0.5, 2.0))
                        rows += [i, j, i, j]; cols += [j, i, i, j]; values += [-weight, -weight, weight, weight]
                rows.append(i); cols.append(i); values.append(diagonal)
    stiffness = scipy.sparse.csr_matrix((values, (rows, cols)), shape=(n, n))
    return stiffness, generator.normal(0.0, 1.0, n)


stiffness, rhs = build()
n = stiffness.shape[0]
solution = scipy.sparse.linalg.spsolve(stiffness.tocsc(), rhs)
residual = float(numpy.linalg.norm(stiffness @ solution - rhs) / numpy.linalg.norm(rhs))
lu = scipy.sparse.linalg.splu(stiffness.tocsc(), permc_spec="MMD_AT_PLUS_A", diag_pivot_thresh=0.0, options={"SymmetricMode": True})
coo = stiffness.tocoo()
with open(sys.argv[1], "w", encoding="utf-8") as handle:
    json.dump({"oracle": "SciPy %s spsolve on a seeded renumbered 3D system, NumPy %s" % (scipy.__version__, numpy.__version__), "order": n, "rows": coo.row.tolist(), "cols": coo.col.tolist(), "values": coo.data.tolist(), "rhs": rhs.tolist(), "solution": solution.tolist(), "relativeResidual": residual, "superluFill": int(lu.L.nnz - n)}, handle)
print("order", n, "residual", residual, "fill", int(lu.L.nnz - n))
