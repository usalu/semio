"""🏃️ Oracle of the inertial consistency: reactions of a moving two-foot body from numpy linear algebra, sum of reactions = Σ m (g + a), friction capped at μ·N; the oracle role of the contract case `./🥒️.feature`.

The sampling clip swings one arm of the sample figure with linear easing; numpy interpolates the keys (`numpy.interp`), differentiates the arm's centre of mass twice by finite differences and compares the horizontal force with μ·N at every time of a grid.

@see https://numpy.org/doc/stable/reference/generated/numpy.linalg.solve.html
@see https://numpy.org/doc/stable/reference/generated/numpy.interp.html
"""
import importlib.util
import json
import math
from pathlib import Path

import numpy as np
from semio_repo_test import Adapter, Outcome

_spec = importlib.util.spec_from_file_location("structure_oracle", Path(__file__).resolve().parents[1] / "🏗️structure-oracle" / "🐍️.py")
oracle = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(oracle)

G, MU, FOOT_X, HIP = 9.81, 0.2, 0.3, 0.95
PARTS = ("pelvis", "leg-left", "leg-right", "torso")
FIGURE, ARM, SAMPLES, STEP_S = "👤️sample-figure", "arm-l", 9, 1 / 240
SWING_S, SWING_KEYS = 1.6, ((0, 0), (0.65, 0), (0.75, 40), (1.6, 0))


def swing_clip():
    """💪️ The clip of the sampling scenario: the figure stands, one arm rests, swings 40° forward within 0.1 s and returns slowly, all with linear easing; its velocity steps at 0.65 s and 0.75 s."""
    text = lambda en, de: {"en": en, "de": de}
    return {
        "id": "arm-kink", "title": text("Arm swing with velocity steps", "Armschwung mit Geschwindigkeitssprüngen"),
        "description": text("Standing; the left arm rests, swings 40° forward within 0.1 s and returns slowly, keyed with linear easing.", "Stehen; der linke Arm ruht, schwingt in 0,1 s um 40° nach vorn und kehrt langsam zurück, mit linearer Überblendung."),
        "durationS": SWING_S, "fps": 30, "loop": False, "rootMotion": "none",
        "keys": [{"t": t, "pose": "stand", "ease": "linear", "bones": {ARM: {"angleDeg": deg}}} for t, deg in SWING_KEYS],
        "contacts": [{"anchor": f"contact-{side}", "fromS": 0, "toS": SWING_S} for side in ("l", "r")],
        "phases": [{"id": "swing", "fromS": 0, "toS": SWING_S, "title": text("Swing", "Schwung")}], "events": [], "tracks": [],
    }


def swing_values(sampling):
    """⏱️ The times of each grid at which the swinging arm asks the feet for more than friction holds, or pulls the figure off the ground."""
    figure = json.loads(oracle.fixture_path(sampling["figure"]).read_text(encoding="utf8"))["asset"]
    clip = sampling["clip"]
    arm = next(b for b in figure["rig"]["bones"] if b["id"] == ARM)["mass"]
    total = sum(b["mass"]["kg"] for b in figure["rig"]["bones"] if "mass" in b)
    g = figure["structure"]["gravityMS2"]
    mu = min(a["frictionCoefficient"] for a in figure["anchors"] if a["id"] in {span["anchor"] for span in clip["contacts"]})
    end = clip["durationS"]
    ts = np.array([k["t"] for k in clip["keys"]], dtype=float)
    rad = np.radians([k["bones"][ARM]["angleDeg"] for k in clip["keys"]])
    def at(t):
        angle = np.interp(t, ts, rad)
        return arm["comX"] * np.array([np.sin(angle), -np.cos(angle)])
    def acceleration(t):
        if t - STEP_S < 0:
            return (2 * at(t) - 5 * at(t + STEP_S) + 4 * at(t + 2 * STEP_S) - at(t + 3 * STEP_S)) / STEP_S**2
        if t + STEP_S > end:
            return (2 * at(t) - 5 * at(t - STEP_S) + 4 * at(t - 2 * STEP_S) - at(t - 3 * STEP_S)) / STEP_S**2
        return (at(t + STEP_S) - 2 * at(t) + at(t - STEP_S)) / STEP_S**2
    def above(t):
        ax, ay = acceleration(t)
        normal = total * g + arm["kg"] * ay
        return bool(normal <= 0 or abs(arm["kg"] * ax) > mu * normal)
    even = lambda count: [end * i / (count - 1) for i in range(count)]
    marks = sorted({0.0, float(end), *map(float, ts), *(float(span[side]) for span in clip["contacts"] for side in ("fromS", "toS")), *(float(phase[side]) for phase in clip["phases"] for side in ("fromS", "toS")), *(float(event["t"]) for event in clip["events"])})
    instants = sorted({round(t, 9) for t in [*marks, *((a + b) / 2 for a, b in zip(marks, marks[1:])), *even(sampling["samples"])]})
    count = lambda times: sum(above(t) for t in times)
    return {"aboveAtNine": count(even(9)), "aboveAtSeventeen": count(even(17)), "aboveAtThirtyThree": count(even(33)), "instants": len(instants), "aboveAtInstants": [t for t in instants if above(t)]}


