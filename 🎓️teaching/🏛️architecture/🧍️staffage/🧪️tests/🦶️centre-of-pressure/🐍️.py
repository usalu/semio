"""🦶️ Oracle of the centre of pressure of a single foot: the base moment of the loaded stance from an anastruct fixed-support beam, COP = M / N clamped at half the footprint.

@see https://anastruct.readthedocs.io
@see ./🥒️.feature
"""
import json
from pathlib import Path

from anastruct import SystemElements

from semio_repo_test import Adapter, Outcome

ROOT = Path(__file__).resolve().parent.parent.parent
DOCUMENT = json.loads((ROOT / "🧫️fixtures/🦶️centre-of-pressure/🔣️.json").read_text(encoding="utf-8"))
G = DOCUMENT["gravityMS2"]
LEG_KG = next(bone["mass"]["kg"] for bone in DOCUMENT["bones"] if bone["id"] == "leg")
TORSO_KG = next(bone["mass"]["kg"] for bone in DOCUMENT["bones"] if bone["id"] == "torso")
FOOT = DOCUMENT["anchors"][0]
LENGTH, WIDTH = FOOT["footprintLengthM"], FOOT["footprintWidthM"]


def stance(scenario):
    offset = next(s for s in DOCUMENT["scenarios"] if s["id"] == scenario)["bones"]["torso"]["y"]
    beam = SystemElements()
    beam.add_element([[0, 0], [offset, 0]], EA=1e9, EI=1e7)
    beam.add_support_fixed(1)
    beam.point_load(1, Fy=-LEG_KG * G)
    beam.point_load(2, Fy=-TORSO_KG * G)
    beam.solve()
    base = beam.get_node_results_system(1)
    normal, moment = float(-base["Fy"]), float(-base["Tz"])
    limit = LENGTH / 2
    unclamped = moment / normal
    return normal, moment, max(-limit, min(limit, unclamped)), unclamped, abs(unclamped) > limit, limit


def rounded(value):
    return round(float(value), 9)


def within(ctx):
    normal, moment, cop, unclamped, clamped, _ = stance("within")
    return Outcome({"clamped": clamped, "normalN": rounded(normal), "baseMomentNm": rounded(moment), "copX": rounded(cop), "copUnderCentreOfMass": not clamped, "balanced": not clamped, "pressurePa": rounded(normal / (LENGTH * WIDTH))})


def beyond(ctx):
    normal, _, cop, unclamped, clamped, limit = stance("beyond")
    return Outcome({"clamped": clamped, "copX": rounded(cop), "residualMzNm": rounded(-(normal * (unclamped - limit))), "unbalancedNoted": clamped, "unbalanced": abs(normal * (unclamped - limit)) > 1})


def notes(ctx):
    return Outcome({"stated": stance("within")[4] is False})


def adapter() -> Adapter:
    return Adapter("python").oracle("within-footprint", within).oracle("beyond-footprint", beyond).oracle("assumption-notes", notes)
