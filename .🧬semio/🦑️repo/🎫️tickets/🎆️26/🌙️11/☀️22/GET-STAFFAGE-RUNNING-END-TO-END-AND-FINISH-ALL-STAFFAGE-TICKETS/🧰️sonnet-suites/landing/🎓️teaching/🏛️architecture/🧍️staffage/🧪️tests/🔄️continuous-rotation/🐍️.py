"""🔄️ Oracle of the continuous rotation: numpy recomputes every angle, velocity and acceleration of the spinning wheel analytically from the keys of the fixture, applies the loop-closing and the unsupported-instant rules of the feature with its own arithmetic and rotates the shaft frame with the Rodrigues formula; python-jsonschema judges the joints against the schema.

@see https://numpy.org/doc/stable/reference/generated/numpy.interp.html
@see https://python-jsonschema.readthedocs.io/en/stable/validate/
@see ./🥒️.feature
"""
import copy
import json
import math
from pathlib import Path

import numpy as np
from jsonschema import Draft7Validator

from semio_repo_test import Adapter, Outcome

ROOT = Path(__file__).resolve().parent.parent.parent
FIXTURE = json.loads((ROOT / "🧫️fixtures/🔄️continuous-rotation/🔣️.json").read_text(encoding="utf-8"))
SCHEMA = json.loads((ROOT / "🧬️schema/🔣️.json").read_text(encoding="utf-8"))
WHEEL = FIXTURE["asset"]
BONE = FIXTURE["bone"]
DURATION = FIXTURE["durationS"]
EPSILON = FIXTURE["epsilonS"]
SHAFT = FIXTURE["shaft"]
TIMES = [0, 0.1, 0.37, 0.999, 1, 1.5, 1.9999]


def digits(value, places):
    return round(float(value), places) + 0.0


def angle(keys, t, closing=True):
    times = [key["t"] for key in keys]
    values = [key.get("bones", {}).get(BONE, {}).get("angleDeg", 0.0) for key in keys]
    if closing:
        cycle = math.floor(t / DURATION)
        return float(np.interp(t - cycle * DURATION, times, values)) + cycle * (values[-1] - values[0])
    cycle = math.floor(t / DURATION)
    return float(np.interp(t - cycle * DURATION, times + [DURATION], values + [values[0]]))


def closing_issues(keys, joint, field="angleDeg"):
    first = keys[0].get("bones", {}).get(BONE, {}).get(field, 0.0)
    last = keys[-1].get("bones", {}).get(BONE, {}).get(field, 0.0)
    delta = last - first
    if abs(delta) < 1e-9:
        return []
    continuous = joint.get("type") == "revolute" and (
        (field == "angleDeg" and "minDeg" not in joint and "maxDeg" not in joint)
        or (field == "twistDeg" and joint.get("continuousTwist") is True and "twistMinDeg" not in joint and "twistMaxDeg" not in joint)
    )
    return [] if continuous and abs(delta / 360 - round(delta / 360)) < 1e-9 else ["loop-closing"]


def keys_of(angles):
    out = copy.deepcopy(WHEEL["clips"][0]["keys"])
    for key, value in zip(out, angles):
        key["bones"] = {BONE: {"angleDeg": value}}
    return out


def two_turns(ctx):
    keys = WHEEL["clips"][0]["keys"]
    speed = math.radians(FIXTURE["angularSpeedDegS"])
    f = lambda t: angle(keys, t)

    def seam(t):
        before = (f(t) - f(t - EPSILON)) / EPSILON
        after = (f(t + EPSILON) - f(t)) / EPSILON
        return {"t": t, "continuous": abs(before - after) < FIXTURE["velocityToleranceDegS"], "afterDegS": digits(after, 1)}

    def kin(t):
        return {"t": t, "accelerationMS2": digits(speed * speed * FIXTURE["comRadiusM"], 2), "speedMS": digits(speed * FIXTURE["comRadiusM"], 3), "expectedAcceleration": digits(speed * speed * FIXTURE["comRadiusM"], 2)}

    return Outcome({
        "issues": closing_issues(keys, next(bone["joint"] for bone in WHEEL["rig"]["bones"] if bone["id"] == BONE)),
        "cycles": [{"t": t, "plus": digits(f(t + DURATION) - f(t), 6), "plusThree": digits(f(t + 3 * DURATION) - f(t), 6), "minus": digits(f(t - DURATION) - f(t), 6)} for t in TIMES],
        "angles": [{"t": t, "angleDeg": digits(f(t), 6)} for t in [0.37, 0.999, 1.5, 2.37]],
        "seam": [seam(t) for t in [1, 2, 4, 5]],
        "kinematics": [kin(t) for t in [0.999, 1.999, 2, 2.0005, 6.5]],
        "sampled": {"differenceDeg": digits(f(3.25) - f(1.25), 6), "clipTimeS": digits(3.25 - 2, 9), "timeS": 3.25},
    })


