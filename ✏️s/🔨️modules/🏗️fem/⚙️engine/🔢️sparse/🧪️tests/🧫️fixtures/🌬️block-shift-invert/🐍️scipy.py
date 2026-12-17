"""Third-party reference of the block shift-invert eigensolver: SciPy `eigsh` on a seeded 3D pencil.

Usage: python -I 🐍️scipy.py <🔣️.json to write>

K is the 7-point Laplacian of a 9 x 9 x 7 grid with a 0.05 reaction term (positive definite, with repeated eigenvalues from the cube symmetry), M a seeded positive
diagonal and B a seeded symmetric indefinite sparse matrix. `modal` holds the smallest eigenvalues of K x = lambda M x (shift-invert eigsh), `buckling` the smallest
positive eigenvalues of K x = lambda B x (eigsh of B against K, largest algebraic mu, lambda = 1/mu). The Rust law rebuilds the same matrices from the triplets.
"""
import json
import sys

import numpy
import scipy.sparse
import scipy.sparse.linalg

NX, NY, NZ = 9, 9, 7
MODES = 6


def build():
    n = NX * NY * NZ
    index = lambda x, y, z: (z * NY + y) * NX + x
    rows, cols, values = [], [], []
    for z in range(NZ):
        for y in range(NY):
            for x in range(NX):
                i = index(x, y, z)
                rows.append(i); cols.append(i); values.append(6.05)
                for dx, dy, dz in ((1, 0, 0), (0, 1, 0), (0, 0, 1)):
                    if x + dx < NX and y + dy < NY and z + dz < NZ:
                        j = index(x + dx, y + dy, z + dz)
                        rows += [i, j]; cols += [j, i]; values += [-1.0, -1.0]
    stiffness = scipy.sparse.csr_matrix((values, (rows, cols)), shape=(n, n))
    generator = numpy.random.default_rng(20261215)
    mass = generator.uniform(0.5, 2.0, n)
    pairs = generator.integers(0, n, size=(3 * n, 2))
    weights = generator.normal(0.0, 0.3, 3 * n)
    right = scipy.sparse.lil_matrix((n, n))
    for (i, j), w in zip(pairs, weights):
        if i != j:
            right[i, j] += w; right[j, i] += w
    for i in range(n):
        right[i, i] += generator.normal(0.2, 0.4)
    return stiffness, mass, right.tocsr()


def triplets(matrix):
    coo = matrix.tocoo()
    return {"rows": coo.row.tolist(), "cols": coo.col.tolist(), "values": coo.data.tolist()}


stiffness, mass, right = build()
n = stiffness.shape[0]
modal = scipy.sparse.linalg.eigsh(stiffness.tocsc(), k=MODES, M=scipy.sparse.diags(mass).tocsc(), sigma=0.0, which="LM", return_eigenvectors=False)
modal = sorted(modal.tolist())
mu = scipy.sparse.linalg.eigsh(right, k=MODES, M=stiffness.tocsc(), which="LA", return_eigenvectors=False, tol=1e-13)
buckling = sorted(1.0 / value for value in mu if value > 0)
lu = scipy.sparse.linalg.splu(stiffness.tocsc(), permc_spec="MMD_AT_PLUS_A", diag_pivot_thresh=0.0, options={"SymmetricMode": True})
fill = int(lu.L.nnz - n)
with open(sys.argv[1], "w", encoding="utf-8") as handle:
    json.dump({"oracle": "SciPy %s eigsh on a seeded 3D pencil, NumPy %s" % (scipy.__version__, numpy.__version__), "order": n, "modes": MODES, "stiffness": triplets(stiffness), "mass": mass.tolist(), "right": triplets(right), "modal": modal, "buckling": buckling, "superluFill": fill}, handle)
print("fill", fill, "order", n, "modal", modal, "buckling", buckling)
