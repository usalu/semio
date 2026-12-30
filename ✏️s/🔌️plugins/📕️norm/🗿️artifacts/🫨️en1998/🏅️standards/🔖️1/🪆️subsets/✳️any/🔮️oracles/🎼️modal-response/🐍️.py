"""🎼️ Independent modal response spectrum analysis of shear buildings (EN 1998-1 4.3.3.3): the generalised eigenproblem K φ = ω² M φ by scipy on the stiffness matrix of storey drifts, the combination as a quadratic form in numpy. It recomputes every vector of `🧪️tests/🧫️fixtures/🎼️modal-response/🔣️.json`; `--write` stores the results, without it a deviation fails."""
import json
import pathlib
import sys

import numpy as np
from scipy.linalg import eigh

VECTORS = pathlib.Path(__file__).resolve().parents[2] / "🧪️tests/🧫️fixtures/🎼️modal-response/🔣️.json"


def design_spectrum(site, t):
    a_g, s, tb, tc, td, q = site
    if t <= tb:
        return a_g * s * (2 / 3 + t / tb * (2.5 / q - 2 / 3))
    plateau = 2.5 * a_g * s / q
    return plateau if t <= tc else max(plateau * tc * min(t, td) / t**2 if t > td else plateau * tc / t, 0.2 * a_g)


def correlation(periods, xi=0.05):
    r = periods[:, None] / periods[None, :]
    return 8 * xi**2 * (1 + r) * r**1.5 / ((1 - r**2) ** 2 + 4 * xi**2 * r * (1 + r) ** 2)


def solve(case):
    m, k, h = (np.array(case[key], dtype=float) for key in ("massesKg", "stiffnessNPerM", "heightsM"))
    drift = np.eye(len(m)) - np.eye(len(m), k=-1)
    w2, phi = eigh(drift.T @ np.diag(k) @ drift, np.diag(m))
    periods = 2 * np.pi / np.sqrt(w2)
    gamma = phi.T @ m
    forces = (m[:, None] * phi) * gamma * np.array([design_spectrum(case["spectrum"], t) for t in periods])
    ratios = np.minimum.outer(periods, periods) / np.maximum.outer(periods, periods)
    independent = bool(np.all(ratios[~np.eye(len(m), dtype=bool)] <= 0.9))
    rho = np.eye(len(m)) if independent else correlation(periods)
    combined = lambda effects: np.sqrt(np.einsum("...i,ij,...j", effects, rho, effects))
    return {
        "periodsS": periods.tolist(),
        "massShares": (gamma**2 / m.sum()).tolist(),
        "combination": "SRSS" if independent else "CQC",
        "forcesN": combined(forces).tolist(),
        "shearsN": combined(np.triu(np.ones((len(m), len(m)))) @ forces).tolist(),
        "baseMomentNm": float(combined(np.cumsum(h) @ forces)),
    }


def deviation(got, want):
    if isinstance(want, str):
        return 0.0 if got == want else np.inf
    got, want = np.atleast_1d(got), np.atleast_1d(want)
    return float(np.max(np.abs(got - want)) / np.max(np.abs(want))) if got.shape == want.shape else np.inf


if __name__ == "__main__":
    cases = json.loads(VECTORS.read_text(encoding="utf-8"))
    solved = [solve(case) for case in cases]
    if "--write" in sys.argv:
        VECTORS.write_text(json.dumps([{**case, "expected": result} for case, result in zip(cases, solved)], ensure_ascii=False, indent=1) + "\n", encoding="utf-8")
    worst = {case["name"]: max(deviation(result[key], case["expected"][key]) for key in result) for case, result in zip(cases, solved) if "expected" in case}
    print(json.dumps({"cases": len(cases), "worst": max(worst.values(), default=0.0)}))
    sys.exit(0 if len(worst) == len(cases) and max(worst.values()) <= 1e-10 or "--write" in sys.argv else 1)
