"""🎞️ Oracle of the key reduction: numpy re-evaluates the reduced keys of the fixture at every original frame (`np.interp` for vectors and colours, a numpy short-arc slerp for rotations, a numpy step lookup for held tracks) and measures rotations as the angle of the relative quaternion, `q` and `-q` alike; python-jsonschema judges every reduced animation against the schema of the model.

@see https://numpy.org/doc/stable/reference/generated/numpy.interp.html
@see https://python-jsonschema.readthedocs.io/en/stable/validate/
@see ./🥒️.feature
"""
import json
from pathlib import Path

import numpy as np
from jsonschema import Draft7Validator

from semio_repo_test import Adapter, Outcome

ROOT = Path(__file__).resolve().parent.parent.parent
VECTORS = json.loads((ROOT / "🧫️fixtures/🎞️clip-keys/🔣️.json").read_text(encoding="utf-8"))
SCHEMA = json.loads((ROOT.parent.parent.parent / "🧰️framework/🔨️modules/🧊️3d/🗿️model/🧬️schema/🔣️.json").read_text(encoding="utf-8"))
TOLERANCE = VECTORS["tolerances"]
ANIMATION = Draft7Validator({"$ref": "#/$defs/Animation", "$defs": SCHEMA["$defs"]})


def turn(a, b):
    """The angle of the relative rotation of two unit quaternions `[x, y, z, w]`, resolved to 1e-12."""
    a = np.asarray(a, dtype=float) / np.linalg.norm(a)
    b = np.asarray(b, dtype=float) / np.linalg.norm(b)
    ax, ay, az, aw = -a[0], -a[1], -a[2], a[3]
    bx, by, bz, bw = b
    x = aw * bx + ax * bw + ay * bz - az * by
    y = aw * by - ax * bz + ay * bw + az * bx
    z = aw * bz + ax * by - ay * bx + az * bw
    w = aw * bw - ax * bx - ay * by - az * bz
    return 2 * np.arctan2(np.sqrt(x * x + y * y + z * z), abs(w))


def slerp(a, b, f):
    a = np.asarray(a, dtype=float) / np.linalg.norm(a)
    b = np.asarray(b, dtype=float) / np.linalg.norm(b)
    d = float(np.dot(a, b))
    if d < 0:
        b, d = -b, -d
    d = min(1.0, d)
    theta = np.arccos(d)
    if theta < 1e-12:
        return (1 - f) * a + f * b
    return (np.sin((1 - f) * theta) * a + np.sin(f * theta) * b) / np.sin(theta)


def evaluate(times, values, kind, interpolation, t):
    times = np.asarray(times, dtype=float)
    values = np.asarray(values, dtype=float)
    if t <= times[0]:
        return values[0]
    if t >= times[-1]:
        return values[-1]
    hi = int(np.searchsorted(times, t, side="right"))
    lo = hi - 1
    if interpolation == "step":
        return values[lo]
    f = (t - times[lo]) / (times[hi] - times[lo])
    if kind == "rotation":
        return slerp(values[lo], values[hi], f)
    return np.array([np.interp(t, [times[lo], times[hi]], [values[lo][c], values[hi][c]]) for c in range(values.shape[1])])


def judge_signal(s):
    keys = s["golden"]
    times = [k / s["fps"] for k in range(len(s["samples"]))]
    width = s["width"]
    values = np.asarray(keys["values"], dtype=float).reshape(-1, width)
    worst = 0.0
    for t, want in zip(times, s["samples"]):
        got = evaluate(keys["times"], values, s["kind"], s["interpolation"], t)
        worst = max(worst, turn(got, want) if s["kind"] == "rotation" else float(np.max(np.abs(np.asarray(want) - got))))
    arc = 0.0
    if s["kind"] == "rotation":
        for i in range(1, len(keys["times"])):
            if round((keys["times"][i] - keys["times"][i - 1]) * s["fps"]) <= 1:
                continue
            arc = max(arc, turn(values[i - 1], values[i]))
    return {
        "keys": len(keys["times"]) if "expectKeys" in s else "free",
        "within": bool(worst <= TOLERANCE[s["kind"]]),
        "endsKept": bool(keys["times"][0] == times[0] and (s["interpolation"] == "step" or abs(keys["times"][-1] - times[-1]) < 1e-12)),
        "arcWithin": bool(arc <= VECTORS["maxKeyArcRad"] + 1e-12),
    }


def signals(ctx):
    return Outcome({s["name"]: judge_signal(s) for s in VECTORS["signals"]})


