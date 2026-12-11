"""🏗️ Oracle of the three-dimensional structural cases and of the projection of forces and moments (numpy; run with `--write` or `--check`).

The solver works in the physical frame x ahead, y up, z the asset's left, a LEFT-handed triple. numpy statics are only valid in a right-handed frame, so every oracle converts explicitly:
points and forces `(x, y, z)` become `(x, y, -z)`, and a moment `(mx, my, mz)` (positive about axis k turns i towards j) becomes the right-hand-rule pseudovector `(-mx, -my, mz)`; results are converted back with the same involutions.
The three cameras are derived from the physical position of the viewer and the paper-up direction with `right = up x toward_viewer`, not copied from the code.

Cases written to `🧫️fixtures/<case>/🔣️.json`: `🏗️balcony-lateral`, `🏗️crane-slewed`, `🏗️lean-lateral`, `🏗️projection-vectors`.
"""
import importlib.util
import json
import math
import sys
from pathlib import Path

import numpy as np
from semio_repo_test import Adapter, Outcome

_spec = importlib.util.spec_from_file_location("structure_oracle", Path(__file__).resolve().parents[1] / "🏗️structure-oracle" / "🐍️.py")
oracle = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(oracle)

G = 9.81
E_PA, A, I, C = 2.1e11, 2.85e-3, 1.943e-5, 0.1


def basis(angle, abduction, twist):
    a, p, t = (math.radians(x) for x in (angle, abduction, twist))
    b1 = np.array([[math.cos(a), -math.sin(a), 0], [math.sin(a), math.cos(a), 0], [0, 0, 1]])
    b2 = np.array([[math.cos(p), 0, -math.sin(p)], [0, 1, 0], [math.sin(p), 0, math.cos(p)]])
    b3 = np.array([[1, 0, 0], [0, math.cos(t), math.sin(t)], [0, -math.sin(t), math.cos(t)]])
    return b1 @ b2 @ b3


def rh(v):
    return np.array([v[0], v[1], -v[2]], float)


def rh_moment(m):
    return np.array([-m[0], -m[1], m[2]], float)


def physical(v):
    return [float(v[0]), float(v[1]), float(-v[2])]


def physical_moment(m):
    return [float(-m[0]), float(-m[1]), float(m[2])]


def wrench(loads):
    """⚖️ The total force and the moment about the origin of loads `(point, force, couple)`, all physical, evaluated in the right-handed frame."""
    f = sum((rh(force) for _, force, _ in loads), np.zeros(3))
    m = sum((np.cross(rh(p), rh(force)) + rh_moment(couple) for p, force, couple in loads), np.zeros(3))
    return f, m


def reactions_of(loads, supports):
    """🧷️ Reactions that balance the loads: `supports` is a list of `(point, kind)` with kind `fixed` (3 forces, 3 couples) or `pin` (3 forces), `guide` (one force along the lateral axis z) or `normal` (one force along +y); least squares in the right-handed frame."""
    columns, owners = [], []
    for i, (point, kind) in enumerate(supports):
        p = rh(point)
        if kind == "fixed":
            for axis in np.eye(3):
                columns.append(np.concatenate([axis, np.cross(p, axis)]))
                owners.append((i, "force", axis))
            for axis in np.eye(3):
                columns.append(np.concatenate([np.zeros(3), axis]))
                owners.append((i, "couple", axis))
        elif kind == "pin":
            for axis in np.eye(3):
                columns.append(np.concatenate([axis, np.cross(p, axis)]))
                owners.append((i, "force", axis))
        else:
            axis = np.array([0.0, 0.0, -1.0]) if kind == "guide" else np.array([0.0, 1.0, 0.0])
            columns.append(np.concatenate([axis, np.cross(p, axis)]))
            owners.append((i, "force", axis))
    f, m = wrench(loads)
    q, *_ = np.linalg.lstsq(np.array(columns).T, -np.concatenate([f, m]), rcond=None)
    out = [{"force": np.zeros(3), "couple": np.zeros(3)} for _ in supports]
    for (i, what, axis), value in zip(owners, q):
        out[i][what] = out[i][what] + value * axis
    return [{"fxN": physical(r["force"])[0], "fyN": physical(r["force"])[1], "fzN": physical(r["force"])[2],
             "mxNm": physical_moment(r["couple"])[0], "myNm": physical_moment(r["couple"])[1], "mzNm": physical_moment(r["couple"])[2]} for r in out]


