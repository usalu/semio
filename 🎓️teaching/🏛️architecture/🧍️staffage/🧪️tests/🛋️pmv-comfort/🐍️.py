"""🛋️ Oracle of the ISO 7730 comfort: pythermalcomfort `pmv_ppd_iso` (model `7730-2005`, inputs unlimited so the extrapolation is compared too) computes PMV, PPD and the sensation again and judges the votes the TypeScript subject computed.

@see https://pythermalcomfort.readthedocs.io/en/latest/reference/pythermalcomfort.html
@see ./🥒️.feature
@see ./🟦️.ts — the subject
"""
import json
import math
from pathlib import Path

from pythermalcomfort.models import pmv_ppd_iso

from semio_repo_test import Adapter, Outcome

FIXTURES = Path(__file__).resolve().parent.parent.parent / "🧫️fixtures"
FX = json.loads((FIXTURES / "🛋️pmv-comfort/🔣️.json").read_text(encoding="utf-8"))
GAGGE = json.loads((FIXTURES / "🫀️two-node-gagge/🔣️.json").read_text(encoding="utf-8"))
TOLERANCE = FX["tolerances"]
MET_W = 58.15


def live(tdb, tr, v, rh, met, clo, limit=False):
    r = pmv_ppd_iso(tdb=tdb, tr=tr, vr=v, rh=rh, met=met, clo=clo, model="7730-2005", limit_inputs=limit, round_output=False)
    return float(r.pmv), float(r.ppd), str(r.tsv)


def vote(**patch):
    base = {"tdb": 22.0, "tr": 22.0, "v": 0.1, "rh": 50.0, "met": 1.2, "clo": 0.6}
    return live(**{**base, **patch})[0]


def relative_air_speed(speed, met):
    return speed + 0.0052 * max(0.0, met * MET_W - 58)


def pmv_ppd_cases(ctx):
    ours = json.loads(ctx.subject_raw_bytes("typescript"))
    projection = {}
    for case in FX["cases"]:
        i = case["inputs"]
        pmv, ppd, tsv = live(i["tdb"], i["tr"], i["v"], i["rh"], i["met"], i["clo"])
        mine = ours[case["id"]]
        projection[case["id"]] = {"pmvOk": abs(mine["pmv"] - pmv) < TOLERANCE["pmv"], "ppdOk": abs(mine["ppd"] - ppd) < TOLERANCE["ppdPercent"], "sensation": tsv.lower().replace(" ", "-")}
    return Outcome(projection)


def unit_conversions(ctx):
    clo = 0.155
    return Outcome({"cloM2KW": clo, "metWM2": MET_W, "oneClo": round(1 * clo, 12), "roundTrip": round((0.73 * clo) / clo, 12), "metToWatts": round(1.2 * MET_W, 10)})


def relative_air_speed_scenario(ctx):
    return Outcome([round(relative_air_speed(0.1, met), 12) for met in (0.9, 1, 2)])


def validity_limits(ctx):
    neutral = FX["cases"][0]["inputs"]
    cold = next(case for case in FX["cases"] if case["id"] == "outdoor-cold-extrapolated")["inputs"]
    pmv = live(cold["tdb"], cold["tr"], cold["v"], cold["rh"], cold["met"], cold["clo"])[0]
    limited = live(neutral["tdb"], neutral["tr"], neutral["v"], neutral["rh"], neutral["met"], neutral["clo"], limit=True)[0]
    cold_limited = live(cold["tdb"], cold["tr"], cold["v"], cold["rh"], cold["met"], cold["clo"], limit=True)[0]
    return Outcome({
        "neutralValid": not math.isnan(limited),
        "coldValid": not math.isnan(cold_limited),
        "airOutside": not 10 <= cold["tdb"] <= 30,
        "radiantOutside": not 10 <= cold["tr"] <= 40,
        "voteOutside": not -2 <= pmv <= 2,
    })


def monotone_response(ctx):
    return Outcome({
        "warmerAir": vote(tdb=24.0) > vote(),
        "warmerRadiant": vote(tr=30.0) > vote(),
        "moreActivity": vote(met=1.8) > vote(),
        "moreClothing": vote(clo=1.0) > vote(),
        "moreWind": vote(v=0.8) < vote(),
    })


def ppd_floor_and_classes(ctx):
    floor = all(live(c["inputs"]["tdb"], c["inputs"]["tr"], c["inputs"]["v"], c["inputs"]["rh"], c["inputs"]["met"], c["inputs"]["clo"])[1] >= 5 for c in FX["cases"])
    return Outcome({"everyPpdAtLeastFive": floor, "classes": ["cold", "cool", "slightly-cool", "neutral", "slightly-warm", "warm", "hot"]})


def clothing_readback(ctx):
    ours = json.loads(ctx.subject_raw_bytes("typescript"))
    projection = {}
    for case in GAGGE["cases"]:
        i = case["inputs"]
        env = case["asset"]["thermal"]["environment"]
        pmv = live(env["airTempC"], env["meanRadiantTempC"], relative_air_speed(env["windMS"], i["met"]), env["relativeHumidity"] * 100, i["met"], i["clo"])[0]
        mine = ours[case["id"]]
        projection[case["id"]] = {"cloReadBack": abs(mine["clo"] - i["clo"]) < 1e-9, "pmvAgrees": abs(mine["pmv"] - pmv) < TOLERANCE["pmv"]}
    return Outcome(projection)


def asset_without_body(ctx):
    return Outcome({"clothingInsulationClo": None})


def adapter() -> Adapter:
    return (
        Adapter("python")
        .oracle("pmv-ppd-cases", pmv_ppd_cases)
        .oracle("unit-conversions", unit_conversions)
        .oracle("relative-air-speed", relative_air_speed_scenario)
        .oracle("validity-limits", validity_limits)
        .oracle("monotone-response", monotone_response)
        .oracle("ppd-floor-and-classes", ppd_floor_and_classes)
        .oracle("clothing-readback", clothing_readback)
        .oracle("asset-without-body", asset_without_body)
    )
