"""🫁️ Oracle of the breathing catalog rules: numpy judges the respiration patterns, the breath emitters, the transpiration and the operating keys of the catalog files read here without any code of the TypeScript fixture loader.

@see https://numpy.org/doc/stable/reference/generated/numpy.isclose.html
@see ./🥒️.feature
"""
import json
from pathlib import Path

import numpy as np

from semio_repo_test import Adapter, Outcome

CATALOG = Path(__file__).resolve().parent.parent.parent / "🗂️catalog"
RESTING_MET = 1.2


def load():
    assets = []
    for folder in sorted(p for p in CATALOG.iterdir() if p.is_dir() and p.name != "🎭️styles"):
        for entry in folder.iterdir():
            file = entry / "🔣️.json"
            if entry.is_dir() and file.exists():
                assets.append(json.loads(file.read_text(encoding="utf-8"))["asset"])
    return sorted(assets, key=lambda a: a["id"])


ASSETS = load()
HUMANS = [a for a in ASSETS if (a["thermal"].get("body") or {}).get("species") == "human"]
ADULTS = [a for a in HUMANS if a["thermal"]["body"]["massKg"] >= 40]
TREES = [a for a in ASSETS if any(r["model"] == "leaf" for r in a["thermal"]["regions"])]


def human_census(ctx):
    assert len(HUMANS) >= 25 and len(ADULTS) >= 24
    return Outcome({"humans": [a["id"] for a in HUMANS], "adults": [a["id"] for a in ADULTS]})


def resting_rate(ctx):
    projection = {}
    for asset in ADULTS:
        patterns = {p["id"]: p for p in asset["thermal"]["respiration"]["patterns"]}
        first = asset["thermal"]["respiration"]["patterns"][0]["id"]
        rows = []
        for pose in asset["poses"]:
            met = pose["thermal"].get("activityMet")
            if met is None or met > RESTING_MET:
                continue
            pattern = patterns[pose["thermal"].get("breathing", first)]
            assert 12 <= pattern["rateBpm"] <= 16, pose["id"]
            rows.append([pose["id"], pattern["id"], pattern["rateBpm"]])
        projection[asset["id"]] = rows
    return Outcome(projection)


def pattern_cycle(ctx):
    projection = {}
    for asset in HUMANS:
        rows = []
        for p in asset["thermal"]["respiration"]["patterns"]:
            total = np.sum([p["inhaleFraction"], p["pauseAfterInhaleFraction"], p["exhaleFraction"], p["pauseAfterExhaleFraction"]])
            rows.append([p["id"], bool(p["exhaleFraction"] >= p["inhaleFraction"]), bool(np.isclose(total, 1.0, rtol=0, atol=5e-10))])
        projection[asset["id"]] = rows
    return Outcome(projection)


def breath_emitters(ctx):
    projection = {}
    for asset in HUMANS:
        emitters = {e["id"]: e for e in asset["thermal"]["emitters"]}
        anchors = {a["id"]: a for a in asset["anchors"]}
        bones = {b["id"] for b in asset["rig"]["bones"]}
        bodies = [(asset["thermal"]["respiration"], True)] + [(p["respiration"], False) for p in asset["thermal"]["passengers"] if p.get("respiration") is not None]
        rows = []
        for respiration, head in bodies:
            for emitter_id in (respiration["noseEmitter"], respiration["mouthEmitter"]):
                emitter = emitters[emitter_id]
                assert emitter["kind"] == "breath", emitter_id
                anchor = anchors[emitter["anchor"]]
                assert anchor["bone"] in bones
                assert not head or "head" in anchor["bone"]
                rows.append([head, emitter_id, anchor["id"], anchor["bone"]])
        projection[asset["id"]] = rows
    return Outcome(projection)


def tree_transpiration(ctx):
    projection = {}
    for asset in TREES:
        leaves = {r["id"] for r in asset["thermal"]["regions"] if r["model"] == "leaf"}
        transpiration = [e for e in asset["thermal"]["emitters"] if e["kind"] == "transpiration"]
        plumes = [e for e in asset["thermal"]["emitters"] if e["kind"] == "plume"]
        assert transpiration and all(e.get("region") in leaves for e in transpiration)
        assert not any(e.get("region", "") in leaves for e in plumes)
        projection[asset["id"]] = {"leaves": sorted(leaves), "transpiration": [e["id"] for e in transpiration], "plumes": [e["id"] for e in plumes]}
    return Outcome(projection)


def operating_keys(ctx):
    emitters = keyed = regioned = mandatory = 0
    for asset in ASSETS:
        keys = {o["id"] for o in asset["thermal"]["operating"]}
        regions = {r["id"] for r in asset["thermal"]["regions"]}
        for e in asset["thermal"]["emitters"]:
            emitters += 1
            if "operatingKey" in e:
                assert e["operatingKey"] in keys, e["id"]
                keyed += 1
            if "region" in e:
                assert e["region"] in regions, e["id"]
                regioned += 1
            if e["kind"] in ("exhaust", "flue", "fan"):
                assert "operatingKey" in e, e["id"]
                mandatory += 1
    return Outcome({"assets": len(ASSETS), "emitters": emitters, "keyed": keyed, "regioned": regioned, "mandatory": mandatory})


def adapter() -> Adapter:
    return (
        Adapter("python")
        .oracle("human-census", human_census)
        .oracle("resting-rate", resting_rate)
        .oracle("pattern-cycle", pattern_cycle)
        .oracle("breath-emitters", breath_emitters)
        .oracle("tree-transpiration", tree_transpiration)
        .oracle("operating-keys", operating_keys)
    )