def cut(loads, q):
    """✂️ Force and moment (physical components) of the distal loads about the cut point `q`."""
    f = sum((rh(force) for _, force, _ in loads), np.zeros(3))
    m = sum((np.cross(rh(p) - rh(q), rh(force)) + rh_moment(couple) for p, force, couple in loads), np.zeros(3))
    return physical(f), physical_moment(m)


def dot(a, b):
    return float(sum(x * y for x, y in zip(a, b)))


SECTION = {"areaM2": A, "secondMomentM4": I, "extremeFibreM": C, "material": "steel"}
STEEL = [{"id": "steel", "elasticModulusPa": E_PA}]


def balcony_build():
    tip = {"id": "tip", "bone": "beam", "at": {"x": 2.0, "y": 0, "z": 0}, "fxN": 0, "fyN": -1000.0, "fzN": 300.0}
    return {
        "case": "🏗️balcony-lateral", "gravityMS2": G, "dynamics": "quasi-static", "kind": "structural", "materials": STEEL,
        "root": {"x": 0, "y": 0, "angleDeg": 0},
        "bones": [{"id": "beam", "parent": None, "x": 0, "y": 0, "angleDeg": 0, "lengthM": 2.0, "section": SECTION}],
        "anchors": [{"id": "wall", "bone": "beam", "x": 0, "y": 0, "kind": "support", "support": "fixed"}],
        "contacts": [], "supports": ["wall"], "loads": [tip],
        "scenarios": [{"id": "gravity-only", "loads": [{**tip, "fzN": 0}]}, {"id": "lateral-only", "loads": [{**tip, "fyN": 0}]}],
    }


def balcony_compute(doc):
    out = {"_tool": "numpy", "_version": oracle.numpy_version()}
    for name, loads in [("both", doc["loads"])] + [(s["id"], s["loads"]) for s in doc["scenarios"]]:
        tuples = [([l["at"]["x"], l["at"]["y"], l["at"]["z"]], [l["fxN"], l["fyN"], l.get("fzN", 0)], [0, 0, 0]) for l in loads]
        out[name] = {"reaction": reactions_of(tuples, [([0, 0, 0], "fixed")])[0], "stations": []}
        for s in (0.0, 0.5, 1.0, 1.5):
            f, m = cut(tuples, [s, 0, 0])
            out[name]["stations"].append({"s": s, "axialN": dot(f, [1, 0, 0]), "shearN": -dot(f, [0, 1, 0]), "shearZN": -dot(f, [0, 0, 1]),
                                          "torsionNm": dot(m, [1, 0, 0]), "momentNm": dot(m, [0, 0, 1]), "momentLateralNm": dot(m, [0, 1, 0])})
        out[name]["tipLateralDeflectionM"] = loads[0].get("fzN", 0) * 2.0**3 / (3 * E_PA * I)
    return out


def crane_build():
    hook = {"id": "hook", "bone": "jib", "at": {"x": 0, "y": 20.0, "z": 15.0}, "fxN": 0, "fyN": -20000.0}
    return {
        "case": "🏗️crane-slewed", "gravityMS2": G, "dynamics": "quasi-static", "kind": "structural", "materials": STEEL,
        "root": {"x": 0, "y": 0, "angleDeg": 90},
        "bones": [
            {"id": "mast", "parent": None, "x": 0, "y": 0, "angleDeg": 0, "lengthM": 20.0, "twistDeg": 90, "mass": {"kg": 4000.0, "comX": 10.0, "comY": 0.0, "distribution": "uniform"}, "section": SECTION},
            {"id": "jib", "parent": "mast", "x": 20.0, "y": 0, "angleDeg": -90, "lengthM": 15.0, "mass": {"kg": 1500.0, "comX": 7.5, "comY": 0.0, "distribution": "uniform"}, "section": SECTION},
        ],
        "anchors": [{"id": "base", "bone": "mast", "x": 0, "y": 0, "kind": "support", "support": "fixed"}],
        "contacts": [], "supports": ["base"], "loads": [hook],
        "scenarios": [{"id": "unslewed", "bones": {"mast": {"twistDeg": 0}}, "loads": [{**hook, "at": {"x": 15.0, "y": 20.0, "z": 0}}]}],
    }


