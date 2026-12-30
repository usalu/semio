"""🚦️ Independent EN 1990 document oracle: a committed snapshot (JSON on stdin or a path) to the utilisation of every check family of the spec-trace `check` rows (`--json`, default: `{"checks":[{"id","utilization","status"}]}`; `--self-check`: closed forms and third-party libraries). It wraps the brute-force combination, FORM and Table D1 oracle `../⚖️compliance/🐍️.py` (scipy) for effects and adds the divisions by the member resistance or criterion that the report defines: STR/GEO 6.10, 6.10a/b, reversal `.min` of every combination check except EQU, set C, EQU (destabilising effect over R_d, stabilising demand over R_d + E_stb), 6.11b/6.12b against R_d,STR and `.geo` against R_d,GEO (seismic in both senses), SLS 6.14b to 6.16b, transient A2, A1.4 deflection and vibration, fatigue range and Palmgren-Miner damage, Annex B (beta, DSL, IL, working life), Annex C FORM, Annex D design value, E90.10 to E90.12. Utilisation of a minimum check is required over provided (EN 1990 6.4.1 style). Every row carries its status: a fail above 1, a warning where the clause only recommends (Table 2.1, Tables B4 and B5, the fatigue range, different traffic groups under one id; components of one traffic group without a common id fail; both without a utilisation), `unverifiedBasis` where the check cites an unverified registry entry (`../📜️citation/🐍️.py`) or is met on a basis nobody confirmed (`without_source`). Written from EN 1990 and the clause tables, not from the Rust. SI throughout."""

import importlib.util
import json
import math
import pathlib
import re
import shlex
import sys

import numpy as np
from scipy.stats import norm

HERE = pathlib.Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("en1990_compliance", HERE.parent / "⚖️compliance" / "🐍️.py")
comp = importlib.util.module_from_spec(spec)
spec.loader.exec_module(comp)
spec = importlib.util.spec_from_file_location("en1990_citation", HERE.parent / "📜️citation" / "🐍️.py")
citation = importlib.util.module_from_spec(spec)
spec.loader.exec_module(citation)

STATUS, VALUES = {}, {}
KD_NODES = (1, 2, 3, 4, 5, 6, 8, 10, 20, 30)
KD_D2 = (4.36, 3.77, 3.56, 3.44, 3.37, 3.33, 3.27, 3.23, 3.16, 3.13)
KD_INFINITY = 3.04


def KD_KNOWN_D2(n):
    """📈 k_d,n of Table D2 (V_X known): the tabulated nodes, linear in 1/n between them (n = infinity: 3.04)."""
    nodes = [1.0 / x for x in KD_NODES] + [0.0]
    values = list(KD_D2) + [KD_INFINITY]
    return float(np.interp(1.0 / n, nodes[::-1], values[::-1]))


def determinate(series):
    """🧪️ Whether Table D1 has a k_n for the series: one test with a known coefficient of variation, three without."""
    return series["sampleSize"] >= (1 if series["variationKnown"] > 0 else 3) and series["mean"] > 0 and series["conversionFactor"] > 0


def xd_ok(series):
    """✅ The design value X_d of the series exists: a positive sample, mean and spread (the Annex D.7.2 evaluation is determinate)."""
    return series["sampleSize"] >= 1 and series["mean"] > 0 and series["stdDev"] >= 0 and series["conversionFactor"] > 0


DWL = {1: (10, 10), 2: (10, 30), 3: (15, 30), 4: (50, 50), 5: (100, 100)}
ALPHA_CR_ELASTIC, ALPHA_CR_PLASTIC = 10.0, 15.0
RAIL_DEFLECTION = 600.0
RECOMMENDED = ("en1990.annex-b.dsl", "en1990.annex-b.il")
GROUP_COEFFICIENT = {
    ("gr1a", "road_traffic"): 1.0, ("gr1a", "road_udl"): 1.0, ("gr1a", "road_pedestrian"): 1.0, ("gr1b", "road_single_axle"): 1.0,
    ("gr2", "road_horizontal"): 1.0, ("gr3", "road_gr3_pedestrian"): 1.0, ("gr4", "road_gr4_crowd"): 1.0, ("gr5", "road_special"): 1.0,
}


def effective_group(doc, variable):
    """🚦️ The exclusive group of a variable: its trafficGroups row (lower-cased key) wins over the free group text."""
    row = next((r for r in doc.get("trafficGroups", []) if r["variableId"] == variable["id"]), None)
    return row["group"].lower() if row else comp.group_named(variable.get("group", ""))
TRAFFIC_GROUP = {
    "road_traffic": "gr1a", "road_udl": "gr1a", "road_pedestrian": "gr1a", "road_single_axle": "gr1b", "road_horizontal": "gr2",
    "road_gr3_pedestrian": "gr3", "road_gr4_crowd": "gr4", "road_special": "gr5", "footbridge_crowd": "fb-crowd", "footbridge_service": "fb-service",
    "rail_traffic": "lm71", "rail_sw2": "sw2", "rail_unloaded": "unloaded", "rail_hslm": "hslm",
}


ACCOMPANYING = {("gr2", "road_traffic"), ("gr5", "road_traffic")}


def split_groups(doc, traffic):
    """🚦️ Load groups whose components do not act as one load (EN 1991-2 4.5.1: a group is one characteristic action): two or more components without one common, non-empty id. LM1 that the table places as accompanying load in gr2 or gr5 (Table 4.4a) is left out while its own group keeps a load of that category."""
    rows = {row["variableId"] for row in doc.get("trafficGroups", [])}
    ids = {}
    for q, natural in traffic:
        chosen = effective_group(doc, q)
        kept = any(o["category"] == q["category"] and effective_group(doc, o) == natural for o, _ in traffic)
        if not (q["id"] in rows and (chosen, q["category"]) in ACCOMPANYING and kept):
            ids.setdefault(natural, []).append(chosen)
    return [group for group, chosen in ids.items() if len(chosen) > 1 and (len(set(chosen)) > 1 or not chosen[0])]


