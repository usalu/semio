"""🎞️ Oracle of the snapshot sampler: the ball track as scipy CubicHermiteSpline (keys with velocity) or numpy.interp (keys without), and the yaw of a player along the shortest arc from numpy.

Writes `🧫️fixtures/🎞️snapshot/🔣️.json` (`--write`). Seeded; times include the exact key times and points outside the track (which hold the end values).
"""
import json
import sys
from pathlib import Path

import numpy as np
from scipy.interpolate import CubicHermiteSpline

ROOT = Path(__file__).resolve().parents[2]
FIXTURE = ROOT / "🧫️fixtures" / "🎞️snapshot" / "🔣️.json"
SEED = 20260701


def track(rng, hermite):
    n = int(rng.integers(3, 8))
    times = np.cumsum(rng.uniform(0.1, 0.9, n))
    pos = rng.uniform([-9, 0.1, -4.5], [9, 6, 4.5], (n, 3))
    vel = rng.uniform(-12, 12, (n, 3))
    probes = np.concatenate([times, rng.uniform(times[0] - 0.3, times[-1] + 0.3, 24), (times[:-1] + times[1:]) / 2])
    if hermite:
        spline = CubicHermiteSpline(times, pos, vel, axis=0)
        exp = spline(np.clip(probes, times[0], times[-1]))
    else:
        exp = np.stack([np.interp(probes, times, pos[:, k]) for k in range(3)], axis=1)
    keys = [{"timeS": float(t), "position": {"x": float(p[0]), "y": float(p[1]), "z": float(p[2])}, **({"velocity": {"x": float(v[0]), "y": float(v[1]), "z": float(v[2])}} if hermite else {}), "angularVelocity": {"x": 0.0, "y": 0.0, "z": 1.0}} for t, p, v in zip(times, pos, vel)]
    return {"hermite": hermite, "keys": keys, "probes": [float(t) for t in probes], "expected": exp.tolist()}


def yaws(rng):
    cases = []
    for _ in range(40):
        a, b = float(rng.uniform(-9, 9)), float(rng.uniform(-9, 9))
        u = float(rng.uniform(0, 1))
        d = np.arctan2(np.sin(b - a), np.cos(b - a))
        cases.append({"from": a, "to": b, "u": u, "expectedDelta": float(d), "expectedYaw": float(a + d * u)})
    return cases


def main(argv):
    rng = np.random.default_rng(SEED)
    doc = {"seed": SEED, "tracks": [track(rng, i % 2 == 0) for i in range(16)], "yaws": yaws(rng)}
    text = json.dumps(doc, indent=1, ensure_ascii=False) + "\n"
    if "--write" in argv:
        FIXTURE.parent.mkdir(parents=True, exist_ok=True)
        FIXTURE.write_text(text, encoding="utf8")
        print(f"wrote {FIXTURE}")
        return 0
    return 0 if json.loads(FIXTURE.read_text(encoding="utf8")) == json.loads(text) else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