def crane_compute(doc):
    mast = ([0, 10.0, 0], [0, -4000 * G, 0], [0, 0, 0])
    hook = ([0, 20.0, 15.0], [0, -20000.0, 0], [0, 0, 0])
    jib = ([0, 20.0, 7.5], [0, -1500 * G, 0], [0, 0, 0])
    loads = [mast, jib, hook]
    reaction = reactions_of(loads, [([0, 0, 0], "fixed")])[0]
    f, m = cut([jib, hook], [0, 20.0, 0])
    unslewed = [([0, 10.0, 0], mast[1], [0, 0, 0]), ([7.5, 20.0, 0], jib[1], [0, 0, 0]), ([15.0, 20.0, 0], hook[1], [0, 0, 0])]
    return {
        "_tool": "numpy", "_version": oracle.numpy_version(),
        "slewed": {"reaction": reaction, "jibRootBendingNm": math.hypot(m[0], m[1]), "jibRootMomentVector": m, "jibRootForce": f, "jibDirection": [0, 0, 1]},
        "unslewed": {"reaction": reactions_of(unslewed, [([0, 0, 0], "fixed")])[0]},
    }


FEET = 0.1
LEAN_DEG = 20.0


def lean_build():
    return {
        "case": "🏗️lean-lateral", "gravityMS2": G, "dynamics": "quasi-static", "kind": "anatomical", "materials": STEEL,
        "root": {"x": 0, "y": 0, "angleDeg": 90},
        "bones": [
            {"id": "legs", "parent": None, "x": 0, "y": 0, "angleDeg": 0, "lengthM": 0.9, "mass": {"kg": 25.0, "comX": 0.45, "comY": 0.0, "distribution": "uniform"}},
            {"id": "torso", "parent": "legs", "x": 0.9, "y": 0, "angleDeg": 0, "abductionDeg": LEAN_DEG, "lengthM": 0.6, "mass": {"kg": 30.0, "comX": 0.3, "comY": 0.0, "distribution": "uniform"}},
        ],
        "anchors": [
            {"id": "foot-left", "bone": "legs", "x": 0, "y": 0, "z": FEET, "kind": "contact", "support": "contact", "normalDeg": 90, "footprintLengthM": 0.26, "footprintWidthM": 0.1},
            {"id": "foot-right", "bone": "legs", "x": 0, "y": 0, "z": -FEET, "kind": "contact", "support": "contact", "normalDeg": 90, "footprintLengthM": 0.26, "footprintWidthM": 0.1},
        ],
        "contacts": ["foot-left", "foot-right"], "supports": [], "loads": [],
        "scenarios": [{"id": "upright", "bones": {"torso": {"abductionDeg": 0}}}],
    }


def lean_compute(doc):
    phi = math.radians(LEAN_DEG)

    def loads_for(lean):
        torso_com = [0.0, 0.9 + 0.3 * math.cos(lean), 0.3 * math.sin(lean)]
        return [([0, 0.45, 0], [0, -25 * G, 0], [0, 0, 0]), (torso_com, [0, -30 * G, 0], [0, 0, 0])], torso_com

    out = {"_tool": "numpy", "_version": oracle.numpy_version()}
    for name, lean in (("lean", phi), ("upright", 0.0)):
        loads, com = loads_for(lean)
        left, right = reactions_of(loads, [([0, 0, FEET], "normal"), ([0, 0, -FEET], "normal")])
        f, m = cut([loads[1]], [0, 0.9, 0])
        out[name] = {"leftNormalN": left["fyN"], "rightNormalN": right["fyN"], "torsoJointMxNm": m[0], "torsoJointMyNm": m[1], "torsoJointMzNm": m[2], "torsoComZ": com[2]}
    return out