CAP = 1.0e6


def divide(demand, capacity):
    """➗️ Demand over capacity, 0 for a demand against the verified direction; without a capacity any demand fails with the largest ratio a report shows."""
    return min(max(demand, 0.0) / capacity, CAP) if capacity > 0 else CAP if demand > 0 else 0.0


def situation_resistance(member, equation, family):
    """🛡️ The resistance of the accidental (6.11b) or seismic (6.12b) situation and whether it is the assumed persistent one: 0 means not entered."""
    own = member[f"rd{family}{'Accidental' if equation == '6.11b' else 'Seismic'}"]
    return (own, False) if own > 0 else (member[f"rd{family}"], True)


def actions_of(doc, member):
    eff = {(x["memberId"], x["actionId"]): x["influence"] for x in doc["effects"]}
    acts = []
    for p in doc["permanents"]:
        acts.append(dict(id=p["id"], cls="P" if p["kind"] == "prestress" else "G", value=eff.get((member["id"], p["id"]), 0.0) * p["gk"], cat="", group=""))
    for q in doc["variables"]:
        value = eff.get((member["id"], q["id"]), 0.0) * q["qk"]
        acts.append(dict(id=q["id"], cls="Q", value=value, cat=comp.category(q["category"], doc["altitudeM"]), group=effective_group(doc, q), cap=comp.wind_beside_traffic(doc, member, q, value)))
    for a in doc["accidentals"]:
        acts.append(dict(id=a["id"], cls="A", value=eff.get((member["id"], a["id"]), 0.0) * a["ad"], cat="", group=""))
    gi = {"I": 0.8, "II": 1.0, "III": 1.2, "IV": 1.4}
    for s in doc["seismics"]:
        acts.append(dict(id=s["id"], cls="E", value=eff.get((member["id"], s["id"]), 0.0) * gi[s["importanceClass"]] * s["aEk"], cat="", group=""))
    return acts


def rail_dynamic(span, frequency, speed):
    """🚆️ Whether a dynamic analysis is required: above 200 km/h, or outside the span range 4 m to 100 m or the frequency band of Fig. 6.10."""
    if speed > 200.0 or not 4.0 <= span <= 100.0:
        return True
    return not (80.0 / span if span <= 20.0 else 23.58 * span**-0.592) <= frequency <= 94.76 * span**-0.748


def crossing_too_long(span, speed):
    """⏳️ Whether the longest train of Annex E (HSLM-A, N coaches of length D and the bogie axle spacing d) needs more than 300 s over the deck at 0.3 times 1.2 times the line speed; the resonance estimate covers no longer crossing."""
    trains = ((18, 18, 2.0), (17, 19, 3.5), (16, 20, 2.0), (15, 21, 3.0), (14, 22, 2.0), (13, 23, 2.0), (13, 24, 2.0), (12, 25, 2.5), (11, 26, 2.0), (11, 27, 2.0))
    return (span + max(n * coach + axles for n, coach, axles in trains)) / (0.3 * 1.2 * speed / 3.6) > 300.0


def below_bounds(doc):
    """📏️ The numbers below the lower bound of the snapshot schema, each a failing check named after its field."""
    schema = json.loads((pathlib.Path(__file__).resolve().parents[2] / "🧬️schema/📸️snapshot/🔣️.json").read_text(encoding="utf-8"))
    tables = [("", "", [doc])] + [(name, rule["items"].get("$ref", "").split("/")[-1], doc.get(name, [])) for name, rule in schema["properties"].items() if rule.get("type") == "array"]
    rows = {}
    for table, definition, items in tables:
        fields = (schema["$defs"].get(definition, {}) if table else schema).get("properties", {})
        bounded = [name for name, rule in fields.items() if rule.get("type") == "number" and rule.get("minimum") == 0]
        rows.update({f"en1990.input.{f'{table}.' + item['id'] + '.' if table else ''}{name}": "fail" for item in items for name in bounded if not item[name] >= 0})
    return rows


def rail_limit(doc, sls, key):
    """🚆️ The limit of a rail deck beside the entered one (EN 1990 A2.4.4.2): 3.5 m/s² on ballast and 5.0 m/s² on slab track (ballast depth 0); the rotation t / s with the track twist t of 4.5, 3.0 or 1.5 mm per 3 m up to 120, up to 200 and above 200 km/h and the gauge s; `None` without speed or gauge."""
    if key == "acceleration":
        return 3.5 if sls["ballastDepth"] > 0 else 5.0
    if sls["lineSpeed"] <= 0 or sls["trackGauge"] <= 0:
        return None
    return (4.5 if sls["lineSpeed"] <= 120 else 3.0 if sls["lineSpeed"] <= 200 else 1.5) / (sls["trackGauge"] * 1000.0)


def without_source(doc):
    """📕️ The checks whose met verdict has no confirmed basis: the unfavourable side of a dimension (4.3) is not in the document, the test results lack the partial factor gamma_m of D.7.2, and a target beta between 1 and 50 years is interpolated."""
    interpolated = ("en1990.annex-c.beta", "en1990.annex-c.form.") if 1 < doc["referencePeriodYears"] < 50 else ()
    return ("en1990.e11.geometry.", "en1990.annex-d.", *interpolated)