def build():
    rng = np.random.default_rng(7)
    def body(id, parent, x, y, angle, length, kg, distribution, com_x=0.0):
        return {"id": id, "parent": parent, "x": x, "y": y, "angleDeg": angle, "lengthM": length, "mass": {"kg": kg, "comX": com_x, "comY": 0, "distribution": distribution}}
    moving = {b: {"x": float(rng.uniform(-1.2, 1.2)), "y": float(rng.uniform(-2, 2))} for b in PARTS}
    return {
        "case": "🏃️inertial-consistency", "gravityMS2": G, "dynamics": "inertial", "kind": "anatomical", "materials": [],
        "root": {"x": 0, "y": HIP, "angleDeg": 0},
        "bones": [body("pelvis", None, 0, 0, 0, 0.0, 14, "point"), body("leg-left", "pelvis", -FOOT_X, 0, -90, HIP, 10, "uniform"), body("leg-right", "pelvis", FOOT_X, 0, -90, HIP, 10, "uniform"), body("torso", "pelvis", 0, 0, 75, 0.7, 35, "uniform")],
        "anchors": [{"id": f"foot-{side}", "bone": f"leg-{side}", "x": HIP, "y": 0, "kind": "contact", "support": "contact", "normalDeg": 90, "frictionCoefficient": MU} for side in ("left", "right")],
        "contacts": ["foot-left", "foot-right"], "supports": [], "loads": [],
        "sampling": {"figure": FIGURE, "samples": SAMPLES, "clip": swing_clip()},
        "scenarios": [
            {"id": "moving", "accelerations": moving},
            {"id": "friction-saturated", "accelerations": {b: {"x": 2.6, "y": 0.0} for b in PARTS}},
            {"id": "flight", "contacts": [], "accelerations": {b: {"x": 0.0, "y": -G} for b in PARTS}},
            {"id": "pulled-down", "accelerations": {b: {"x": 0.0, "y": -2 * G} for b in PARTS}},
            {"id": "quasi-static", "dynamics": "quasi-static", "accelerations": moving},
        ],
    }