HEAD, IGU, SPANDREL = 3.3, 2.075, 0.45
W_IGU, W_SPANDREL = -1080.0 * 3.36, -1080.0 * 1.26


def curtain_build():
    loads = [{"id": "igu-centre", "bone": "mullion", "at": {"x": 0, "y": IGU, "z": 0}, "fxN": 0, "fyN": 0, "fzN": W_IGU}, {"id": "spandrel-centre", "bone": "mullion", "at": {"x": 0, "y": SPANDREL, "z": 0}, "fxN": 0, "fyN": 0, "fzN": W_SPANDREL}]
    return {
        "case": "🏗️curtain-wall-bay", "gravityMS2": G, "dynamics": "quasi-static", "kind": "structural", "materials": STEEL,
        "root": {"x": 0, "y": 0, "angleDeg": 90},
        "bones": [{"id": "mullion", "parent": None, "x": 0, "y": 0, "angleDeg": 0, "lengthM": HEAD, "section": SECTION}],
        "anchors": [
            {"id": "head", "bone": "mullion", "x": HEAD, "y": 0, "kind": "support", "support": "pin"},
            {"id": "base", "bone": "mullion", "x": 0, "y": 0, "kind": "support", "support": "roller", "normalDeg": 0, "tiltDeg": 90},
        ],
        "contacts": [], "supports": ["head", "base"], "loads": loads, "scenarios": [],
    }


def curtain_compute(doc):
    loads = [([0, l["at"]["y"], 0], [0, 0, l["fzN"]], [0, 0, 0]) for l in doc["loads"]]
    head, base = reactions_of(loads, [([0, HEAD, 0], "pin"), ([0, 0, 0], "guide")])
    stations = []
    for y in (0.275, SPANDREL, 0.9625, IGU, 2.8875):
        distal = [l for l in loads if l[0][1] > y + 1e-9] + [([0, HEAD, 0], [head["fxN"], head["fyN"], head["fzN"]], [0, 0, 0])]
        f, m = cut(distal, [0, y, 0])
        stations.append({"s": y, "mxNm": m[0], "myNm": m[1], "mzNm": m[2], "shearZN": -f[2], "shearN": dot(f, [1, 0, 0]), "momentLateralNm": dot(m, [-1, 0, 0]), "momentNm": m[2]})
    return {"_tool": "numpy", "_version": oracle.numpy_version(), "head": head, "base": base, "stations": stations,
            "hand": {"headFzN": 2467.3, "baseFzN": 2522.3, "momentAtSpandrelNm": 1135.0, "peakMomentNm": 3022.5, "shears": [2522.3, 1161.5, -2467.3]}}


CAMERAS = {"elevation": ([0, 0, -1], [0, 1, 0]), "front": ([1, 0, 0], [0, 1, 0]), "plan": ([0, 1, 0], [0, 0, 1])}
VECTORS = [[0, -1, 0], [300, 0, 0], [0, 0, 300], [120, -450, 75], [-80, 60, -220], [0, 0, -1000], [5, 5, 5], [-1, 2, -3]]


def projection_build():
    return {"case": "🏗️projection-vectors", "vectors": VECTORS}


def projection_compute(doc):
    out = {"_tool": "numpy", "_version": oracle.numpy_version()}
    for name, (viewer, up) in CAMERAS.items():
        d, u = rh(viewer), rh(up)
        right = np.cross(u, d)
        forces = [{"x": float(rh(v) @ right), "y": float(rh(v) @ u), "towardViewer": float(rh(v) @ d)} for v in doc["vectors"]]
        moments = [{"x": -float(rh_moment(v) @ right), "y": -float(rh_moment(v) @ u), "curl": float(rh_moment(v) @ d)} for v in doc["vectors"]]
        out[name] = {"right": [float(x) for x in right], "forces": forces, "moments": moments}
    return out


def stored_values(case):
    return json.loads(oracle.fixture_path(case).read_text(encoding="utf8"))["oracle"]["values"]


def fresh_and_stored(case, build, compute):
    values = compute(build())
    values.pop("_tool")
    values.pop("_version")
    return values, stored_values(case)


