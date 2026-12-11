"""🥇️ Oracle of the force-first support solution: numpy singular value decompositions give the wrench of the range of the stiffness matrix whose force part is closest to the force part of the load and, among those, whose moment part is closest, and the plain projection.

@see https://numpy.org/doc/stable/reference/generated/numpy.linalg.svd.html
@see ./🥒️.feature
"""
import json
from pathlib import Path

import numpy

from semio_repo_test import Adapter, Outcome

ROOT = Path(__file__).resolve().parent.parent.parent
VECTORS = json.loads((ROOT / "🧫️fixtures/🥇️force-first/🔣️.json").read_text(encoding="utf-8"))


def stiffness(rows):
    k = numpy.zeros((6, 6))
    for row in rows:
        d = numpy.array(row["d"])
        k += row["k"] * numpy.outer(d, d)
    return k


def force(at, d):
    return list(d) + [at[1] * d[2] - at[2] * d[1], at[2] * d[0] - at[0] * d[2], at[0] * d[1] - at[1] * d[0]]


def given(k, f):
    values, vectors = numpy.linalg.eigh(k)
    basis = vectors[:, values > 1e-12 * values.max()]
    a, b = basis[:3], basis[3:]
    start = numpy.linalg.pinv(a, rcond=1e-6) @ f[:3]
    _, singular, rows = numpy.linalg.svd(a)
    rank = int((singular > 1e-6 * singular.max()).sum())
    free = rows[rank:].T
    weights = start + (free @ (numpy.linalg.pinv(b @ free, rcond=1e-6) @ (f[3:] - b @ start)) if free.shape[1] else 0)
    return basis @ weights


def plain(k, f):
    return k @ numpy.linalg.pinv(k, rcond=1e-9) @ f


def wall_hung_boiler(ctx):
    rail, rest = [0, 0.3325, 0], [0, -0.3325, 0]
    k = stiffness([{"d": force(rail, [1, 0, 0]), "k": 1}, {"d": force(rail, [0, 1, 0]), "k": 1}, {"d": force(rail, [0, 0, 1]), "k": 1}, {"d": force(rest, [0, 0, 1]), "k": 1}])
    weight = numpy.array(force([0.0000672, 0.0063, -0.165], [0, -291.7478375, 0]))
    left = weight - given(k, weight)
    plain_left = weight - plain(k, weight)
    return Outcome({"forceBalanced": bool(numpy.all(numpy.abs(left[:3]) < 1e-9)), "momentResidual": round(float(left[5]), 9), "unbalanced": round(float(numpy.linalg.norm(left)), 9), "plainLeavesForce": bool(abs(plain_left[0]) > 1e-3)})


def seeded_supports(ctx):
    rows = []
    for c in VECTORS["cases"]:
        k, f = stiffness(c["rows"]), numpy.array(c["f"])
        wrench = given(k, f)
        residual = lambda w: numpy.linalg.norm((f - w)[:3])
        rows.append({"name": c["name"], "rank": c["rank"], "wrench": [round(float(v), 9) for v in wrench], "neverMoreForceThanPlain": bool(residual(wrench) <= residual(plain(k, f)) + 1e-9 * (1 + numpy.linalg.norm(f)))})
    return Outcome(rows)


def full_rank(ctx):
    k = stiffness([{"d": force(at, d), "k": s} for d in ([1, 0, 0], [0, 1, 0], [0, 0, 1]) for at, s in (([0.3, 0, 0.2], 1), ([-0.4, 0.1, -0.3], 0.5), ([0.1, 0.5, 0.4], 2))])
    f = numpy.array([12, -340, 5, 7, -3, 21], dtype=float)
    u = numpy.linalg.pinv(k) @ f
    return Outcome({"u": [round(float(v), 9) for v in u], "unbalancedZero": bool(numpy.linalg.norm(f - k @ u) < 1e-9)})


def adapter() -> Adapter:
    return Adapter("python").oracle("wall-hung-boiler", wall_hung_boiler).oracle("seeded-supports", seeded_supports).oracle("full-rank", full_rank)
