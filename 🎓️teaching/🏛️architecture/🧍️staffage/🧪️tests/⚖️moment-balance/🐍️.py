"""⚖️ Oracle of the moment balance: numpy sums the centre of mass, the reaction at the nearest point of the patch and the residual moment about the centre of mass with cross products, independently of the solver.

@see https://numpy.org/doc/stable/reference/generated/numpy.cross.html
@see ./🥒️.feature
"""
import json
from pathlib import Path

import numpy as np
from scipy.integrate import dblquad
from scipy.optimize import linprog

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


ALL = IDS + ["gap", "yaw-within", "yaw-beyond"]
ANCHORS = {a["id"]: a for a in DOCUMENT["anchors"]}


def scenario(name):
    return next(s for s in DOCUMENT["scenarios"] if s["id"] == name)


def mean_radius(length, width):
    value, _ = dblquad(lambda y, x: np.hypot(x, y), -length / 2, length / 2, -width / 2, width / 2, epsabs=1e-12, epsrel=1e-12)
    return value / (length * width)


def patch_corners(anchor):
    x = anchor["y"]
    return [np.array([x + sx * anchor["footprintLengthM"] / 2, 0.0, anchor["z"] + sz * anchor["footprintWidthM"] / 2]) for sx in (-1, 1) for sz in (-1, 1)]


def judge(name):
    sc = scenario(name)
    com, _, weight, _ = state(name)
    couple = sum(load["momentYNm"] for load in sc.get("loads", []))
    contacts = sc.get("contacts", DOCUMENT["contacts"])
    corners = [(i, c) for i, a in enumerate(contacts) for c in patch_corners(ANCHORS[a])]
    n = len(corners)
    c_vec = np.array([com[0], 0.0, com[2]])
    levers = np.array([np.cross(p - c_vec, [0.0, 1.0, 0.0]) for _, p in corners])
    cost = np.zeros(n + 2 * len(contacts) + 1)
    cost[-1] = 1.0
    a_ub, b_ub = [], []
    required = np.array([0.0, -couple, 0.0])
    for j in range(3):
        for sign in (1.0, -1.0):
            row = np.zeros_like(cost)
            row[:n] = sign * levers[:, j]
            if j == 1:
                for i in range(len(contacts)):
                    row[n + 2 * i], row[n + 2 * i + 1] = sign, -sign
            row[-1] = -1.0
            a_ub.append(row)
            b_ub.append(sign * required[j] / weight)
    for i, a in enumerate(contacts):
        row = np.zeros_like(cost)
        row[n + 2 * i] = row[n + 2 * i + 1] = 1.0
        for k, (owner, _) in enumerate(corners):
            if owner == i:
                row[k] = -ANCHORS[a]["frictionCoefficient"] * mean_radius(ANCHORS[a]["footprintLengthM"], ANCHORS[a]["footprintWidthM"])
        a_ub.append(row)
        b_ub.append(0.0)
    a_eq = np.zeros((1, cost.size))
    a_eq[0, :n] = 1.0
    result = linprog(cost, A_ub=np.array(a_ub), b_ub=np.array(b_ub), A_eq=a_eq, b_eq=[1.0], bounds=[(0, None)] * cost.size, method="highs")
    assert result.status == 0
    lp = float(result.fun) * weight
    boxes = [patch_corners(ANCHORS[a]) for a in contacts]
    lo = np.min([p for box in boxes for p in box], axis=0)
    hi = np.max([p for box in boxes for p in box], axis=0)
    roll = weight * max(lo[2] - c_vec[2], c_vec[2] - hi[2], 0.0)
    pitch = weight * max(lo[0] - c_vec[0], c_vec[0] - hi[0], 0.0)
    capacity = sum(ANCHORS[a]["frictionCoefficient"] * mean_radius(ANCHORS[a]["footprintLengthM"], ANCHORS[a]["footprintWidthM"]) * weight for a in contacts[:1]) if len(contacts) == 1 else None
    yaw = max(abs(couple) - capacity, 0.0) if capacity is not None else 0.0
    closed = max(roll, pitch, yaw)
    assert abs(closed - lp) < 1e-6, (name, closed, lp)
    tolerance = weight * DOCUMENT["toleranceM"]
    cause = None
    if lp > tolerance:
        cause = ["lateral", "along", "yaw"][int(np.argmax([roll, pitch, yaw]))]
    return {"id": name, "cause": cause, "shortfallNm": round(lp, 4) + 0.0}


def verdict(ctx):
    tolerance = state("rest")[2] * DOCUMENT["toleranceM"]
    return Outcome({"toleranceNm": rounded(tolerance), "verdicts": [judge(s) for s in ALL]})


def radius(ctx):
    return Outcome([rounded(mean_radius(l, b)) for l, b in ((0.25, 0.1), (0.07, 0.065), (0.1, 0.1))])


def limits(ctx):
    return Outcome([rounded(np.clip(dz, -0.05, 0.05)) for dz in (0.2, -0.2, 0.03)])


def adapter() -> Adapter:
    return Adapter("python").oracle("sway-moves-centre", centre).oracle("residual-moment", residual).oracle("rule-verdict", verdict).oracle("mean-radius", radius).oracle("limits", limits)