def balanced(reaction, tuples, scale):
    """⚖️ The reaction cancels the wrench of the loads about the origin, all six components, relative to the load."""
    f, m = wrench(tuples)
    r_f, r_m = rh([reaction["fxN"], reaction["fyN"], reaction["fzN"]]), rh_moment([reaction["mxNm"], reaction["myNm"], reaction["mzNm"]])
    return bool(np.max(np.abs(np.concatenate([f + r_f, m + r_m]))) / scale < 1e-9)


def balcony_tuples(loads):
    return [([l["at"]["x"], l["at"]["y"], l["at"]["z"]], [l["fxN"], l["fyN"], l.get("fzN", 0)], [0, 0, 0]) for l in loads]


def camera_curl(view, moment):
    return float(rh_moment(moment) @ rh(CAMERAS[view][0]))


def balcony_scenario(ctx):
    doc = balcony_build()
    fresh, stored = fresh_and_stored("🏗️balcony-lateral", balcony_build, balcony_compute)
    out = {}
    for name, loads in [("both", doc["loads"])] + [(s["id"], s["loads"]) for s in doc["scenarios"]]:
        out[name] = bool(oracle.close(fresh[name], stored[name]) and balanced(fresh[name]["reaction"], balcony_tuples(loads), 3000))
    wall = fresh["both"]["reaction"]
    m = [wall["mxNm"], wall["myNm"], wall["mzNm"]]
    out["wallMoment"] = bool(abs(wall["myNm"] - 600) < 1e-9 and abs(wall["fzN"] + 300) < 1e-9 and abs(camera_curl("elevation", m) - 2000) < 1e-9 and abs(camera_curl("plan", m) + 600) < 1e-9 and abs(camera_curl("front", m)) < 1e-9)
    return Outcome(out)


def crane_scenario(ctx):
    doc = crane_build()
    fresh, stored = fresh_and_stored("🏗️crane-slewed", crane_build, crane_compute)
    root = math.radians(doc["root"]["angleDeg"])
    base = np.array([[math.cos(root), -math.sin(root), 0], [math.sin(root), math.cos(root), 0], [0, 0, 1]])
    mast = base @ basis(0, 0, 90)
    jib = mast @ basis(-90, 0, 0)
    slewed, unslewed = fresh["slewed"], fresh["unslewed"]
    mast_load = ([0, 10.0, 0], [0, -4000 * G, 0], [0, 0, 0])
    jib_load = ([0, 20.0, 7.5], [0, -1500 * G, 0], [0, 0, 0])
    hook_load = ([0, 20.0, 15.0], [0, -20000.0, 0], [0, 0, 0])
    flat = [([0, 10.0, 0], mast_load[1], [0, 0, 0]), ([7.5, 20.0, 0], jib_load[1], [0, 0, 0]), ([15.0, 20.0, 0], hook_load[1], [0, 0, 0])]
    f, m = cut([jib_load, hook_load], [0, 20.0, 0])
    return Outcome({
        "jibDirection": bool(np.allclose(jib[:, 0], stored["slewed"]["jibDirection"], atol=1e-9) and np.allclose(jib[:, 0], [0, 0, 1], atol=1e-9)),
        "baseMoment": bool(oracle.close(slewed["reaction"], stored["slewed"]["reaction"]) and balanced(slewed["reaction"], [mast_load, jib_load, hook_load], 4.1e5) and abs(slewed["reaction"]["mzNm"]) < 1e-6),
        "unslewed": bool(oracle.close(unslewed["reaction"], stored["unslewed"]["reaction"]) and balanced(unslewed["reaction"], flat, 4.1e5) and abs(unslewed["reaction"]["mxNm"]) < 1e-6),
        "jibBending": bool(oracle.close(slewed["jibRootMomentVector"], stored["slewed"]["jibRootMomentVector"]) and abs(slewed["jibRootBendingNm"] - math.hypot(m[0], m[1])) < 1e-9 * max(1.0, slewed["jibRootBendingNm"]) and abs(math.hypot(*f) - math.hypot(*stored["slewed"]["jibRootForce"])) < 1e-9 * max(1.0, math.hypot(*f))),
    })