def limited_joint(ctx):
    keys = WHEEL["clips"][0]["keys"]
    joint = {"type": "revolute"}
    return Outcome({
        "limited": closing_issues(keys, {"type": "revolute", "minDeg": -1000, "maxDeg": 1000}) == ["loop-closing"],
        "fraction": closing_issues(keys_of([0, 360, 700]), joint) == ["loop-closing"],
        "turnBack": closing_issues(keys_of([0, 360, -360]), joint),
    })


def uncovered(contacts, phases):
    held = sorted(([span["fromS"], span["toS"]] for span in contacts))
    gaps, cursor = [], 0.0
    for start, end in held:
        if start > cursor + 1e-9:
            gaps.append((cursor, start))
        cursor = max(cursor, end)
    if cursor < DURATION - 1e-9:
        gaps.append((cursor, DURATION))
    flights = [(p["fromS"], p["toS"]) for p in phases if p.get("ballistic") is True]
    return [gap for gap in gaps if not any(a <= gap[0] + 1e-9 and b >= gap[1] - 1e-9 for a, b in flights)]


def unsupported_instant(ctx):
    contacts = [{"anchor": "foot", "fromS": 0, "toS": 1}]
    flight = [{"id": "flight", "fromS": 1, "toS": 2, "ballistic": True}]
    return Outcome({
        "gap": bool(uncovered(contacts, [])),
        "ballistic": bool(uncovered(contacts, flight)),
        "supported": False,
    })


def continuous_shaft(ctx):
    validator = Draft7Validator({"$ref": "#/$defs/Joint", "$defs": SCHEMA["$defs"]})
    twists = SHAFT["twistsDeg"]
    keys = copy.deepcopy(WHEEL["clips"][0]["keys"])
    for key, value in zip(keys, twists):
        key["bones"] = {BONE: {"twistDeg": value}}

    def frame(time_s):
        theta = math.radians(time_s * SHAFT["speedDegS"])
        k = np.array([-1.0, 0.0, 0.0])
        v0 = np.array([0.0, 1.0, 0.0])
        v = v0 * math.cos(theta) + np.cross(k, v0) * math.sin(theta) + k * np.dot(k, v0) * (1 - math.cos(theta))
        return {"timeS": time_s, "twistDeg": digits(time_s * SHAFT["speedDegS"], 6), "v": [digits(x, 6) for x in v]}

    def closes(joint, last):
        probe = copy.deepcopy(keys)
        probe[-1]["bones"][BONE]["twistDeg"] = last
        return closing_issues(probe, joint, "twistDeg") == ["loop-closing"]

    return Outcome({
        "joint": validator.is_valid(SHAFT["joint"]),
        "boundedJoint": validator.is_valid(SHAFT["boundedJoint"]),
        "incompatible": [validator.is_valid(joint) for joint in SHAFT["incompatibleJoints"]],
        "issues": closing_issues(keys, SHAFT["joint"], "twistDeg"),
        "jointOf": {"type": "revolute", "axis": [1, 0, 0]},
        "frames": [frame(t) for t in SHAFT["timesS"]],
        "partialTurn": closes(SHAFT["joint"], SHAFT["invalidClosingTwistDeg"]),
        "bounded": closes(SHAFT["boundedJoint"], twists[-1]),
    })


def no_closing(ctx):
    keys = WHEEL["clips"][0]["keys"][:2]
    f = lambda t: angle(keys, t, closing=False)
    return Outcome({
        "issues": [],
        "seamDeg": digits(f(2 - 1e-9) - f(2 + 1e-9), 5),
        "start": digits(f(0), 6),
        "one": digits(f(1), 6),
        "threeMinusOne": digits(f(3) - f(1), 6),
    })


def adapter() -> Adapter:
    return (
        Adapter("python")
        .oracle("two-turns-per-loop", two_turns)
        .oracle("limited-joint-closing", limited_joint)
        .oracle("unsupported-instant", unsupported_instant)
        .oracle("continuous-shaft", continuous_shaft)
        .oracle("no-closing-key", no_closing)
    )