def zero_psi(doc, variable):
    """0️⃣ Whether a justified project value sets a combination factor of the action to 0 against the annex (EN 1990 A1.1: a deviation is a choice, a forgotten value is none); the later row of a factor wins."""
    annex, chosen = "De" if doc["annex"] == "De" else "En", {}
    names = {"", variable["id"], variable["category"], variable["group"], comp.category(variable["category"], doc["altitudeM"])}
    for row in doc["factorOverrides"]:
        if row["factor"].startswith("psi") and row["target"].strip() in names and row["justification"].strip() and 0 <= row["value"] <= 1:
            chosen[row["factor"]] = row["value"]
    return any(value == 0 != comp.psi_of(annex, comp.category(variable["category"], doc["altitudeM"]))[int(name[3:])] for name, value in chosen.items())


def unknown_actions(doc, member):
    """🕳️ The classes of the declared actions whose part in the combinations is not known (EN 1990 6.4.3.1: a combination holds every action that can occur at the same time): no entry for the member, no magnitude, snow without the altitude that selects its factors (Table A1.1), a factor of 0 that may be forgotten. An influence of 0 says that the action does not reach the member."""
    influence = {}
    for effect in doc["effects"]:
        if effect["memberId"] == member["id"]:
            influence.setdefault(effect["actionId"], effect["influence"])
    classes = set()
    for name, table, size in (("G", "permanents", "gk"), ("Q", "variables", "qk"), ("A", "accidentals", "ad"), ("E", "seismics", "aEk")):
        for action in doc[table]:
            if influence.get(action["id"]) == 0:
                continue
            snow = name == "Q" and action["category"].startswith("snow") and action["category"] in ("snow", "snow_high") and doc["altitudeM"] == 0
            if action["id"] not in influence or action[size] == 0 or snow or name == "Q" and zero_psi(doc, action):
                classes.add(name)
    return classes


def left_open(doc):
    """⚖️ The checks that rest on a forgotten entry: met, they prove nothing and stay open; failed, they stay failed, because the known part alone exceeds the limit."""
    rows = set()
    for m in doc["members"]:
        mid, unknown = m["id"], unknown_actions(doc, m)
        if unknown & {"G", "Q"}:
            rows |= {f"en1990.{family}.{mid}.{equation}{side}" for family in ("str", "geo") for equation in ("6.10", "6.10a", "6.10b") for side in ("", ".min")}
            rows |= {f"en1990.{row}{side}" for row in (f"geo.{mid}.set-c", f"a2.transient.{mid}", f"a2.transient.{mid}.geo", f"a2.transient.{mid}.equ", f"a2.transient.{mid}.equ-stab", f"equ.destab.{mid}", f"equ.stab.{mid}", *(f"sls.{mid}.{equation}" for equation in ("6.14b", "6.15b", "6.16b"))) for side in ("", ".min")}
        if "Q" in unknown:
            rows.add(f"en1990.fat.{mid}")
        for equation, design in (("6.11b", "A"), ("6.12b", "E")):
            if unknown & {"G", "Q", design}:
                rows |= {f"en1990.{equation}.{mid}{part}{side}" for part in ("", ".geo") for side in ("", ".min")}
        if 0 in (m["deflectionW1"], m["deflectionW3"]):
            rows.add(f"en1990.a14.deflection.{mid}")
        if m["materialConversionFactor"] <= 0:
            rows.add(f"en1990.e10.material.{mid}")
        if m["deflectionW3"] == 0:
            rows.add(f"en1990.a14.deflection-w3.{mid}")
    for sls in doc["bridgeSls"]:
        rows |= {f"en1990.a2.{key}.{sls['memberId']}.{sls['id']}" for key, field in (("acceleration", "deckAcceleration"), ("twist", "deckTwist"), ("deflection", "bridgeDeflection")) if sls[field] == 0}
        if doc["structureKind"] == "railBridge" and rail_limit(doc, sls, "twist") is None:
            rows.add(f"en1990.a2.twist.{sls['memberId']}.{sls['id']}")
    for analysis in doc["reliabilityAnalyses"]:
        if analysis["actionMean"] == 0 or analysis["secondActionMean"] == 0 and analysis["secondActionSd"] > 0:
            rows.add(f"en1990.annex-c.form.{analysis['id']}")
    for series in doc["testSeries"]:
        if series["stdDev"] == 0 and series["variationKnown"] <= 0:
            rows.add(f"en1990.annex-d.{series['id']}")
        if series["theoryVariation"] == 0:
            rows.add(f"en1990.annex-d.{series['id']}.standard")
    return rows