def clip_json(ctx):
    facts = {}
    for clip in VECTORS["clips"]:
        animation = clip["animation"]
        times = np.asarray(animation["times"], dtype=float)
        node_tracks = [(i, t) for i, t in enumerate(animation["tracks"]) if "node" in t["target"]]
        vector_worst = rotation_worst = 0.0
        for i, track in node_tracks:
            width = 4 if track["target"]["path"] == "rotation" else 3
            key_times = times[track["keys"]]
            values = np.asarray(track["values"], dtype=float).reshape(-1, width)
            for t, want in zip(clip["frames"], clip["samples"][i]):
                got = evaluate(key_times, values, "rotation" if width == 4 else "vector", track["interpolation"], t)
                if width == 4:
                    rotation_worst = max(rotation_worst, turn(got, want))
                else:
                    vector_worst = max(vector_worst, float(np.max(np.abs(np.asarray(want) - got))))
        facts[clip["id"]] = {
            "schema": not list(ANIMATION.iter_errors(animation)),
            "keys": [len(t["keys"]) for t in animation["tracks"]],
            "tracks": len(node_tracks),
            "found": len(node_tracks),
            "withinTranslation": bool(vector_worst <= TOLERANCE["vector"]),
            "withinRotation": bool(rotation_worst <= TOLERANCE["rotation"]),
        }
    return Outcome(facts)


def raw_samples(ctx):
    facts = {}
    for run in json.loads(ctx.subject_raw_bytes("typescript").decode("utf-8"))["runs"]:
        nodes = {n["id"]: n for n in run["nodes"]}
        colours = {m["id"]: m["baseColor"] for m in run["materials"]}
        keyed = {}
        for animation in run["animations"]:
            times = np.asarray(animation["times"], dtype=float)
            for track in animation["tracks"]:
                target = track["target"]
                path = target["path"]
                width = 4 if path in ("rotation", "baseColor") else 3
                keyed[(animation["id"], json.dumps(target, sort_keys=True))] = (times[track["keys"]], np.asarray(track["values"], dtype=float).reshape(-1, width), "rotation" if path == "rotation" else "vector", track["interpolation"])
        worst = {"translation": 0.0, "rotation": 0.0, "scale": 0.0, "colour": 0.0}
        for clip, time_s, target, value in run["samples"]:
            entry = keyed.get((clip, json.dumps(target, sort_keys=True)))
            if entry is not None:
                got = evaluate(entry[0], entry[1], entry[2], entry[3], time_s)
            elif "node" in target:
                got = np.asarray(nodes[target["node"]][target["path"]], dtype=float)
            else:
                got = np.asarray(colours[target["material"]], dtype=float)
            kind = "colour" if "material" in target else target["path"]
            error = turn(got, value) if kind == "rotation" else float(np.max(np.abs(np.asarray(value, dtype=float) - got)))
            worst[kind] = max(worst[kind], error)
        facts[run["name"]] = {
            "samples": len(run["samples"]),
            "tracks": sum(len(a["tracks"]) for a in run["animations"]),
            "withinVector": bool(worst["translation"] <= TOLERANCE["vector"] and worst["scale"] <= TOLERANCE["vector"]),
            "withinRotation": bool(worst["rotation"] <= TOLERANCE["rotation"]),
            "withinColour": bool(worst["colour"] <= TOLERANCE["colour"]),
        }
    return Outcome(facts)


def strict(values):
    return bool(all(b > a for a, b in zip(values, values[1:])))


def key_bounds(ctx):
    raw = json.loads(ctx.subject_raw_bytes("typescript").decode("utf-8"))
    spin = raw["spin"]
    keys = spin["keys"]
    times = np.asarray(keys["times"], dtype=float)
    values = np.asarray(keys["values"], dtype=float).reshape(-1, 4)
    arc = 0.0
    for i in range(1, len(times)):
        if round((times[i] - times[i - 1]) * spin["fps"]) > 1:
            arc = max(arc, turn(values[i - 1], values[i]))
    error = max(turn(evaluate(times, values, "rotation", "linear", k / spin["fps"]), want) for k, want in enumerate(spin["samples"]))
    return Outcome({
        "tolerancesAsDocumented": raw["tolerances"] == VECTORS["tolerances"],
        "arcLimitDeg": int(round(raw["maxKeyArcRad"] * 180 / np.pi)),
        "spinLargestArcDeg": round(float(arc * 180 / np.pi), 3),
        "spinArcWithinLimit": bool(arc <= raw["maxKeyArcRad"] + 1e-12),
        "spinErrorWithin": bool(error <= raw["tolerances"]["rotation"]),
        "timeTablesStrict": [strict(a["times"]) for a in raw["animations"]],
        "trackKeysStrict": [all(strict(t["keys"]) and all(0 <= k < len(a["times"]) for k in t["keys"]) for t in a["tracks"]) for a in raw["animations"]],
    })


def adapter() -> Adapter:
    return Adapter("python").oracle("signals-numpy", signals).oracle("clip-json-numpy", clip_json).oracle("raw-samples", raw_samples).oracle("key-bounds", key_bounds)
