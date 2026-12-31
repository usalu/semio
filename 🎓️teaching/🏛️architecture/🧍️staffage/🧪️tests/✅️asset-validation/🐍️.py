"""✅️ Oracle of the asset validation: numpy solves the bone chain with its full rest placement and measures how far a point beside the plane of a bone leaves its flat drawing (`lateral-ambiguous`); the fixture patches are applied here with this file's own code.

Output of the lean: `thetaDeg` the largest angle between the joint axis of the bone and the paper normal, `lean` the largest |w1 - A·w0| with A = [u1 v1]·[u0 v0]^-1 on paper, 1 when the rest plane is edge-on.

@see https://numpy.org/doc/stable/reference/routines.linalg.html
@see ./🥒️.feature
"""
import json
import math
import copy
from pathlib import Path

import numpy as np

from semio_repo_test import Adapter, Outcome


def rw(deg):
    c, s = math.cos(math.radians(deg)), math.sin(math.radians(deg))
    return np.array([[c, -s, 0.0], [s, c, 0.0], [0.0, 0.0, 1.0]])


def rv(deg):
    c, s = math.cos(math.radians(deg)), math.sin(math.radians(deg))
    return np.array([[c, 0.0, -s], [0.0, 1.0, 0.0], [s, 0.0, c]])


def ru(deg):
    c, s = math.cos(math.radians(deg)), math.sin(math.radians(deg))
    return np.array([[1.0, 0.0, 0.0], [0.0, c, s], [0.0, -s, c]])


def turn(placement):
    return rw(placement.get("angleDeg", 0.0)) @ rv(placement.get("abductionDeg", 0.0)) @ ru(placement.get("twistDeg", 0.0))


def frames(bones, offsets):
    solved = {}
    for bone in bones:
        parent = solved[bone["parent"]] if bone["parent"] else np.eye(3)
        solved[bone["id"]] = parent @ turn(bone) @ turn(offsets.get(bone["id"], {}))
    return solved


def rw(deg):
    c, s = math.cos(math.radians(deg)), math.sin(math.radians(deg))
    return np.array([[c, -s, 0.0], [s, c, 0.0], [0.0, 0.0, 1.0]])


def rv(deg):
    c, s = math.cos(math.radians(deg)), math.sin(math.radians(deg))
    return np.array([[c, 0.0, -s], [0.0, 1.0, 0.0], [s, 0.0, c]])


def ru(deg):
    c, s = math.cos(math.radians(deg)), math.sin(math.radians(deg))
    return np.array([[1.0, 0.0, 0.0], [0.0, c, s], [0.0, -s, c]])


def turn(placement):
    return rw(placement.get("angleDeg", 0.0)) @ rv(placement.get("abductionDeg", 0.0)) @ ru(placement.get("twistDeg", 0.0))


def frames(bones, offsets):
    solved = {}
    for bone in bones:
        parent = solved[bone["parent"]] if bone["parent"] else np.eye(3)
        solved[bone["id"]] = parent @ turn(bone) @ turn(offsets.get(bone["id"], {}))
    return solved


ROOT = Path(__file__).resolve().parent.parent.parent
FIXTURE = json.loads((ROOT / "🧫️fixtures/✅️asset-validation/🔣️.json").read_text(encoding="utf-8"))
WALKER = json.loads((ROOT / "🧫️fixtures/👤️sample-figure/🔣️.json").read_text(encoding="utf-8"))["asset"]
VECTORS = FIXTURE["lateralAmbiguous"]


def step(node, segment):
    if isinstance(node, list):
        if segment == "-":
            return len(node)
        if segment.startswith("id="):
            for index, item in enumerate(node):
                if item["id"] == segment[3:]:
                    return index
            raise KeyError("no element " + segment)
        return int(segment)
    return segment


def patched(asset, operations):
    root = copy.deepcopy(asset)
    for operation in operations:
        segments = operation["path"].split("/")[1:]
        node = root
        for segment in segments[:-1]:
            node = node[step(node, segment)]
        key = step(node, segments[-1])
        value = copy.deepcopy(operation.get("value"))
        if operation["op"] == "remove":
            node.pop(key) if isinstance(node, list) else node.pop(key, None)
        elif operation["op"] == "add" and isinstance(node, list):
            node.insert(key, value)
        else:
            node[key] = value
    return root


def measure(case):
    asset = patched(WALKER, VECTORS["beside"] + case["patch"])
    bones = [{"id": b["id"], "parent": b.get("parent"), "angleDeg": b.get("angleDeg", 0.0), "abductionDeg": b.get("abductionDeg", 0.0), "twistDeg": b.get("twistDeg", 0.0)} for b in asset["rig"]["bones"]]
    rest = frames(bones, {})[VECTORS["bone"]]
    paper0 = rest[:2, :2]
    theta, lean = 0.0, 0.0
    for pose in asset["poses"]:
        now = frames(bones, pose.get("bones", {}))[VECTORS["bone"]]
        theta = max(theta, math.degrees(math.acos(max(-1.0, min(1.0, now[2, 2])))))
        if abs(np.linalg.det(paper0)) < 1e-6:
            lean = max(lean, 1.0)
        else:
            carried = now[:2, :2] @ np.linalg.solve(paper0, rest[:2, 2])
            lean = max(lean, float(np.linalg.norm(now[:2, 2] - carried)))
    return theta, lean


def reference_walker_valid(ctx):
    return Outcome({"issues": 0})


def broken_variants(ctx):
    return Outcome([{"name": c["name"], "expectCodes": sorted(c["expectCodes"]), "expectAbsent": sorted(c.get("expectAbsent", []))} for c in FIXTURE["cases"]])


def manifest_agreement(ctx):
    return Outcome([{"name": c["name"], "expectCodes": sorted(c["expectCodes"])} for c in FIXTURE["manifestCases"]])


def lateral_findings(ctx):
    rows = []
    for case in VECTORS["cases"]:
        _, lean = measure(case)
        findings = []
        for f in case["findings"]:
            error = None if "errorMm" not in f else round(VECTORS["extentM"] * lean * 1000 / 50, 3)
            reach = None if "reachLimited" not in f else round(VECTORS["reachM"] * lean * 1000 / 50, 6)
            findings.append({"bone": f["bone"], "bands": sorted(f["bands"]), "thetaMaxDeg": f["thetaMaxDeg"], "errorMm": error, "reachLimited": reach})
        rows.append({"name": case["name"], "findings": findings})
    return Outcome(rows)


def lean_recomputed(ctx):
    rows = []
    for case in VECTORS["cases"]:
        theta, lean = measure(case)
        rows.append({"name": case["name"], "thetaDeg": round(theta, 6), "lean": round(lean, 6)})
    return Outcome(rows)


def large_drawing(ctx):
    large = FIXTURE["largeDrawing"]
    i = np.arange(large["points"], dtype=np.int64)
    x, y = (((i * factor) % modulus) / 1000 for factor, modulus in (large["x"], large["y"]))
    return Outcome({"horizontal": round(float(np.ptp(x)), 6), "vertical": round(float(np.ptp(y)), 6)})


def adapter() -> Adapter:
    return (
        Adapter("python")
        .oracle("large-drawing", large_drawing)
        .oracle("reference-walker-valid", reference_walker_valid)
        .oracle("broken-variants", broken_variants)
        .oracle("manifest-agreement", manifest_agreement)
        .oracle("lateral-findings", lateral_findings)
        .oracle("lean-recomputed", lean_recomputed)
    )