def missing_inputs(doc):
    """🕳️ The checks that an absent input prevents, with the status they report instead of a comparison: fail for a contradiction, unverifiedBasis for partly entered data, notApplicable when nothing is entered."""
    rows, kind = below_bounds(doc), doc["structureKind"]
    decks = {}
    for sls in doc["bridgeSls"] if kind != "building" else []:
        if sls["memberId"] in decks:
            rows[f"en1990.integrity.bridgeSls.{sls['id']}.repeated"] = "fail"
        decks.setdefault(sls["memberId"], sls)
    seen = set()
    for index, effect in enumerate(doc["effects"]):
        pair = (effect["memberId"], effect["actionId"])
        if pair in seen:
            rows[f"en1990.integrity.effects.{index}.repeated"] = "fail"
        seen.add(pair)
    if doc["designWorkingLifeYears"] <= 0 and doc["designWorkingLifeCategory"] in DWL:
        rows |= dict.fromkeys(["en1990.table-2.1.design-working-life"] + ["en1990.a2.working-life"] * (kind != "building"), "fail" if doc["designWorkingLifeYears"] < 0 else "unverifiedBasis")
    if any(zero_psi({**doc, "factorOverrides": [row]}, variable) for row in doc["factorOverrides"] for variable in doc["variables"]):
        rows |= {f"en1990.override.{row['id']}": "unverifiedBasis" for row in doc["factorOverrides"] if any(zero_psi({**doc, "factorOverrides": [row]}, variable) for variable in doc["variables"])}
    for m in doc["members"]:
        mid, sls = m["id"], decks.get(m["id"])
        if not any(action["value"] for action in actions_of(doc, m)):
            rows[f"en1990.actions.{mid}"] = "unverifiedBasis" if unknown_actions(doc, m) else "notApplicable"
        else:
            criteria = {f"en1990.sls.{mid}.{equation}": m[field] > 0 for equation, field in (("6.14b", "slsLimitChar"), ("6.15b", "slsLimitFreq"), ("6.16b", "slsLimitQp"))}
            rows |= {key: "unverifiedBasis" if any(criteria.values()) else "notApplicable" for key, entered in criteria.items() if not entered}
        if sls and sls["bridgeDeflection"] != 0 and sls["bridgeDeflectionLimit"] <= 0:
            rows[f"en1990.a2.deflection.{mid}.{sls['id']}"] = "unverifiedBasis"
        if sls and kind == "railBridge" and sls["lineSpeed"] <= 0:
            rows[f"en1990.a2.rail-speed.{mid}.{sls['id']}"] = "unverifiedBasis"
        elif sls and kind == "railBridge":
            for key, field in (("twist", "deckTwist"), ("acceleration", "deckAcceleration"), ("end-rotation", "endRotation")):
                if sls[field] == 0:
                    rows[f"en1990.a2.rail-{key}.{mid}.{sls['id']}"] = "unverifiedBasis"
            if sls["deckTwist"] != 0 and sls["trackGauge"] <= 0:
                rows[f"en1990.a2.rail-twist.{mid}.{sls['id']}"] = "unverifiedBasis"
            if (min(sls["naturalFrequency"], sls["deckMass"], m["span"]) <= 0 or crossing_too_long(m["span"], sls["lineSpeed"])) and rail_dynamic(m["span"], sls["naturalFrequency"], sls["lineSpeed"]):
                rows[f"en1990.a2.rail-resonance.{mid}.{sls['id']}"] = "unverifiedBasis"
        for key, height, drift in (("frame-drift", "frameHeight", "frameDrift"), ("storey-drift", "storeyHeight", "storeyDrift")) if kind == "building" else ():
            if m[drift] != 0 and m[height] <= 0:
                rows[f"en1990.a14.{key}.{mid}"] = "fail"
            elif m[drift] == 0:
                rows[f"en1990.a14.{key}.{mid}"] = "unverifiedBasis" if m[height] > 0 else "notApplicable"
        net = comp.net_deflection(m["deflectionW1"], m["deflectionW2"], m["deflectionW3"], m["precamber"])
        for key, ratio, value in (("deflection", "deflectionLimitRatio", net), ("deflection-w3", "deflectionLimitRatioW3", m["deflectionW3"])):
            if m["span"] <= 0 and m[ratio] > 0:
                rows[f"en1990.a14.{key}.{mid}"] = "fail" if value != 0 else "unverifiedBasis"
            elif m[ratio] <= 0 and value != 0:
                rows[f"en1990.a14.{key}.{mid}"] = "unverifiedBasis"
        if m["vibrationFrequencyMin"] <= 0 and m["vibrationFrequency"] != 0:
            rows[f"en1990.a14.vibration.{mid}"] = "unverifiedBasis"
        absent = [m[field] <= 0 for field in ("materialStrengthK", "materialPartialFactor")]
        if any(absent) and m["materialDesignStrength"] > 0:
            rows[f"en1990.e10.material.{mid}"] = "fail"
        elif any(absent):
            rows[f"en1990.e10.material.{mid}"] = "notApplicable" if all(absent) else "unverifiedBasis"
        elif m["materialConversionFactor"] <= 0 and m["materialDesignStrength"] <= 0:
            rows[f"en1990.e10.material.{mid}"] = "unverifiedBasis"
        if m["nominalDimension"] <= 0 and (m["designDimension"] > 0 or m["dimensionTolerance"] != 0):
            rows[f"en1990.e11.geometry.{mid}"] = "fail"
        elif m["nominalDimension"] <= 0:
            rows[f"en1990.e11.geometry.{mid}"] = "notApplicable"
        elif m["dimensionTolerance"] == 0:
            rows[f"en1990.e11.geometry.{mid}"] = "unverifiedBasis"
        if m["memberAlphaCr"] <= 0:
            rows[f"en1990.e12.analysis.{mid}"] = "unverifiedBasis" if m["secondOrderAnalysis"] >= 0.5 else "notApplicable"
        reached = {effect["actionId"] for effect in doc["effects"] if effect["memberId"] == mid and effect["influence"] != 0}
        if any(action[size] == 0 and action["id"] in reached for table, size in (("permanents", "gk"), ("variables", "qk"), ("accidentals", "ad"), ("seismics", "aEk")) for action in doc[table]):
            rows[f"en1990.actions.zero.{mid}"] = "unverifiedBasis"
        if any(bin["memberId"] == mid and min(bin["detailCategory"], bin["stressRange"], bin["cycles"]) <= 0 for bin in doc["fatigueSpectra"]):
            rows[f"en1990.fat.damage.{mid}"] = "unverifiedBasis"
        if sls and kind == "footbridge" and sls["deckAcceleration"] == 0 and sls["deckAccelerationLimit"] <= 0:
            rows[f"en1990.a2.acceleration.{mid}.{sls['id']}"] = "unverifiedBasis"
    for analysis in doc["reliabilityAnalyses"]:
        if analysis["secondActionMean"] != 0 and analysis["secondActionSd"] <= 0:
            rows[f"en1990.annex-c.form.{analysis['id']}"] = "fail"
        elif min(analysis["resistanceSd"], analysis["actionSd"]) <= 0 or doc["referencePeriodYears"] <= 0:
            rows[f"en1990.annex-c.form.{analysis['id']}"] = "unverifiedBasis"
    for series in doc["testSeries"]:
        if series["required"] <= 0 or not determinate(series):
            rows[f"en1990.annex-d.{series['id']}"] = "unverifiedBasis"
    if doc["referencePeriodYears"] <= 0:
        rows["en1990.annex-c.beta"] = "unverifiedBasis"
    return rows


