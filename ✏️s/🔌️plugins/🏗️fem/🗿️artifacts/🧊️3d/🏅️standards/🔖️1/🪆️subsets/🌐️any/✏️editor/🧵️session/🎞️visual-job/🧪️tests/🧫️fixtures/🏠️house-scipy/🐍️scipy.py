"""Third-party reference of the House free system: SciPy's sparse direct solver.

Usage: python -I 🐍️scipy.py <house system dump.json> <🔣️.json to write>

The dump is written by the law `the_house_free_system_displacements_match_scipy_spsolve` when `FEM_DUMP_HOUSE_SYSTEM=<path>` is set: the CSR stiffness
(both triangles) and the right-hand side `b = K x + r`. `scipy.sparse.linalg.spsolve` (SuperLU) solves `K x = b` independently of the Rust engine and the
vector pins the matrix checksums, the right-hand side norm, the displacement norms and a spread of sampled displacements.
"""
import json
import sys

import numpy
import scipy
import scipy.sparse
import scipy.sparse.linalg

TOLERANCE = 1e-7
SAMPLES = 24

with open(sys.argv[1], encoding="utf-8") as handle:
    dump = json.load(handle)

order = dump["order"]
matrix = scipy.sparse.csr_matrix((numpy.array(dump["values"]), numpy.array(dump["indices"]), numpy.array(dump["indptr"])), shape=(order, order))
rhs = numpy.array(dump["rhs"])
solution = scipy.sparse.linalg.spsolve(matrix.tocsc(), rhs)
residual = numpy.linalg.norm(matrix @ solution - rhs) / numpy.linalg.norm(rhs)
engine = numpy.array(dump["displacement"])
print("order", order, "entries", matrix.nnz, "relative residual", residual, "engine against spsolve", numpy.max(numpy.abs(engine - solution)) / numpy.max(numpy.abs(solution)))

indices = sorted({int(round(index * (order - 1) / SAMPLES)) for index in range(SAMPLES + 1)} | {int(numpy.argmax(numpy.abs(solution)))})
vector = {
    "oracle": "SciPy %s sparse direct solve (spsolve, SuperLU) of the House free stiffness system dumped from the solver, NumPy %s" % (scipy.__version__, numpy.__version__),
    "order": order,
    "entries": int(matrix.nnz),
    "valueSum": float(matrix.data.sum()),
    "absoluteValueSum": float(numpy.abs(matrix.data).sum()),
    "rhsNorm": float(numpy.linalg.norm(rhs)),
    "displacementNorm": float(numpy.linalg.norm(solution)),
    "maximumDisplacement": float(numpy.max(numpy.abs(solution))),
    "tolerance": TOLERANCE,
    "samples": [{"index": index, "displacement": float(solution[index])} for index in indices],
}
with open(sys.argv[2], "w", encoding="utf-8") as handle:
    json.dump(vector, handle, indent=2)
    handle.write("\n")