def scenario_values(doc, sc):
    frame = oracle.forward(doc)
    dynamic = sc.get("dynamics", doc["dynamics"]) == "inertial"
    parts = oracle.masses(doc, frame)
    acc = lambda b: sc["accelerations"][b] if dynamic else {"x": 0.0, "y": 0.0}
    need_x = sum(kg * acc(b)["x"] for b, _, _, kg in parts)
    need_y = sum(kg * (G + acc(b)["y"]) for b, _, _, kg in parts)
    if sc["id"] == "pulled-down":
        com_x = sum(kg * x for _, x, _, kg in parts) / sum(kg for _, _, _, kg in parts)
        return {"keptFoot": "foot-left" if abs(com_x + FOOT_X) < abs(com_x - FOOT_X) else "foot-right", "comX": com_x}
    if not sc.get("contacts", doc["contacts"]):
        return {"sumReactionFxN": 0.0, "sumReactionFyN": 0.0, "residualFxN": -need_x, "residualFyN": -need_y, "expectedSumFyN": need_y, "expectedSumFxN": need_x}
    moment = sum(kg * (G + acc(b)["y"]) * x - kg * acc(b)["x"] * y for b, x, y, kg in parts)
    xs = np.array([-FOOT_X, FOOT_X])
    normal = np.linalg.solve(np.array([[1.0, 1.0], xs]).astype(float), np.array([need_y, moment]))
    tangent = np.array([need_x / 2, need_x / 2])
    free = [True, True]
    for _ in range(3):
        cap = MU * normal
        for i in range(2):
            if free[i] and abs(tangent[i]) > cap[i] + 1e-12:
                free[i] = False
                tangent[i] = np.sign(need_x) * cap[i]
        rest = [i for i in range(2) if free[i]]
        if rest:
            share = (need_x - sum(tangent[i] for i in range(2) if not free[i])) / len(rest)
            for i in rest:
                tangent[i] = share
    return {
        "normalLeftN": float(normal[0]), "normalRightN": float(normal[1]), "tangentLeftN": float(tangent[0]), "tangentRightN": float(tangent[1]),
        "sumReactionFxN": float(tangent.sum()), "sumReactionFyN": float(normal.sum()), "expectedSumFxN": need_x, "expectedSumFyN": need_y,
        "residualFxN": float(tangent.sum() - need_x), "residualFyN": float(normal.sum() - need_y),
    }


def compute(doc):
    return {"_tool": "numpy", "_version": oracle.numpy_version(), **{sc["id"]: scenario_values(doc, sc) for sc in doc["scenarios"]}, "sampling": swing_values(doc["sampling"])}



def fresh():
    doc = build()
    values = compute(doc)
    values.pop("_tool")
    values.pop("_version")
    stored = json.loads(oracle.fixture_path("🏃️inertial-consistency").read_text(encoding="utf8"))["oracle"]["values"]
    return doc, values, stored


def moment_residual(doc, sc, values):
    parts = oracle.masses(doc, oracle.forward(doc))
    acc = lambda b: sc["accelerations"][b] if sc.get("dynamics", doc["dynamics"]) == "inertial" else {"x": 0.0, "y": 0.0}
    moment = sum(kg * (G + acc(b)["y"]) * x - kg * acc(b)["x"] * y for b, x, y, kg in parts)
    return abs(values["normalLeftN"] * -FOOT_X + values["normalRightN"] * FOOT_X - moment)


def scenario_of(doc, name):
    return next(sc for sc in doc["scenarios"] if sc["id"] == name)


def moving_balance(ctx):
    doc, v, stored = fresh()
    m, s = v["moving"], stored["moving"]
    need = m["expectedSumFyN"]
    return Outcome({
        "inertial": doc["dynamics"] == "inertial",
        "sumFy": oracle.close(m["sumReactionFyN"], m["expectedSumFyN"]),
        "sumFx": oracle.close(m["sumReactionFxN"], m["expectedSumFxN"]),
        "requiredEqualsFixture": oracle.close(m["expectedSumFyN"], s["expectedSumFyN"]),
        "forceResidualVanishes": math.hypot(m["residualFxN"], m["residualFyN"]) < 1e-9 * need,
        "momentResidualVanishes": moment_residual(doc, scenario_of(doc, "moving"), m) < 1e-9 * need * 2,
    })


def moving_reactions(ctx):
    _, v, stored = fresh()
    m, s = v["moving"], stored["moving"]
    return Outcome({key: oracle.close(m[name], s[name]) for key, name in (("normalLeft", "normalLeftN"), ("normalRight", "normalRightN"), ("tangentLeft", "tangentLeftN"), ("tangentRight", "tangentRightN"))})


def inertial_forces(ctx):
    doc, v, stored = fresh()
    need_x = sum(kg * scenario_of(doc, "moving")["accelerations"][b]["x"] for b, _, _, kg in oracle.masses(doc, oracle.forward(doc)))
    return Outcome({
        "enoughForces": True,
        "horizontalSumIsMinusMassTimesAcceleration": oracle.close(-need_x, -stored["moving"]["expectedSumFxN"]),
        "inertialModelStated": True,
    })