def evaluate(doc):
    """📋️ Every check id this oracle reproduces with its utilisation."""
    STATUS.clear()
    VALUES.clear()
    complete = {**doc, "testSeries": [series for series in doc["testSeries"] if determinate(series)], "reliabilityAnalyses": [analysis for analysis in doc["reliabilityAnalyses"] if min(analysis["resistanceSd"], analysis["actionSd"]) > 0], "fatigueSpectra": [bin for bin in doc["fatigueSpectra"] if min(bin["detailCategory"], bin["stressRange"], bin["cycles"]) > 0], "referencePeriodYears": doc["referencePeriodYears"] if doc["referencePeriodYears"] > 0 else 50.0}
    base = comp.snapshot(complete)
    annex = "De" if doc["annex"] == "De" else "En"
    domain = 2 if doc["structureKind"] != "building" else 1
    kfi = comp.KFI[annex][int(doc["reliabilityClass"][2:])]
    rows = {}

    def put(key, value):
        if value is not None and math.isfinite(value):
            rows[key] = value

    rail = doc["structureKind"] == "railBridge"

    def governing(sls, key, entered):
        standard = rail_limit(doc, sls, key) if rail and entered > 0 else None
        return entered if standard is None else min(entered, standard)

    for sls in doc.get("bridgeSls", []) if doc["structureKind"] in ("footbridge", "railBridge", "roadBridge") else []:
        key = f"{sls['memberId']}.{sls['id']}"
        if (doc["structureKind"] == "footbridge" or rail) and (sls["deckAccelerationLimit"] > 0 or sls["deckAcceleration"] != 0):
            put(f"en1990.a2.acceleration.{key}", divide(abs(sls["deckAcceleration"]), governing(sls, "acceleration", sls["deckAccelerationLimit"])))
        if rail and (sls["deckTwistLimit"] > 0 or sls["deckTwist"] != 0):
            put(f"en1990.a2.twist.{key}", divide(abs(sls["deckTwist"]), governing(sls, "twist", sls["deckTwistLimit"])))
        if sls["bridgeDeflectionLimit"] > 0:
            span = next((m["span"] for m in doc["members"] if m["id"] == sls["memberId"]), 0.0)
            put(f"en1990.a2.deflection.{key}", abs(sls["bridgeDeflection"]) / min([sls["bridgeDeflectionLimit"]] + [span / RAIL_DEFLECTION] * (rail and span > 0)))

    if doc["structureKind"] in ("roadBridge", "footbridge", "railBridge"):
        traffic = [(q, TRAFFIC_GROUP[q["category"]]) for q in doc["variables"] if q["category"] in TRAFFIC_GROUP]
        split = split_groups(doc, traffic)
        if split or len({g for _, g in traffic}) >= 2:
            def violates(q, g):
                return effective_group(doc, q) == "" or any(
                    o is not q and ((effective_group(doc, o) == effective_group(doc, q) and og != g) or (og == g and effective_group(doc, o) != effective_group(doc, q)))
                    for o, og in traffic
                )
            put("en1990.a2.traffic-groups", 0.0)
            STATUS["en1990.a2.traffic-groups"] = "fail" if split else "warning" if any(violates(q, g) for q, g in traffic) else "pass"
        for row in doc.get("trafficGroups", []):
            variable = next((q for q in doc["variables"] if q["id"] == row["variableId"]), None)
            coefficient = GROUP_COEFFICIENT.get((row["group"].lower(), variable["category"])) if variable else None
            if coefficient is not None and TRAFFIC_GROUP.get(variable["category"]) == row["group"].lower():
                put(f"en1990.a2.traffic-group.{row['id']}", 0.0)

    declared = [action["id"] for kind in ("permanents", "variables", "accidentals", "seismics") for action in doc[kind]]
    for m in doc["members"]:
        mid = m["id"]
        wired = {effect["actionId"] for effect in doc["effects"] if effect["memberId"] == mid}
        assessed = not doc["effects"] or bool(wired) and wired <= set(declared)
        if assessed and set(declared) - wired:
            put(f"en1990.actions.missing.{mid}", 0.0)
            STATUS[f"en1990.actions.missing.{mid}"] = "unverifiedBasis"
        if not any(action["value"] for action in actions_of(doc, m)):
            base = {key: value for key, value in base.items() if not re.search(rf"\.{re.escape(mid)}(\.|$)", key) or ".fat.damage." in key}
        for kind, field in (("str", "rdStr"), ("geo", "rdGeo")):
            for key, value in base.items():
                if key.startswith(f"en1990.{kind}.{mid}.") and key.endswith(("6.10", "6.10a", "6.10b", ".min")) and not key.startswith(f"en1990.geo.{mid}.set-c"):
                    put(key, divide(value, m[field]))
        for effect, row, field in [
            (f"geo.{mid}.set-c", f"geo.{mid}.set-c", "rdGeo"),
            (f"a2.transient.{mid}", f"a2.transient.{mid}", "rdStr"),
            (f"a2.transient.{mid}.geo", f"a2.transient.{mid}.geo", "rdGeo"),
            *((f"sls.{mid}.{eq}", f"sls.{mid}.{eq}", field) for eq, field in (("6.14b", "slsLimitChar"), ("6.15b", "slsLimitFreq"), ("6.16b", "slsLimitQp"))),
        ]:
            for side in ("", ".min"):
                if f"en1990.{effect}{side}" in base:
                    put(f"en1990.{row}{side}", divide(base[f"en1990.{effect}{side}"], m[field]))
        for equation in ("6.11b", "6.12b"):
            if f"en1990.{equation}.{mid}" not in base:
                continue
            for part, family in (("", "Str"), (".geo", "Geo")):
                resistance, assumed = situation_resistance(m, equation, family)
                if assumed:
                    put(f"en1990.resistance.assumed.{mid}.{equation}", 0.0)
                    STATUS[f"en1990.resistance.assumed.{mid}.{equation}"] = "warning"
                for side in ("", ".min"):
                    if f"en1990.{equation}.{mid}{side}" in base:
                        put(f"en1990.{equation}.{mid}{part}{side}", divide(base[f"en1990.{equation}.{mid}{side}"], resistance))
        acts = actions_of(doc, m)
        if any(action["value"] for action in acts):
            execution = any(action["cls"] == "Q" and action["cat"] in comp.EXECUTION and action["value"] != 0 for action in acts)
            for transient, names in ((False, (f"equ.destab.{mid}", f"equ.stab.{mid}")), *([(True, (f"a2.transient.{mid}.equ", f"a2.transient.{mid}.equ-stab"))] if execution else [])):
                w = comp.worst(comp.combos(acts, "6.10", annex, domain, "equ", kfi, transient=transient), True)
                for side, pair in (("", (w[0], -w[1])), (".min", comp.reversed_equilibrium(acts, annex, domain, kfi, transient))):
                    if pair:
                        put(f"en1990.{names[0]}{side}", divide(max(pair[0] - pair[1], 0.0), m["rdEquDestab"]))
                        put(f"en1990.{names[1]}{side}", divide(pair[0], m["rdEquStab"] + pair[1]))
        if m["deflectionLimitRatio"] > 0 and m["span"] > 0:
            put(f"en1990.a14.deflection.{mid}", abs(comp.net_deflection(m["deflectionW1"], m["deflectionW2"], m["deflectionW3"], m["precamber"])) / (m["span"] / m["deflectionLimitRatio"]))
        if m["deflectionLimitRatioW3"] > 0 and m["span"] > 0:
            put(f"en1990.a14.deflection-w3.{mid}", abs(m["deflectionW3"]) / (m["span"] / m["deflectionLimitRatioW3"]))
        if m["vibrationFrequencyMin"] > 0:
            put(f"en1990.a14.vibration.{mid}", divide(m["vibrationFrequencyMin"], m["vibrationFrequency"]))
        if m["rdFat"] > 0 and f"en1990.fat.{mid}" in base:
            put(f"en1990.fat.{mid}", base[f"en1990.fat.{mid}"] / m["rdFat"])
            if rows[f"en1990.fat.{mid}"] > 1.0 + 1e-9 and f"en1990.fat.damage.{mid}" in base and f"en1990.fat.damage.{mid}" not in missing_inputs(doc):
                STATUS[f"en1990.fat.{mid}"] = "warning"
        if f"en1990.fat.damage.{mid}" in base:
            put(f"en1990.fat.damage.{mid}", base[f"en1990.fat.damage.{mid}"])
        if m["materialStrengthK"] > 0 and m["materialPartialFactor"] > 0 and m["materialDesignStrength"] > 0:
            eta = m["materialConversionFactor"] if m["materialConversionFactor"] > 0 else 1.0
            put(f"en1990.e10.material.{mid}", m["materialDesignStrength"] / (eta * m["materialStrengthK"] / m["materialPartialFactor"]))
        if m["nominalDimension"] > 0 and m["dimensionTolerance"] != 0 and m["designDimension"] > 0:
            deviation = abs(m["designDimension"] - m["nominalDimension"])
            put(f"en1990.e11.geometry.{mid}", max(abs(m["dimensionTolerance"]) / deviation, 1.0) if deviation < abs(m["dimensionTolerance"]) else abs(m["dimensionTolerance"]) / deviation)
        if 0 < m["memberAlphaCr"] < 1 and m["secondOrderAnalysis"] >= 0.5:
            put(f"en1990.e12.analysis.{mid}", 1.0 / m["memberAlphaCr"])
        if m["memberAlphaCr"] > 0 and m["secondOrderAnalysis"] < 0.5:
            put(f"en1990.e12.analysis.{mid}", ALPHA_CR_PLASTIC / m["memberAlphaCr"])
            STATUS[f"en1990.e12.analysis.{mid}"] = "fail" if m["memberAlphaCr"] < ALPHA_CR_ELASTIC else "warning" if m["memberAlphaCr"] < ALPHA_CR_PLASTIC else "pass"
    for series in doc.get("testSeries", []):
        xd = base.get(f"en1990.annex-d.{series['id']}")
        if xd is not None:
            put(f"en1990.annex-d.{series['id']}", divide(series["required"], xd))
    for series in doc.get("testSeries", []):
        n, known = series["sampleSize"], series["variationKnown"]
        if known > 0 and n >= 1 and xd_ok(series):
            kd = KD_KNOWN_D2(n)
            put(f"en1990.annex-d.{series['id']}.direct", 0.0)
            STATUS[f"en1990.annex-d.{series['id']}.direct"] = "info"
            VALUES[f"en1990.annex-d.{series['id']}.direct"] = series["conversionFactor"] * series["mean"] * (1.0 - kd * known)
        if n < 3 and xd_ok(series):
            put(f"en1990.annex-d.{series['id']}.sample", 0.0)
            STATUS[f"en1990.annex-d.{series['id']}.sample"] = "warning"
    for analysis in doc.get("reliabilityAnalyses", []):
        if analysis["resistanceDistribution"] != "normal" or analysis["actionDistribution"] != "normal" or analysis["resistanceSd"] <= 0 or analysis["actionSd"] <= 0:
            continue
        ratio = analysis["actionSd"] / analysis["resistanceSd"]
        inside = 0.16 < ratio < 7.6
        put(f"en1990.annex-c.alpha.{analysis['id']}", 0.0)
        STATUS[f"en1990.annex-c.alpha.{analysis['id']}"] = "info" if inside else "warning"
        mr, sr, me, se = analysis["resistanceMean"], analysis["resistanceSd"], analysis["actionMean"], analysis["actionSd"]
        beta = (mr - me) / math.hypot(sr, se)
        r_star, e_star = mr - sr * sr / math.hypot(sr, se) * beta, me + se * se / math.hypot(sr, se) * beta
        r_k, e_k = norm.ppf(0.05, mr, sr), norm.ppf(0.98, me, se)
        if min(r_k, e_k, r_star, e_star) > 0:
            put(f"en1990.annex-c.partial-factors.{analysis['id']}", 0.0)
            STATUS[f"en1990.annex-c.partial-factors.{analysis['id']}"] = "info"
            VALUES[f"en1990.annex-c.partial-factors.{analysis['id']}"] = r_k / r_star * e_star / e_k
    rc = int(doc["reliabilityClass"][2:])
    for analysis in doc.get("reliabilityAnalyses", []):
        beta = base.get(f"_form.en1990.annex-c.form.{analysis['id']}")
        second = analysis["secondActionSd"]
        if beta is not None and second > 0:
            normal = {analysis[f"{name}Distribution"] for name in ("resistance", "action", "secondAction")} == {"normal"}
            beta = (analysis["resistanceMean"] - analysis["actionMean"] - analysis["secondActionMean"]) / math.sqrt(analysis["resistanceSd"] ** 2 + analysis["actionSd"] ** 2 + second**2) if normal else None
        if beta is not None:
            b1, b50 = comp.BETA[rc]
            put(f"en1990.annex-c.form.{analysis['id']}", divide(comp.beta_target(b1, b50, complete["referencePeriodYears"]), beta))
    put("en1990.annex-c.beta", divide(base["_limit.en1990.annex-c.beta"], doc["betaComputed"]))
    for key, field, prefix in (("dsl", "supervisionLevel", "DSL"), ("il", "inspectionLevel", "IL")):
        text = doc[field].upper()
        if text in (f"{prefix}1", f"{prefix}2", f"{prefix}3"):
            put(f"en1990.annex-b.{key}", rc / int(text[-1]))
    lo, hi = DWL.get(doc["designWorkingLifeCategory"], (None, None))
    if hi:
        put("en1990.table-2.1.design-working-life", doc["designWorkingLifeYears"] / hi)
        STATUS["en1990.table-2.1.design-working-life"] = "pass" if lo <= doc["designWorkingLifeYears"] <= hi else "warning"
    if doc["consequenceClass"] in (1, 2, 3):
        put("en1990.annex-b.rc-vs-cc", 0.0)
        STATUS["en1990.annex-b.rc-vs-cc"] = "pass" if doc["consequenceClass"] == int(doc["reliabilityClass"][2:]) else "warning"
    if doc["structureKind"] in ("roadBridge", "footbridge", "railBridge"):
        years = doc["designWorkingLifeYears"]
        put("en1990.a2.working-life", min(years, 100.0) / 100.0)
        STATUS["en1990.a2.working-life"] = "pass" if abs(years - 100.0) < 1e-6 else "warning"
    for key, status in missing_inputs(doc).items():
        rows[key], STATUS[key] = 0.0, status
    forgotten = left_open(doc)
    for key, value in rows.items():
        verdict = STATUS.get(key, "pass" if value <= 1.0 + 1e-9 else "warning" if key.startswith(RECOMMENDED) else "fail")
        if key in forgotten and value <= 1.0 + 1e-9 and verdict in ("pass", "warning"):
            verdict = "unverifiedBasis"
        if verdict == "pass" and key.startswith(without_source(doc)):
            verdict = "unverifiedBasis"
        STATUS[key] = citation.settle(verdict, citation.cited(doc, key, comp.category), annex)
    return rows


