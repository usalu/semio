"""Regenerates the language-agnostic SciPy vector of the symmetric Gauss-Seidel PCG law.

Usage: python pcg-sgs-vector.py <fixture.json>

The matrix is the five-point Poisson operator on a side x side grid (diagonal 4, grid neighbours -1), the right-hand side follows the integer rule
b_i = ((i * multiplier) mod modulus - offset) / divisor, and SciPy's sparse direct solver (SuperLU through spsolve) provides the solution samples.
"""
import json
import sys

import numpy
import scipy
import scipy.sparse
import scipy.sparse.linalg

side = 24
rule = {"multiplier": 37, "modulus": 101, "offset": 50, "divisor": 25}
n = side * side
rows, cols, values = [], [], []
for y in range(side):
    for x in range(side):
        i = y * side + x
        rows.append(i)
        cols.append(i)
        values.append(4.0)
        for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)):
            nx, ny = x + dx, y + dy
            if 0 <= nx < side and 0 <= ny < side:
                rows.append(i)
                cols.append(ny * side + nx)
                values.append(-1.0)
matrix = scipy.sparse.csc_matrix((values, (rows, cols)), shape=(n, n))
rhs = numpy.array([((i * rule["multiplier"]) % rule["modulus"] - rule["offset"]) / rule["divisor"] for i in range(n)])
solution = scipy.sparse.linalg.spsolve(matrix, rhs)
indices = sorted({int(i) for i in numpy.linspace(0, n - 1, 16)} | {int(numpy.abs(solution).argmax())})
fixture = {
    "oracle": "SciPy %s sparse direct solve (spsolve, SuperLU) of the five-point Poisson system, NumPy %s" % (scipy.__version__, numpy.__version__),
    "side": side,
    "rule": rule,
    "solutionNorm": float(numpy.linalg.norm(solution)),
    "maximum": float(numpy.abs(solution).max()),
    "samples": [{"index": i, "value": float(solution[i])} for i in indices],
}
json.dump(fixture, open(sys.argv[1], "w", encoding="utf-8"), indent=2)
print("n", n, "norm", fixture["solutionNorm"])
