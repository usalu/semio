"""🧵️ Oracle and fixture generator of the statically indeterminate members: a propped cantilever (root bone and bone fixed to its parent) and a two-span beam, each solved again by the anastruct finite-element frame solver and stated next to the closed forms (R = 3wL/8, M = wL²/8, δmax = wL⁴/185EI-type, three-moment equation).

Run `uv run --project 🎓️teaching/🏛️architecture/⚡️energy/🏗️authoring/📦️packages/🐍️python --group test python -I 🐍️.py [--write]`.

@see https://anastruct.readthedocs.io
@see ./🥒️.feature
"""
import json
import math
import sys
from importlib.metadata import version
from pathlib import Path

from anastruct import SystemElements

try:
    from semio_repo_test import Adapter, Outcome
except ImportError:
    Adapter = Outcome = None

FIXTURE = Path(__file__).resolve().parents[2] / "🧫️fixtures" / "🧵️indeterminate-member" / "🔣️.json"
E_PA, A, I, C, G, W = 2.1e11, 2.85e-3, 1.943e-5, 0.1, 9.81, 2000.0
L, SPAN_A, SPAN_B = 4.0, 3.0, 4.0
STEP = 1 / 16
SECTION = {"areaM2": A, "secondMomentM4": I, "extremeFibreM": C, "material": "steel"}


def beam(length, parent=None, x=0.0):
    return {"id": "beam", "parent": parent, "x": x, "y": 0, "angleDeg": 0, "lengthM": length, "mass": {"kg": W * length / G, "comX": length / 2, "comY": 0, "distribution": "uniform"}, "section": SECTION}


def model(case, bones, anchors, supports):
    return {"case": case, "gravityMS2": G, "dynamics": "quasi-static", "kind": "structural", "materials": [{"id": "steel", "elasticModulusPa": E_PA}], "root": {"x": 0, "y": 0, "angleDeg": 0}, "bones": bones, "anchors": anchors, "contacts": [], "supports": supports, "loads": [], "scenarios": []}


def support(anchor, bone, x, kind):
    return {"id": anchor, "bone": bone, "x": x, "y": 0, "kind": "support", "support": kind, **({"normalDeg": 90} if kind == "roller" else {})}


def frame(length, supports, fixed_at=None):
    ss = SystemElements()
    count = round(length / STEP)
    for i in range(count):
        ss.add_element([[i * STEP, 0], [(i + 1) * STEP, 0]], EA=E_PA * A, EI=E_PA * I)
    ss.q_load(q=-W, element_id=list(range(1, count + 1)))
    for x, kind in supports:
        node = round(x / STEP) + 1
        {"fixed": ss.add_support_fixed, "pin": ss.add_support_hinged, "roller": ss.add_support_roll}[kind](node)
    ss.solve()
    return ss


def summarise(ss, length, supports):
    nodes = {round(x / STEP) + 1: kind for x, kind in supports}
    reactions = {str(round(x, 6)): float(-ss.get_node_results_system(round(x / STEP) + 1)["Fy"]) for x, _ in supports}
    moment = {str(round(x, 6)): float(-ss.get_node_results_system(round(x / STEP) + 1)["Tz"]) for x, kind in supports if kind == "fixed"}
    w = [float(-ss.get_node_results_system(i)["uy"]) for i in range(1, round(length / STEP) + 2)]
    return {"reactionFyN": reactions, "reactionMomentNm": moment, "deflectionM": {str(round(i * STEP, 6)): w[i] for i in range(len(w)) if i % 8 == 0 and i != 16}, "maxDeflectionM": min(w)}


ARM, ARM_AT, SLING_DEG, WIND, WIND_AT = 1.5, (1.0, 3.0), (60.0, 120.0), 1000.0, 0.75