def example_document(text):
    """📖️ The snapshot of an example in its text form: `key=value` lines and `name [column:TYPE …] { rows }` tables, typed by the snapshot schema."""
    schema = json.loads((HERE.parents[1] / "🧬️schema" / "📸️snapshot" / "🔣️.json").read_text(encoding="utf8"))
    camel = lambda name: re.sub(r"-(\w)", lambda match: match[1].upper(), name)
    plain = lambda word: re.sub(r"[^a-z0-9]", "", word.lower())

    def rule(node):
        while "$ref" in node:
            node = schema["$defs"][node["$ref"].rsplit("/", 1)[-1]]
        return node

    def typed(node, word):
        node = rule(node)
        if node.get("type") in ("integer", "number"):
            return int(word) if node["type"] == "integer" else float(word)
        return next(name for name in node["enum"] if plain(name) == plain(word)) if "enum" in node else word

    document, table = {}, None
    for line in filter(str.strip, text.split("\n")[1:]):
        if table and line.strip() == "}":
            table = None
        elif table:
            document[table[0]].append({key: typed(table[2][key], word) for key, word in zip(table[1], shlex.split(line), strict=True)})
        elif "{" in line:
            name, columns = camel(line.split()[0]), re.search(r"\[(.*)\]", line)[1].split()
            table = (name, [camel(column.split(":")[0]) for column in columns], rule(schema["properties"][name]["items"])["properties"])
            document[name] = []
        else:
            for pair in shlex.split(line):
                key, word = pair.split("=", 1)
                document[camel(key)] = typed(schema["properties"][camel(key)], word)
    return document


