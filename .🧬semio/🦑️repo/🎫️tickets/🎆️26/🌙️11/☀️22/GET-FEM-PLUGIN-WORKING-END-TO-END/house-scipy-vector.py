"""Regenerates the language-agnostic SciPy vector of the House free system.

Usage: FEM_DUMP_HOUSE_SYSTEM=<dump.json> cargo test ... the_house_free_system_displacements_match_scipy_spsolve
       python house-scipy-vector.py <dump.json> <fixture.json>

The dump carries the CSR stiffness (both triangles), the right-hand side b = K x + r recovered from the solver and the PCG displacements x.
SciPy's sparse direct solver (SuperLU through spsolve) solves K u = b; the fixture keeps matrix checksums, the right-hand side norm, the
SciPy displacement norm and maximum, and sampled SciPy displacements. A Rust law compares its own PCG displacements against them.
"""
import json
import sys

import numpy
import scipy
import scipy.sparse
import scipy.sparse.linalg

dump = json.load(open(sys.argv[1]))
n = dump["order"]
matrix = scipy.sparse.csr_matrix((numpy.array(dump["values"]), numpy.array(dump["indices"]), numpy.array(dump["indptr"])), shape=(n, n))
rhs = numpy.array(dump["rhs"])
asymmetry = abs(matrix - matrix.T).max()
solution = scipy.sparse.linalg.spsolve(matrix.tocsc(), rhs)
rust = numpy.array(dump["displacement"])
largest = float(numpy.abs(solution).max())
indices = sorted({int(i) for i in numpy.linspace(0, n - 1, 24)} | {int(numpy.abs(solution).argmax())})
fixture = {
    "oracle": "SciPy %s sparse direct solve (spsolve, SuperLU) of the House free stiffness system dumped from the solver, NumPy %s" % (scipy.__version__, numpy.__version__),
    "order": n,
    "entries": int(matrix.nnz),
    "valueSum": float(matrix.data.sum()),
    "absoluteValueSum": float(numpy.abs(matrix.data).sum()),
    "rhsNorm": float(numpy.linalg.norm(rhs)),
    "displacementNorm": float(numpy.linalg.norm(solution)),
    "maximumDisplacement": largest,
    "tolerance": 1e-5,
    "samples": [{"index": i, "displacement": float(solution[i])} for i in indices],
}
json.dump(fixture, open(sys.argv[2], "w", encoding="utf-8"), indent=2)
print("asymmetry", asymmetry, "largest", largest, "pcg-vs-scipy max abs error", float(numpy.abs(solution - rust).max()), "relative", float(numpy.abs(solution - rust).max()) / largest)