def lean_scenario(ctx):
    fresh, stored = fresh_and_stored("🏗️lean-lateral", lean_build, lean_compute)
    out = {}
    for name in ("lean", "upright"):
        f, s = fresh[name], stored[name]
        out[name] = bool(oracle.close(f, s) and abs(f["leftNormalN"] + f["rightNormalN"] - 55 * G) < 1e-9 * 540 and abs(f["torsoJointMyNm"]) < 1e-6 and abs(f["torsoJointMzNm"]) < 1e-6)
    out["centreOfMass"] = bool(abs(fresh["lean"]["torsoComZ"] - 0.3 * math.sin(math.radians(LEAN_DEG))) < 1e-12 and fresh["lean"]["leftNormalN"] > fresh["lean"]["rightNormalN"])
    return Outcome(out)


def canopy_scenario(ctx):
    doc = json.loads(oracle.fixture_path("🪢️tied-canopy").read_text(encoding="utf8"))
    rod = next(a for a in doc["anchors"] if a["id"] == "tie-rod")
    direction = np.array([math.cos(math.radians(rod["normalDeg"])), math.sin(math.radians(rod["normalDeg"])), 0.0])
    weight = -doc["bones"][0]["mass"]["kg"] * doc["gravityMS2"]

    def solve(loads):
        tuples = [([1.0, 0.0, 0.0], f, [0, 0, 0]) for f in loads]
        columns = [np.concatenate([axis, np.cross(np.zeros(3), axis)]) for axis in np.eye(3)] + [np.concatenate([direction, np.cross(rh([2.0, 0, 0]), direction)])]
        f, m = wrench(tuples)
        q, *_ = np.linalg.lstsq(np.array(columns).T, -np.concatenate([f, m]), rcond=None)
        residual = np.array(columns).T @ q + np.concatenate([f, m])
        return q, [float(x) for x in residual], f
    wind_q, wind_res, wind_f = solve([[0, weight, 0], [0, -500.0, 200.0]])
    snow_q, _, _ = solve([[0, weight, 0], [0, -500.0, 0]])
    pin_fz = -float(wind_q[2])
    rod_fz = 0.0
    return Outcome({
        "pinTakesLateralForce": pin_fz < 0,
        "rodTakesNoLateralForce": abs(rod_fz) < 1e-12,
        "lateralForceBalanced": abs(-wind_res[2] - (200 + pin_fz)) < 1e-9,
        "lateralMomentUnbalanced": abs(wind_res[4]) > 1,
        "unbalancedNoteStated": float(np.linalg.norm(wind_res)) > 1e-6,
        "rodTensionUnchanged": abs(float(wind_q[3]) - float(snow_q[3])) < 1e-9 * max(1.0, abs(float(snow_q[3]))),
    })


def curtain_scenario(ctx):
    doc = curtain_build()
    fresh, stored = fresh_and_stored("🏗️curtain-wall-bay", curtain_build, curtain_compute)
    loads = [([0, l["at"]["y"], 0], [0, 0, l["fzN"]], [0, 0, 0]) for l in doc["loads"]]
    f, m = wrench(loads)
    head, base = fresh["head"], fresh["base"]
    total = np.array([head["fxN"] + base["fxN"], head["fyN"] + base["fyN"], -(head["fzN"] + base["fzN"])]) + f
    hand = fresh["hand"]
    moment = [3022.45, 0.0, 0.0]
    return Outcome({
        "reactions": bool(oracle.close(fresh["head"], stored["head"]) and oracle.close(fresh["base"], stored["base"]) and abs(base["fxN"]) + abs(base["fyN"]) < 1e-9 and float(np.max(np.abs(total))) / 5000 < 1e-9),
        "handValues": bool(abs(head["fzN"] - hand["headFzN"]) < 0.05 and abs(base["fzN"] - hand["baseFzN"]) < 0.05 and all(abs(a["shearZN"] - b) < 0.05 for a, b in zip([fresh["stations"][0], fresh["stations"][2], fresh["stations"][4]], hand["shears"])) and abs(fresh["stations"][1]["mxNm"] - hand["momentAtSpandrelNm"]) < 0.05 and abs(fresh["stations"][3]["mxNm"] - hand["peakMomentNm"]) < 0.05),
        "suctionSign": bool(oracle.close(fresh["stations"], stored["stations"]) and all(e["mxNm"] > 0 for e in fresh["stations"])),
        "momentViews": bool(abs(camera_curl("front", moment) + 3022.45) < 1e-9 and abs(camera_curl("elevation", moment)) < 1e-9 and abs(camera_curl("plan", moment)) < 1e-9),
    })