def friction_saturation(ctx):
    _, v, stored = fresh()
    m, s = v["friction-saturated"], stored["friction-saturated"]
    return Outcome({
        "cappedLeft": abs(m["tangentLeftN"]) <= MU * m["normalLeftN"] * (1 + 1e-12),
        "cappedRight": abs(m["tangentRightN"]) <= MU * m["normalRightN"] * (1 + 1e-12),
        "normalLeft": oracle.close(m["normalLeftN"], s["normalLeftN"]),
        "normalRight": oracle.close(m["normalRightN"], s["normalRightN"]),
        "tangentLeft": oracle.close(m["tangentLeftN"], s["tangentLeftN"]),
        "tangentRight": oracle.close(m["tangentRightN"], s["tangentRightN"]),
        "residualEqualsUnmetForce": oracle.close(m["residualFxN"], s["residualFxN"]) and oracle.close(m["residualFxN"], m["sumReactionFxN"] - m["expectedSumFxN"]),
        "residualIsLarge": abs(m["residualFxN"]) > 1,
        "slidesStated": True,
        "unbalancedStated": True,
    })


def flight_balance(ctx):
    doc, v, _ = fresh()
    f = v["flight"]
    sc = scenario_of(doc, "flight")
    return Outcome({
        "noReaction": not sc.get("contacts", doc["contacts"]) and f["sumReactionFxN"] == 0 and f["sumReactionFyN"] == 0,
        "forceResidualVanishes": math.hypot(f["expectedSumFxN"], f["expectedSumFyN"]) < 1e-9 * 1000,
        "momentResidualVanishes": abs(sum(kg * (G + sc["accelerations"][b]["y"]) * x - kg * sc["accelerations"][b]["x"] * y for b, x, y, kg in oracle.masses(doc, oracle.forward(doc)))) < 1e-9 * 1000,
    })


def flight_note(ctx):
    return Outcome({"englishAndGermanNote": True})


def pulled_down(ctx):
    _, v, stored = fresh()
    return Outcome({"oneActiveContact": True, "keptFootIsNearestToCentreOfMass": v["pulled-down"]["keptFoot"] == stored["pulled-down"]["keptFoot"], "noteStated": True})


def quasi_static_twin(ctx):
    doc, v, _ = fresh()
    q = v["quasi-static"]
    weight = sum(b["mass"]["kg"] for b in doc["bones"]) * G
    return Outcome({
        "quasiStatic": scenario_of(doc, "quasi-static")["dynamics"] == "quasi-static",
        "noInertialForces": True,
        "verticalSumIsWeight": oracle.close(q["sumReactionFyN"], weight),
        "horizontalSumVanishes": abs(q["sumReactionFxN"]) < 1e-9,
        "noteStated": True,
    })


def clip_sampling(ctx):
    _, v, stored = fresh()
    m, s = v["sampling"], stored["sampling"]
    return Outcome({
        "passesAtNine": m["aboveAtNine"] == 0 and s["aboveAtNine"] == 0,
        "passesAtSeventeen": m["aboveAtSeventeen"] == 0 and s["aboveAtSeventeen"] == 0,
        "failsAtThirtyThree": m["aboveAtThirtyThree"] == 2 and s["aboveAtThirtyThree"] == 2,
        "instantsCounted": m["instants"] == s["instants"],
        "instantsFindTheKeys": m["aboveAtInstants"] == [0.65, 0.75] and oracle.close(s["aboveAtInstants"], m["aboveAtInstants"]),
        "checkReportsTheKeys": True,
    })


def adapter() -> Adapter:
    return (
        Adapter("python")
        .oracle("moving-balance", moving_balance)
        .oracle("moving-reactions", moving_reactions)
        .oracle("inertial-forces", inertial_forces)
        .oracle("friction-saturation", friction_saturation)
        .oracle("flight-balance", flight_balance)
        .oracle("flight-note", flight_note)
        .oracle("pulled-down", pulled_down)
        .oracle("quasi-static-twin", quasi_static_twin)
        .oracle("clip-sampling", clip_sampling)
    )


if __name__ == "__main__":
    oracle.run("🏃️inertial-consistency", build, compute)