def frame_with_slings():
    ss = SystemElements()
    count = round(L / STEP)
    for i in range(count):
        ss.add_element([[i * STEP, 0], [(i + 1) * STEP, 0]], EA=E_PA * A, EI=E_PA * I)
    ss.q_load(q=-W, element_id=list(range(1, count + 1)))
    steps = round(ARM / STEP)
    for x in ARM_AT:
        for i in range(steps):
            ss.add_element([[x, i * STEP], [x, (i + 1) * STEP]], EA=E_PA * A, EI=E_PA * I)
    ss.add_support_roll(1)
    ss.add_support_roll(count + 1)
    tips = [ss.find_node_id([x, ARM]) for x in ARM_AT]
    for tip, degrees in zip(tips, SLING_DEG):
        ss.add_support_roll(tip, direction="x", angle=degrees - 90)
    ss.point_load(ss.find_node_id([ARM_AT[0], WIND_AT]), Fx=WIND)
    ss.solve()
    results = [ss.get_node_results_system(n) for n in (1, count + 1, *tips)]
    slings = [float(-(r["Fx"] * math.cos(math.radians(d)) + r["Fy"] * math.sin(math.radians(d)))) for r, d in zip(results[2:], SLING_DEG)]
    return {"leftN": float(-results[0]["Fy"]), "rightN": float(-results[1]["Fy"]), "sling1N": slings[0], "sling2N": slings[1], "sling1AlongNormal": bool(abs(-results[2]["Fx"] * math.sin(math.radians(SLING_DEG[0])) + results[2]["Fy"] * math.cos(math.radians(SLING_DEG[0]))) < 1e-6 * W)}


POINT, POINT_AT, PROP_AT = 3200.0, 1.0, 2.0


def bearing_released():
    def run(third):
        ss = SystemElements()
        count = round(L / STEP)
        for i in range(count):
            ss.add_element([[i * STEP, 0], [(i + 1) * STEP, 0]], EA=E_PA * A, EI=E_PA * I)
        for i in range(round(ARM / STEP)):
            ss.add_element([[PROP_AT, i * STEP], [PROP_AT, (i + 1) * STEP]], EA=E_PA * A, EI=E_PA * I)
        ss.add_support_hinged(1)
        ss.add_support_roll(ss.find_node_id([PROP_AT, ARM]))
        if third:
            ss.add_support_roll(count + 1)
        ss.point_load(ss.find_node_id([POINT_AT, 0]), Fy=-POINT)
        ss.solve()
        return [float(-ss.get_node_results_system(n)["Fy"]) for n in ((1, ss.find_node_id([PROP_AT, ARM]), count + 1) if third else (1, ss.find_node_id([PROP_AT, ARM])))]

    released, continuous = run(False), run(True)
    return {"leftN": released[0], "slingN": released[1], "continuousRightN": continuous[2], "handLeftN": POINT / 2, "handSlingN": POINT / 2}


def closed_form_propped():
    x = (15 - math.sqrt(33)) / 16
    return {"propN": 3 * W * L / 8, "wallN": 5 * W * L / 8, "wallMomentNm": W * L**2 / 8, "closedMaxDeflectionM": -W * L**4 * x**2 * (2 * x * x - 5 * x + 3) / (48 * E_PA * I), "maxAtFraction": x}


def closed_form_two_span():
    a, b = SPAN_A, SPAN_B
    mb = W * (a**3 + b**3) / (8 * (a + b))
    ra, rc = W * a / 2 - mb / a, W * b / 2 - mb / b
    return {"supportMomentNm": mb, "leftN": ra, "middleN": W * (a + b) - ra - rc, "rightN": rc}