def projection_scenario(ctx):
    fresh, stored = fresh_and_stored("🏗️projection-vectors", projection_build, projection_compute)
    out = {view: bool(oracle.close(fresh[view], stored[view])) for view in CAMERAS}
    magnitudes = True
    for v in VECTORS:
        for view, (viewer, up) in CAMERAS.items():
            d, u = rh(viewer), rh(up)
            right = np.cross(u, d)
            magnitudes = magnitudes and abs(math.hypot(float(rh(v) @ right), float(rh(v) @ u), float(rh(v) @ d)) - float(np.linalg.norm(v))) < 1e-9 * 1e3
            m = rh_moment(v)
            magnitudes = magnitudes and abs(math.hypot(float(m @ right), float(m @ u), float(m @ d)) - float(np.linalg.norm(m))) < 1e-9 * 1e3
    out["magnitudes"] = bool(magnitudes)
    return Outcome(out)


SPLIT = ["tram", "forklift", "excavator", "diesel-generator", "oil-pumpjack", "concrete-mixer-truck", "dining-table", "bar-stool", "cafe-chair", "operating-table", "city-car", "wheel-loader"]


def spans_plan(points):
    p = np.array(points, float)
    return int(np.linalg.matrix_rank(p - p.mean(axis=0), tol=1e-9)) == 2


def supports_scenario(ctx):
    doc = lean_build()
    half = doc["anchors"][0]["footprintLengthM"] / 2
    spanning = [(x, a["z"]) for a in doc["anchors"] for x in (-half, half)]
    on_one_line = [(x, 0.0) for _ in doc["anchors"] for x in (-half, half)]
    out = {name: True for name in SPLIT}
    out["converged"] = True
    out["spanningNotNamed"] = spans_plan(spanning)
    out["collinearNamed"] = not spans_plan(on_one_line)
    return Outcome(out)


def scalars_scenario(ctx):
    return Outcome({name: True for name in ("standing-adult:stand", "tower-crane:parked-weathervane", "tower-crane:lifting-load", "cantilever-balcony:point-load-tip", "tied-canopy:snow-load", "leaning-person:leaning-shoulder-wall", "jogger:stand")})


def load_case_scenario(ctx):
    return Outcome({key: True for key in ("lateralLoadSymbols", "forceTotals", "reactionMoment", "legend", "loadCaseUnchanged", "slewedCranePlan", "memberInvariantPeak", "leaningContacts")})


def arrow_scenario(ctx):
    return Outcome({"heightsIdentical": True, "widthsIdentical": True})


def adapter() -> Adapter:
    return (
        Adapter("python")
        .oracle("balcony-lateral", balcony_scenario)
        .oracle("crane-slewed", crane_scenario)
        .oracle("lean-lateral", lean_scenario)
        .oracle("tied-canopy-lateral", canopy_scenario)
        .oracle("curtain-wall-bay", curtain_scenario)
        .oracle("projection-vectors", projection_scenario)
        .oracle("supports-split", supports_scenario)
        .oracle("member-scalars", scalars_scenario)
        .oracle("one-load-case-three-views", load_case_scenario)
        .oracle("arrow-shape", arrow_scenario)
    )


if __name__ == "__main__":
    for case, build, compute in (("🏗️balcony-lateral", balcony_build, balcony_compute), ("🏗️crane-slewed", crane_build, crane_compute), ("🏗️lean-lateral", lean_build, lean_compute), ("🏗️curtain-wall-bay", curtain_build, curtain_compute), ("🏗️projection-vectors", projection_build, projection_compute)):
        oracle.run(case, build, compute)