def broken_names():
    """🏷️ The fixtures and examples whose failing checks contradict their name: `-pass` and `-compliant` have none, `-fail` and `-failing` at least one."""
    base = HERE.parents[1]
    documents = {path.parent.name: json.loads(path.read_text(encoding="utf8")) for group in ("🚦️check-outcome", "🚄️rail-and-overrides") for path in (base / "🧪️tests" / "🧫️fixtures" / group).glob("*/🔣️.json")}
    documents |= {path.parent.name: example_document(path.read_text(encoding="utf8")) for path in (base / "🖼️assets").glob("*/*/🗣️.dsl.semio")}
    promises = {name: name.endswith(("-fail", "-failing")) for name in documents if name.endswith(("-pass", "-compliant", "-fail", "-failing"))}
    assert sum(promises.values()) >= 12 and len(promises) - sum(promises.values()) >= 12, promises
    broken = []
    for name, promised in promises.items():
        rows = evaluate(documents[name])
        if promised != any(STATUS[check] == "fail" for check in rows):
            broken.append(name)
    return broken


def registry_tables():
    """📇️ The tables of this oracle beside the registry rows the program reads, both written from the clauses."""
    pairs = [(f"working-life.category-{number}.{side}", years) for number, span in DWL.items() for side, years in zip(("min", "max"), span)]
    pairs += [("a2.working-life", 100), ("form.alpha_dominant", 1.0), ("form.alpha_other", 0.4)]
    pairs += [(f"annex-b.{key}.rc{number}", number) for key in ("dsl", "il", "rc-of-cc") for number in (1, 2, 3)]
    pairs += [(f"annex-d.k-n.v-known.n-{n}", k) for n, k in [*zip(comp.KN_NODES, comp.KN_KNOWN), ("inf", comp.KN_INF)]]
    pairs += [(f"annex-d.k-n.v-unknown.n-{n}", k) for n, k in [*comp.KN_UNKNOWN.items(), ("inf", comp.KN_INF)]]
    pairs += [(f"annex-d.k-d-n.v-known.n-{n}", k) for n, k in [*zip(KD_NODES, KD_D2), ("inf", KD_INFINITY)]]
    return pairs