def build():
    wall = {"id": "wall", "parent": None, "x": 0, "y": 0, "angleDeg": 0, "lengthM": 0.5}
    propped = [(0.0, "fixed"), (L, "roller")]
    two_span = [(0.0, "pin"), (SPAN_A, "roller"), (SPAN_A + SPAN_B, "roller")]
    cases = [
        {"id": "propped-root", "model": model("🧵️propped-root", [beam(L)], [support("wall", "beam", 0, "fixed"), support("prop", "beam", L, "roller")], ["wall", "prop"]), "expected": {**closed_form_propped(), **summarise(frame(L, propped), L, propped)}},
        {"id": "propped-child", "model": model("🧵️propped-child", [wall, beam(L, "wall")], [support("wall", "wall", 0, "fixed"), support("prop", "beam", L, "roller")], ["wall", "prop"]), "expected": {**closed_form_propped(), **summarise(frame(L, propped), L, propped)}},
        {"id": "unsupported-parent", "model": model("🧵️unsupported-parent", [wall, beam(L, "wall")], [support("wall", "beam", 0, "fixed"), support("prop", "beam", L, "roller")], ["wall", "prop"]), "expected": {**closed_form_propped(), **summarise(frame(L, propped), L, propped)}},
        {"id": "two-span", "model": model("🧵️two-span", [beam(SPAN_A + SPAN_B)], [support("left", "beam", 0, "pin"), support("middle", "beam", SPAN_A, "roller"), support("right", "beam", SPAN_A + SPAN_B, "roller")], ["left", "middle", "right"]), "expected": {**closed_form_two_span(), **summarise(frame(SPAN_A + SPAN_B, two_span), SPAN_A + SPAN_B, two_span)}},
    ]
    arms = [{"id": f"arm-{i + 1}", "parent": "beam", "x": x, "y": 0, "angleDeg": 90, "lengthM": ARM, "joint": "fixed", "section": SECTION} for i, x in enumerate(ARM_AT)]
    slung = model("🧵️frame-with-slings", [beam(L), *arms], [{"id": "left", "bone": "beam", "x": 0, "y": 0, "kind": "contact", "support": "contact", "normalDeg": 90, "frictionCoefficient": 0}, {"id": "right", "bone": "beam", "x": L, "y": 0, "kind": "contact", "support": "contact", "normalDeg": 90, "frictionCoefficient": 0}, *[{"id": f"sling-{i + 1}", "bone": f"arm-{i + 1}", "x": ARM, "y": 0, "kind": "support", "support": "roller", "normalDeg": d} for i, d in enumerate(SLING_DEG)]], ["sling-1", "sling-2"])
    slung["contacts"] = ["left", "right"]
    slung["loads"] = [{"id": "wind", "bone": "arm-1", "at": {"x": ARM_AT[0], "y": WIND_AT}, "fxN": WIND, "fyN": 0}]
    plate = {"kind": "contact", "support": "pin", "footprintLengthM": 0.3, "footprintWidthM": 0.12}
    arm = {"id": "arm", "parent": "beam", "x": PROP_AT, "y": 0, "angleDeg": 90, "lengthM": ARM, "joint": "fixed", "section": SECTION}
    bearing = model("🧵️released-bearing", [{**beam(L), "mass": None}, arm], [{"id": "bearing-l", "bone": "beam", "x": 0, "y": 0, **plate}, {"id": "bearing-r", "bone": "beam", "x": L, "y": 0, **plate}, {"id": "sling", "bone": "arm", "x": ARM, "y": 0, "kind": "support", "support": "roller", "normalDeg": 90}], ["sling"])
    bearing["bones"][0].pop("mass")
    bearing["contacts"] = ["bearing-l", "bearing-r", "sling"]
    bearing["loads"] = [{"id": "point", "bone": "beam", "at": {"x": POINT_AT, "y": 0}, "fxN": 0, "fyN": -POINT}]
    cases.append({"id": "released-bearing", "model": bearing, "expected": bearing_released()})
    cases.append({"id": "frame-with-slings", "model": slung, "expected": frame_with_slings()})
    return {"oracle": {"tool": "anastruct", "version": version("anastruct")}, "loadNPerM": W, "cases": cases}


def live():
    return build()


def case(document, name):
    return next(c for c in document["cases"] if c["id"] == name)["expected"]


