"""⚖️ Oracle of the moment balance: numpy sums the centre of mass, the reaction at the nearest point of the patch and the residual moment about the centre of mass with cross products, independently of the solver.

@see https://numpy.org/doc/stable/reference/generated/numpy.cross.html
@see ./🥒️.feature
"""
import json
from pathlib import Path

import numpy as np

from semio_repo_test import Adapter, Outcome

ROOT = Path(__file__).resolve().parent.parent.parent
DOCUMENT = json.loads((ROOT / "🧫️fixtures/⚖️moment-balance/🔣️.json").read_text(encoding="utf-8"))
G = DOCUMENT["gravityMS2"]
IDS = ["rest", "over-foot", "past-foot"]
LEG_KG = next(b["mass"]["kg"] for b in DOCUMENT["bones"] if b["id"] == "leg")
TORSO_KG = next(b["mass"]["kg"] for b in DOCUMENT["bones"] if b["id"] == "torso")
FOOT = DOCUMENT["anchors"][0]
HALF_WIDTH = FOOT["footprintWidthM"] / 2
HALF_LENGTH = FOOT["footprintLengthM"] / 2


def rounded(value):
    return round(float(value), 6) + 0.0


def sway(scenario):
    return next(s for s in DOCUMENT["scenarios"] if s["id"] == scenario)["offsets"]["torso"]["dz"]


def state(scenario):
    masses = np.array([LEG_KG, TORSO_KG])
    places = np.array([[0.0, 0.475, 0.0], [0.0, 0.95, sway(scenario)]])
    places[:, 1] = [0.475, 0.95]
    com = masses @ places / masses.sum()
    weight = masses.sum() * G
    foot = np.array([0.0, 0.0, FOOT["z"]])
    nearest = foot + np.array([float(np.clip(com[0] - foot[0], -HALF_LENGTH, HALF_LENGTH)), 0.0, float(np.clip(com[2] - foot[2], -HALF_WIDTH, HALF_WIDTH))])
    forces = np.array([[0.0, -LEG_KG * G, 0.0], [0.0, -TORSO_KG * G, 0.0], [0.0, weight, 0.0]])
    points = np.vstack([places, nearest])
    moment = np.cross(points - com, forces).sum(axis=0)
    overhang = max(abs(com[2] - foot[2]) - HALF_WIDTH, 0.0)
    return com, moment, weight, overhang


def centre(ctx):
    return Outcome({"comZ": [rounded(state(s)[0][2]) for s in IDS]})


def residual(ctx):
    return Outcome([{"id": s, "mxNm": rounded(state(s)[1][0]), "myNm": rounded(state(s)[1][1]), "mzNm": rounded(state(s)[1][2])} for s in IDS])


def verdict(ctx):
    tolerance = state("rest")[2] * DOCUMENT["toleranceM"]
    out = []
    for s in IDS:
        _, moment, _, overhang = state(s)
        out.append({"id": s, "cause": "lateral" if np.linalg.norm(moment) > tolerance else None, "overhangM": rounded(overhang if np.linalg.norm(moment) > tolerance else 0.0)})
    return Outcome({"toleranceNm": rounded(tolerance), "verdicts": out})


def limits(ctx):
    return Outcome([rounded(np.clip(dz, -0.05, 0.05)) for dz in (0.2, -0.2, 0.03)])


def adapter() -> Adapter:
    return Adapter("python").oracle("sway-moves-centre", centre).oracle("residual-moment", residual).oracle("rule-verdict", verdict).oracle("limits", limits)