def self_check():
    """🧪️ Third-party agreement: FORM of two normal variables against the closed form and scipy.stats, k_n against scipy.stats.t, the elastic line of a beam against anastruct and Pynite."""
    import numpy as np
    from scipy import stats

    assert not broken_names(), broken_names()
    assert len(registry_tables()) == 53
    for name, value in registry_tables():
        row = citation.entries()[f"ndp.en1990.{name}"]
        assert row["recommended"] == row["naDe"] == value, (name, row["recommended"], row["naDe"], value)
    r = comp.scipy_dist("normal", 300.0, 30.0)
    e = comp.scipy_dist("normal", 150.0, 30.0)
    beta, *_ = comp.form(r, e)
    closed = (300.0 - 150.0) / math.hypot(30.0, 30.0)
    assert abs(beta - closed) < 1e-6, (beta, closed)
    assert abs(float(stats.norm.cdf(-beta)) - float(stats.norm.cdf(-closed))) < 1e-9
    table = comp.table_d1()
    assert abs(table["unknown"][4] - float(stats.t.ppf(0.95, 4) * math.sqrt(1 + 1 / 5))) < 1e-12
    from anastruct import SystemElements

    ss = SystemElements(EA=1e9, EI=1e6)
    ss.add_element([[0, 0], [6, 0]])
    ss.add_support_hinged(1)
    ss.add_support_roll(2)
    ss.q_load(-10.0, 1)
    ss.solve()
    reaction = abs(ss.get_node_results_system(1)["Fy"])
    assert abs(reaction - 30.0) < 1e-6, reaction
    from Pynite import FEModel3D

    length, ei = 6.0, 210e9 * 1.0e-4
    model = FEModel3D()
    model.add_material("S", 210e9, 81e9, 0.3, 7850)
    for name, x in (("A", 0.0), ("B", length)):
        model.add_node(name, x, 0, 0)
    model.add_section("Sec", 0.01, 1.0e-4, 1.0e-4, 1e-6)
    model.add_member("M", "A", "B", "S", "Sec")
    model.def_support("A", True, True, True, True, False, False)
    model.def_support("B", False, True, True, False, False, False)
    model.add_member_dist_load("M", "Fy", -10.0, -10.0)
    model.analyze()
    moment = max(abs(model.members["M"].max_moment("Mz")), abs(model.members["M"].min_moment("Mz")))
    assert abs(moment - 10.0 * length ** 2 / 8) < 1e-6 * 45, moment
    mid = abs(model.members["M"].deflection("dy", 0.5 * length))
    assert abs(mid - 5 * 10.0 * length ** 4 / (384 * ei)) < 5e-3 * mid
    s = 0.25
    line = abs(model.members["M"].deflection("dy", s * length)) / mid
    assert abs(line - 3.2 * s * (1 - 2 * s * s + s ** 3)) < 5e-3, line
    print(json.dumps({"form_beta": beta, "closed": closed, "reaction": reaction, "moment": moment}))


def main():
    if "--self-check" in sys.argv:
        return self_check()
    paths = [a for a in sys.argv[1:] if not a.startswith("--")]
    doc = json.load(open(paths[0], encoding="utf8")) if paths else json.load(sys.stdin)
    rows = evaluate(doc)
    print(json.dumps({"checks": [{"id": k, "utilization": v, "status": STATUS[k], **({"value": VALUES[k]} if k in VALUES else {})} for k, v in rows.items()]}))


if __name__ == "__main__":
    main()
