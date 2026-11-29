"""Third-party reference of the buckling vector: SciPy's generalized symmetric eigensolver.

Usage: python -I 🐍️scipy.py <euler-columns vector.json> [<demo pencil dump.json>]

For every Euler column of the vector the script assembles the Euler-Bernoulli pencil K x = lambda B x (cubic beam stiffness and
geometric stiffness of a unit axial compression, free degrees of freedom only) and solves it with `scipy.linalg.eigh(K, B)`; the lowest
positive eigenvalue is pinned as `scipyLowestFactor` next to the closed form pi^2 EI / (K L)^2.

For the Demo the Rust law dumps the pencil its subspace job iterates on (`FEM_DUMP_DEMO_PENCIL=<path>` on
`the_demo_buckling_factors_match_the_scipy_generalized_eigensolver`): K rebuilt from the retained factor and B = -Kg, both dense and in the
job's equation order. `scipy.linalg.eigh(K, B)` is not applicable to the singular indefinite B directly, so the script solves the equivalent
standard problem `B y = mu K y` (K is positive definite, `scipy.linalg.eigh(B, K)`), keeps the positive mu and pins lambda = 1 / mu for the
three lowest as `demoBucklingFactors`. Both solves are SciPy's LAPACK `sygvd`; the Rust engine never shares code with it.
"""
import json
import math
import sys

import numpy
import scipy
import scipy.linalg


def beam_stiffness(length, flexural):
    return flexural / length**3 * numpy.array([[12, 6 * length, -12, 6 * length], [6 * length, 4 * length**2, -6 * length, 2 * length**2], [-12, -6 * length, 12, -6 * length], [6 * length, 2 * length**2, -6 * length, 4 * length**2]])


def beam_geometric(length, axial):
    return axial / (30 * length) * numpy.array([[36, 3 * length, -36, 3 * length], [3 * length, 4 * length**2, -3 * length, -length**2], [-36, -3 * length, 36, -3 * length], [3 * length, -length**2, -3 * length, 4 * length**2]])


def column_lowest_factor(elements, length, flexural, fixed):
    size = 2 * (elements + 1)
    stiffness = numpy.zeros((size, size))
    geometric = numpy.zeros((size, size))
    step = length / elements
    for element in range(elements):
        window = slice(2 * element, 2 * element + 4)
        stiffness[window, window] += beam_stiffness(step, flexural)
        geometric[window, window] += beam_geometric(step, 1.0)
    free = [index for index in range(size) if index not in fixed]
    values = scipy.linalg.eigh(stiffness[numpy.ix_(free, free)], geometric[numpy.ix_(free, free)], eigvals_only=True)
    return float(min(value for value in values if value > 0))


def main():
    vector_path = sys.argv[1]
    with open(vector_path, encoding="utf-8") as handle:
        vector = json.load(handle)
    vector["description"] = "Buckling references. `columns`: Euler columns for a unit axial reference load, closed form pi^2 EI / (K L)^2 (`toleranceRelative`) and `scipyLowestFactor`, the lowest positive eigenvalue scipy.linalg.eigh gives on the discretised Euler-Bernoulli pencil of the same column (third-party oracle, script 🐍️scipy.py). `demoBucklingFactors`: the three lowest buckling factors of the bundled Demo as scipy.linalg.eigh computes them on the pencil the Rust subspace job iterates on. 🐍️.py is only our own stdlib cross-check of the assembly and is not an oracle."
    vector["oracle"] = "SciPy %s / NumPy %s: scipy.linalg.eigh (LAPACK sygvd)" % (scipy.__version__, numpy.__version__)
    for column in vector["columns"]:
        flexural = vector["youngsModulus"] * column["inertia"]
        found = column_lowest_factor(column["elements"], column["length"], flexural, set(column["fixedBeamDofs"]))
        exact = math.pi**2 * flexural / (column["effectiveLengthFactor"] * column["length"]) ** 2
        column["scipyLowestFactor"] = found
        print(column["name"], "closed form", exact, "scipy", found, "ratio", found / exact)
    if len(sys.argv) > 2:
        with open(sys.argv[2], encoding="utf-8") as handle:
            dump = json.load(handle)
        order = dump["order"]
        stiffness = numpy.array(dump["stiffness"]).reshape(order, order)
        right = numpy.array(dump["right"]).reshape(order, order)
        stiffness = 0.5 * (stiffness + stiffness.T)
        right = 0.5 * (right + right.T)
        mu = scipy.linalg.eigh(right, stiffness, eigvals_only=True)
        factors = sorted(1.0 / value for value in mu if value > 64 * numpy.finfo(float).eps * max(abs(mu)))
        vector["demoBucklingFactors"] = factors[:3]
        vector["demoOrder"] = order
        print("demo", factors[:3])
    with open(vector_path, "w", encoding="utf-8") as handle:
        json.dump(vector, handle, indent=2, ensure_ascii=False)
        handle.write("\n")


main()
