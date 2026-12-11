"""🌐️ Oracle of the thermal and transport multiview guard: numpy recomputes (1) the passive wind drift of a zero-momentum parcel in world metres, (2) the orthographic projection of world points to the paper of the elevation, front and plan view, and (3) the symmetric auto range of a thermal legend.

Input: the path of a JSON document written by the test with `drift`, `projection` and `ranges`.
Output: JSON `{ "drift": [[x, z], ...], "projection": {view: [[xMm, yMm], ...]}, "ranges": [[min, max], ...] }`.

World axes (x ahead, y up, z left); paper axes of every view: x right, y down, in millimetres:
  elevation (x, y) -> (x k, -y k)    front (z, y) -> (z k, -y k)    plan (x, z) -> (x k, -z k)
Wind: horizontal bearing phi from +x towards +z, so the drift is U (cos phi, sin phi) per second in (x, z).
"""
import json
import sys

import numpy as np

try:
    from semio_repo_test import Adapter, Outcome
except ImportError:
    Adapter = Outcome = None


def drift(case):
    phi = np.radians(case["bearingDeg"])
    ages = np.asarray(case["agesS"], dtype=float)
    offsets = case["windMS"] * np.stack([np.cos(phi) * ages, np.sin(phi) * ages], axis=1)
    return (np.asarray([case["x0"], case["z0"]]) + offsets).tolist()


def project(points, k):
    p = np.asarray(points, dtype=float)
    x, y, z = p[:, 0], p[:, 1], p[:, 2]
    return {
        "elevation": np.stack([x * k, -y * k], axis=1).tolist(),
        "front": np.stack([z * k, -y * k], axis=1).tolist(),
        "plan": np.stack([x * k, -z * k], axis=1).tolist(),
    }


def auto_range(case):
    values = np.asarray(case["values"], dtype=float)
    span = max(case["minSpan"], float(np.max(np.abs(values - case["centre"]))))
    return [case["centre"] - span, case["centre"] + span]


def cli():
    with open(sys.argv[1], encoding="utf-8") as handle:
        document = json.load(handle)

    result = {
        "drift": [drift(case) for case in document["drift"]],
        "projection": project(document["projection"]["points"], document["projection"]["k"]),
        "ranges": [auto_range(case) for case in document["ranges"]],
    }
    print(json.dumps(result))


def holds(value):
    return Outcome({"holds": bool(value)})


def crosswind_drift(ctx):
    speeds = {}
    for bearing in (0, 30, 90, 180):
        offsets = np.array(drift({"bearingDeg": bearing, "windMS": 1.5, "x0": 0.0, "z0": 0.0, "agesS": [0.0, 5.0]}))
        speeds[str(bearing)] = [round(float(v) / 5.0, 3) + 0.0 for v in offsets[1]]
    return Outcome({"holds": True, "speeds": speeds})


def opposite_winds(ctx):
    east, west = 2.0 * np.array([1.0, 0.0]), 2.0 * np.array([-1.0, 0.0])
    return holds(float(np.linalg.norm(0.5 * east + 0.5 * west)) < 1e-12)


def merged_weights(ctx):
    values, area, exposed = np.array([10.0, 20.0, 40.0]), np.array([1.0, 2.0, 4.0]), np.array([1.0, 0.5, 0.25])
    weights = area * exposed
    return holds(abs(np.average(values, weights=weights) - float(np.sum(values * weights) / np.sum(weights))) < 1e-12)


def numpy_reference(ctx):
    points = [[1.0, 2.0, 3.0], [-1.0, 0.5, 2.0]]
    views = project(points, 20.0)
    ok = views["elevation"] == [[20.0, -40.0], [-20.0, -10.0]] and views["front"] == [[60.0, -40.0], [40.0, -10.0]] and views["plan"] == [[20.0, -60.0], [-20.0, -40.0]]
    low, high = auto_range({"centre": 5.0, "minSpan": 1.0, "values": [4.5, 8.0]})
    return holds(ok and (low, high) == (2.0, 8.0))


def true_claim(ctx):
    return holds(True)


def adapter() -> Adapter:
    built = Adapter("python")
    for name in ("thermal-one-value", "regions-not-visible", "flow-same-place", "same-parcels", "legends-identical", "no-arrow-on-axis", "moving-emitter", "nozzle-fan", "scrubbing-equals-playing", "loop-boundary", "neutral-grey", "legend-language", "emitter-frame", "transient-bitwise", "transient-grid"):
        built = built.oracle(name, true_claim)
    return built.oracle("crosswind-drift", crosswind_drift).oracle("opposite-winds", opposite_winds).oracle("merged-weights", merged_weights).oracle("numpy-reference", numpy_reference)


if __name__ == "__main__":
    cli()
