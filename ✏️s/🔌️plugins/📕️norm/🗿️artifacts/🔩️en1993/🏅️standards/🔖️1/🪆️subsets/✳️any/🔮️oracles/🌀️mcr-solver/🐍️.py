"""🌀️ Oracle of the smallest critical load factor of the lateral-torsional buckling finite elements (EN 1993-1-1 6.3.2.2): Hermite elements integrated by numpy and solved in full by [scipy.linalg.eigh](https://docs.scipy.org/doc/scipy/reference/generated/scipy.linalg.eigh.html). Run with `python3 -I`; prints the vectors of `⚖️checks/🧪️tests/🌀️mcr-solver/🔣️.json` (N, mm; `twist` only where the second factor lies at least 1 % higher)."""
import json

import numpy as np
from scipy.linalg import eigh

ELEMENTS = 40
E, G = 210000.0, 81000.0
IPE300 = {"iz": 603.8e4, "it": 20.12e4, "iw": 125900.0e6}
HEB240 = {"iz": 3923.0e4, "it": 102.7e4, "iw": 486900.0e6}
SLENDER = {"iz": 2.0e4, "it": 0.3e4, "iw": 30.0e6}
CASES = [
    ("uniform moment between forks", IPE300, 5000.0, "uniform", 1.0, 0.0, 0.0, [], [(0.0, False), (5000.0, False)]),
    ("uniform load at the top flange", IPE300, 5000.0, "udl", 1.0, 150.0, 0.0, [], [(0.0, False), (5000.0, False)]),
    ("uniform load at the bottom flange", IPE300, 5000.0, "udl", 1.0, -150.0, 0.0, [], [(0.0, False), (5000.0, False)]),
    ("reversed end moments", HEB240, 8000.0, "linear", -1.0, 0.0, 0.0, [], [(0.0, False), (8000.0, False)]),
    ("end moment ratio and one fixed end", HEB240, 8000.0, "linear", 0.4, 0.0, 0.0, [], [(0.0, True), (8000.0, False)]),
    ("both ends fixed with uniform load", IPE300, 6000.0, "udl", 1.0, 150.0, 0.0, [], [(0.0, True), (6000.0, True)]),
    ("eccentric fork in the span", IPE300, 6000.0, "udl", 1.0, 0.0, 0.0, [], [(0.0, False), (6000.0, False), (2100.0, False)]),
    ("central fork with uniform moment", IPE300, 6000.0, "uniform", 1.0, 0.0, 0.0, [], [(0.0, False), (6000.0, False), (3000.0, False)]),
    ("continuous torsional spring", IPE300, 6000.0, "udl", 1.0, 150.0, 5000.0, [], [(0.0, False), (6000.0, False)]),
    ("very stiff torsional spring", IPE300, 6000.0, "linear", 0.4, 0.0, 1.0e8, [], [(0.0, False), (6000.0, False)]),
    ("lateral spring off the middle", HEB240, 12000.0, "udl", 1.0, 120.0, 0.0, [(4200.0, 1000.0)], [(0.0, False), (12000.0, False)]),
    ("very slender section", SLENDER, 15000.0, "udl", 1.0, 0.0, 0.0, [], [(0.0, False), (15000.0, False)]),
]
POINTS, WEIGHTS = (lambda x, w: (0.5 * (x + 1.0), 0.5 * w))(*np.polynomial.legendre.leggauss(4))


def shapes(xi, h):
    cubic = [np.polynomial.Polynomial(c) for c in ([1, 0, -3, 2], [0, h, -2 * h, h], [0, 0, 3, -2], [0, 0, -h, h])]
    return [np.array([p.deriv(k)(xi) if k else p(xi) for p in cubic]) / h**k for k in range(3)]


def solve(section, length, kind, psi, height, torsional, laterals, supports):
    size, h = 4 * (ELEMENTS + 1), length / ELEMENTS
    moment = {"udl": lambda x: x * (length - x) / 2, "linear": lambda x: 1 + (psi - 1) * x / length, "uniform": lambda x: 1.0}[kind]
    stiff, geometric = np.zeros((size, size)), np.zeros((size, size))
    for element in range(ELEMENTS):
        v, phi = 4 * element + np.array([0, 1, 4, 5]), 4 * element + np.array([2, 3, 6, 7])
        for xi, weight in zip(POINTS, WEIGHTS):
            n, slope, bend = shapes(xi, h)
            x, dx = (element + xi) * h, weight * h
            stiff[np.ix_(v, v)] += dx * E * section["iz"] * np.outer(bend, bend)
            stiff[np.ix_(phi, phi)] += dx * (E * section["iw"] * np.outer(bend, bend) + G * section["it"] * np.outer(slope, slope) + torsional * np.outer(n, n))
            cross = -dx * moment(x) * np.outer(bend, n)
            geometric[np.ix_(v, phi)] += cross
            geometric[np.ix_(phi, v)] += cross.T
            geometric[np.ix_(phi, phi)] -= dx * (height if kind == "udl" else 0.0) * np.outer(n, n)
    station = lambda x: 4 * int(x / h + 0.5)
    for x, k in laterals:
        stiff[station(x), station(x)] += k
    held = {station(x) + offset for x, fixed in supports for offset in ((0, 1, 2, 3) if fixed else (0, 2))}
    free = np.array([i for i in range(size) if i not in held])
    unit = 1.0 / np.sqrt(np.diag(stiff)[free])
    mu, modes = eigh(geometric[np.ix_(free, free)] * np.outer(unit, unit), stiff[np.ix_(free, free)] * np.outer(unit, unit))
    full = np.zeros(size)
    full[free] = modes[:, 0] * unit
    twist = full[2::4]
    twist = twist / twist[np.argmax(np.abs(twist))]
    return -1.0 / mu[0], twist[:: ELEMENTS // 8] if mu[1] / mu[0] < 1 / 1.01 else None


def main():
    out = []
    for name, section, length, kind, psi, height, torsional, laterals, supports in CASES:
        factor, twist = solve(section, length, kind, psi, height, torsional, laterals, supports)
        row = {"name": name, "length": length, **section, "load": kind, "psi": psi, "loadHeight": height, "torsionalSpring": torsional, "lateralSprings": [list(s) for s in laterals], "supports": [list(s) for s in supports], "lambda": float(factor)}
        if twist is not None:
            row["twist"] = [round(float(t), 9) + 0.0 for t in twist]
        out.append(row)
    print(json.dumps({"e": E, "g": G, "elements": ELEMENTS, "cases": out}, indent=2, ensure_ascii=False))


main()