def projection_propped(ctx):
    live_doc = live()
    out = []
    for name in ("propped-root", "propped-child"):
        e = case(live_doc, name)
        prop, wall, moment = e["reactionFyN"][str(L)], e["reactionFyN"]["0.0"], e["reactionMomentNm"]["0.0"]
        out.append({
            "id": name,
            "propN": round(prop, 1),
            "wallN": round(wall, 1),
            "wallMomentNm": round(moment, 1),
            "equalsClosedForm": math.isclose(prop, e["propN"], rel_tol=1e-6) and math.isclose(wall, e["wallN"], rel_tol=1e-6) and math.isclose(moment, e["wallMomentNm"], rel_tol=1e-6),
        })
    return Outcome(out)


def projection_deflection(ctx):
    live_doc = live()
    out = []
    for name in ("propped-root", "propped-child"):
        e = case(live_doc, name)
        out.append({"id": name, "maxDeflectionMm": round(-e["maxDeflectionM"] * 1000, 2), "closedFormWithinHalfPercent": math.isclose(e["maxDeflectionM"], e["closedMaxDeflectionM"], rel_tol=5e-3), "propDoesNotDeflect": abs(e["deflectionM"][str(L)]) < 1e-9, "wallDoesNotDeflect": abs(e["deflectionM"]["0.0"]) < 1e-9})
    return Outcome(out)


def unsupported_parent(ctx):
    e = case(live(), "unsupported-parent")
    wall, prop, moment = e["reactionFyN"]["0.0"], e["reactionFyN"][str(L)], e["reactionMomentNm"]["0.0"]
    return Outcome({"propN": round(prop, 1), "wallN": round(wall, 1), "wallMomentNm": round(moment, 1), "carriesTheWholeLoad": math.isclose(wall + prop, W * L, rel_tol=1e-6), "equalsClosedForm": math.isclose(prop, e["propN"], rel_tol=1e-6) and math.isclose(wall, e["wallN"], rel_tol=1e-6) and math.isclose(moment, e["wallMomentNm"], rel_tol=1e-6)})


def two_span_reactions(ctx):
    e = case(live(), "two-span")
    return Outcome({"leftN": round(e["reactionFyN"]["0.0"], 1), "middleN": round(e["reactionFyN"][str(SPAN_A)], 1), "rightN": round(e["reactionFyN"][str(SPAN_A + SPAN_B)], 1), "equalsThreeMoment": all(math.isclose(e["reactionFyN"][k], e[name], rel_tol=1e-6) for k, name in (("0.0", "leftN"), (str(SPAN_A), "middleN"), (str(SPAN_A + SPAN_B), "rightN")))})


def two_span_deflection(ctx):
    e = case(live(), "two-span")["deflectionM"]
    return Outcome({"mm": {key: round(-value * 1000, 2) for key, value in sorted(e.items(), key=lambda item: float(item[0]))}, "supportsDoNotDeflect": all(abs(e[k]) < 1e-9 for k in ("0.0", str(SPAN_A), str(SPAN_A + SPAN_B)))})


def slings(ctx):
    e = case(live(), "frame-with-slings")
    return Outcome({"leftN": round(e["leftN"], 1), "rightN": round(e["rightN"], 1), "sling1N": round(e["sling1N"], 1), "sling2N": round(e["sling2N"], 1), "slingsAlongNormal": e["sling1AlongNormal"]})


def released(ctx):
    e = case(live(), "released-bearing")
    return Outcome({"leftN": round(e["handLeftN"], 1), "slingN": round(e["handSlingN"], 1), "rightN": 0.0, "bearingWouldPull": e["continuousRightN"] < 0})


def adapter():
    return Adapter("python").oracle("propped-reactions", projection_propped).oracle("propped-deflection", projection_deflection).oracle("unsupported-parent", unsupported_parent).oracle("two-span-reactions", two_span_reactions).oracle("two-span-deflection", two_span_deflection).oracle("frame-with-slings", slings).oracle("released-bearing", released)


if __name__ == "__main__":
    document = build()
    if "--write" in sys.argv:
        FIXTURE.write_text(json.dumps(document, ensure_ascii=False, indent=1) + "\n", encoding="utf-8", newline="\n")
    for c in document["cases"]:
        e = c["expected"]
        print(c["id"], {k: v for k, v in e.items() if k != "deflectionM"})
