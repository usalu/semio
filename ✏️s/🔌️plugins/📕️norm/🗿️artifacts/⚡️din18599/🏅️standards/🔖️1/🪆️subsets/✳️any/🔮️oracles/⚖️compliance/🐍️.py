#!/usr/bin/env python3
"""⚡️ Independent energy balance for DIN V 18599 documents, built from sources and not from the Rust code.

The balance is an account of heat flows: every loss is one conductance or one air stream with its own supply temperature, in 50-digit arithmetic.
Table values come from the neutral fixtures of this subset. Their sources, and the statements this file adds, are:
- air streams, usage setpoints and residential gains: dena guide 2023 on DIN V 18599, sections 5 and 9.4 (tables 3, 5 and 6)
- hot water: DIN V 18599-10:2018-09 table 4, max(16.5 - 0.05 A_WE; 8.5) kWh/(m2 a)
- utilisation of gains and losses: EN ISO 13790 12.2, written with expm1 of the logarithms
- envelope that surrounds its volume: the sphere has the least surface (isoperimetric inequality); the edge strip of a slab follows from the Brunn-Minkowski inequality
- reference buildings: GModG Annexes 1 and 2; electricity credit: GModG section 23, month by month
- facade irradiance: DIN V 18599-10 table E.6, the vertical south and north rows. They were transcribed from the same publication as the Rust table, so this file confirms their use but not their transcription.
The hours of use, the outdoor air change, the system efficiencies and the automation factors are assumptions of the model itself and are repeated here.

Usage: `python -I 🐍️.py` self-check; `… <snapshot.json> <report.json>` compares a report; `… <snapshot.json>` prints the balance; `… --zeros <snapshot.json>` prints what its entries of 0 decide.
"""
from __future__ import annotations

import csv
import functools
import importlib.util
import json
import re
import shlex
import struct
import sys
from pathlib import Path

from mpmath import almosteq, cbrt, expm1, isfinite, log, mp, mpf, pi, sqrt

mp.dps = 50
SUBSET = Path(__file__).resolve().parents[2]
NEUTRAL = SUBSET / "🧪️tests/🧫️fixtures"
CASES = SUBSET / "🧬️schema/🧪️tests/⚖️compliance/🧫️fixtures"
KWH = 3_600_000
STATUTORY_SHARE = mpf("0.55")
ANNEX3 = {"1": ("0.28", "0.5"), "2": ("1.5", "2.8"), "3": ("1.5", "3"), "4": ("2.5", "3.1")}
ANNEX3_ROW = {"Window": "2", "GlazedDoor": "2", "RoofWindow": "2", "CurtainWall": "3", "RoofGlazing": "4", "RoofDome": "4", "RooflightStrip": "4"}
DAYS = (31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31)
HORIZONTAL = (29, 44, 97, 189, 221, 241, 210, 180, 127, 77, 31, 17)
VERTICAL = {180: (59, 47, 98, 147, 132, 124, 113, 127, 123, 106, 39, 29), 0: (10, 18, 31, 58, 75, 83, 81, 57, 41, 25, 13, 7)}
GLAZED = {"Window", "GlazedDoor", "CurtainWall", "RoofGlazing", "RoofWindow", "RooflightStrip", "RoofDome"}
EXPOSURE = {"Outdoor": "1", "Ground": "0.6", "Unheated": "0.5", "UnheatedAttic": "0.5", "Heated": "0"}
STORAGE_WH_M2K = {"Light": 50, "Medium": 90, "Heavy": 130}
AIR_CHANGE = {"WFH": "0.5", "Office": "1", "School": "1.5"}
FAN_DAYS = {("Office", "individualOffice2018"): (13, 250), ("Office", "groupOffice2018"): (13, 250), ("School", "classroomOrKindergarten2018"): (9, 200)}
FLAT_U = {"Outdoor": "0.28", "UnheatedAttic": "0.20"}
ORDINARY_USE = {None, "individualOffice2018", "groupOffice2018", "openPlanOffice2018", "meetingAndSeminar2018", "schoolClassroom2018"}
RESIDENTIAL_U = {"Roof": "0.20", "Window": "1.3", "GlazedDoor": "1.3", "CurtainWall": "1.3", "RoofGlazing": "1.4", "RoofWindow": "1.4", "RooflightStrip": "1.4", "RoofDome": "2.7", "Door": "1.8"}


def table(path):
    with path.open(encoding="utf-8") as source:
        return list(csv.DictReader(source, delimiter="\t"))


def exact(value):
    return mpf(repr(value)) if isinstance(value, float) else mpf(value)


def carrier_factor(carrier):
    if carrier == "district_heating":
        return mpf("0.7")
    published = {row["carrier"]: row["factor"] for row in table(NEUTRAL / "💡primary-energy-factors/🔣️.tsv")}
    return mpf(published[carrier])


def automation(grade):
    return mpf({row["class"]: row["factor"] for row in table(NEUTRAL / "🤖️automation/🔣️.tsv")}[grade])


def hours_of_use(profile, column):
    listed = {row["usageProfile"]: row for row in table(NEUTRAL / "🕰️profile-hours/🔣️.tsv")}
    return mpf(listed[profile][column]) if profile in listed else mpf({"lightingHoursA": 1800, "fanHoursA": 2000}[column])


def usable_share(ratio, exponent):
    """🔥️ Share of the smaller-is-better flow that counts: (1 - r^n) / (1 - r^(n+1)) with its limit n / (n+1)."""
    if ratio == 0:
        return mpf(1)
    if almosteq(ratio, 1, abs_eps=mpf(10) ** -30):
        return exponent / (exponent + 1)
    return expm1(exponent * log(ratio)) / expm1((exponent + 1) * log(ratio))


def air_streams(plant, required, leakage, recovery):
    """🌬️ (volume flow m3/h, share of the indoor-outdoor difference its supply air still lacks)."""
    return [(plant, 1 - recovery), (max(required - plant, mpf(0)), mpf(1)), (leakage, mpf(1))]


def air_conductance(streams):
    return mpf("0.34") * sum(flow * lacking for flow, lacking in streams)


def irradiance(element, month, horizontal):
    if element["tiltDeg"] == 0:
        return horizontal
    facade = VERTICAL.get(element["orientationDeg"] % 360) if element["tiltDeg"] == 90 else None
    if facade is None:
        raise SystemExit(f"no independent irradiance for {element['id']}")
    return horizontal * mpf(facade[month]) / HORIZONTAL[month]


def exposed(elements):
    return [e for e in elements if e["adjacency"] != "Heated"]


def residential_reference_u(element):
    """🏠️ Annex 1: walls, floors and slabs follow what they face, all other components their kind."""
    if element["kind"] in ("Wall", "Floor") or "Slab" in element["kind"] and element["adjacency"] == "Outdoor":
        return mpf(FLAT_U.get(element["adjacency"], "0.35"))
    return mpf(RESIDENTIAL_U.get(element["kind"], "0.35"))


def documented_surcharge(document):
    """🌉️ Category value plus the excess of each listed bridge and the whole of each unlisted one, before the category bounds it."""
    evidence = document.get("thermalBridgeCorrection")
    if evidence and evidence["coverageConfirmed"]:
        own = sum(exact(b["lengthM"]) * (exact(b["actualPsiWMk"]) if b["referencePsiWMk"] is None else max(exact(b["actualPsiWMk"]) - exact(b["referencePsiWMk"]), mpf(0))) for b in evidence["bridges"])
        return category_surcharge(evidence) + own / sum(exact(e["areaM2"]) for e in exposed(document["elements"]))
    return None


def bridge_surcharge(document):
    """🌉️ The recorded surcharge, or the documented one, which never undercuts its category: negative values offset other bridges only."""
    documented = documented_surcharge(document)
    return exact(document["deltaUWbWM2k"]) if documented is None else max(documented, category_surcharge(document["thermalBridgeCorrection"]))


def category_surcharge(evidence):
    return mpf({"A": "0.05", "B": "0.03"}[evidence["category"]])


def proven_surcharge(document):
    """🌉️ The surcharge that needs no more proof: 0.10, or the category value where complete evidence is recorded."""
    return max(bridge_surcharge(document), mpf("0.1")) if documented_surcharge(document) is None else bridge_surcharge(document)


def credited_efficiency(heat):
    """🔥️ A share passed on never exceeds 1, a burnt fuel yields at most its energy, and electricity at most ten times as much heat."""
    ceiling = 10 if heat["energyCarrier"] in ("electricity", "heat_pump_electric") else 1
    stages = [min(exact(heat["generationEfficiency"]), mpf(ceiling))] + [min(exact(heat[f"{stage}Efficiency"]), mpf(1)) for stage in ("distribution", "storage", "transfer")]
    return stages[0] * stages[1] * stages[2] * stages[3]


def zone_account(document, zone, elements, bridge_w_k, streams):
    """🧮️ Twelve months of one zone in kWh; signs follow the flow: losses leave the zone, gains enter it."""
    conductance = sum(exact(e["areaM2"]) * exact(e["uValueWM2k"]) * mpf(EXPOSURE[e["adjacency"]]) for e in elements) + bridge_w_k
    air = air_conductance(streams)
    total = conductance + air
    storage = exact(zone["cWirkWhM2k"]) if zone["thermalMassClass"] == "Custom" else mpf(STORAGE_WH_M2K[zone["thermalMassClass"]])
    exponent = 1 + storage * exact(zone["areaM2"]) / total / 16
    dwelling_gain = {"ResidentialUpToTwoDwellings": 45, "ResidentialMultifamily": 90}
    detailed_home = document["buildingCategory"] == "Residential" and document["method"] == "DetailedMonthly" and zone["usageProfile"] == "WFH"
    if detailed_home and document["dhw"]["dwellingCount"] > 0:
        people_w = mpf(45 if document["dhw"]["dwellingCount"] <= 2 else 90) / 24
        assert dwelling_gain.get(document["useClass"], people_w * 24) == people_w * 24, "use class and dwelling count disagree"
    else:
        people_w = exact(zone["internalGainsWM2"])
    rows = []
    for month, days in enumerate(DAYS):
        outside = exact(document["climate"]["thetaEC"][month])
        kilohours = mpf(24 * days) / 1000
        sun = kilohours * sum(
            irradiance(e, month, exact(document["climate"]["gHWM2"][month])) * exact(e["areaM2"]) * exact(e["transparentAreaRatio"] if e.get("transparentAreaRatio") is not None else 1) * exact(e["gValue"]) * exact(e["fc"])
            for e in elements if e["kind"] in GLAZED and e["adjacency"] != "Heated")
        gains = sun + kilohours * people_w * exact(zone["areaM2"])
        winter = max(exact(zone["thetaIHeatC"]) - outside, mpf(0)) * kilohours
        summer = (exact(zone["thetaICoolC"]) - outside) * kilohours
        loss = winter * total
        heating = max(loss - gains * usable_share(gains / loss, exponent), mpf(0)) if loss > 0 else mpf(0)
        if summer > 0:
            surplus = summer * total
            cooling = max(gains - surplus * (usable_share(surplus / gains, exponent) if gains > 0 else 0), mpf(0))
        else:
            cooling = gains - summer * total
        rows.append({"qT": winter * conductance, "qV": winter * air, "qI": kilohours * people_w * exact(zone["areaM2"]), "qS": sun, "eta": usable_share(gains / loss, exponent) if loss > 0 else mpf(0), "qH": heating, "qC": cooling})
    return rows


def building(document, reference=False):
    """🏠️ The recorded building, or its reference building with the same geometry, climate and use."""
    home = document["buildingCategory"] == "Residential"
    annex2 = {(row["kind"], row["adjacency"]): row for row in json.loads((NEUTRAL / "🏢annex-2-reference/🔣️.json").read_text(encoding="utf-8"))["rows"]}
    setpoint = {z["id"]: z["thetaIHeatC"] for z in document["zones"]}
    elements = [dict(e) for e in document["elements"]]
    if reference:
        for e in elements:
            if home:
                e["uValueWM2k"] = float(residential_reference_u(e))
                if e["kind"] in GLAZED:
                    e["gValue"], e["fc"] = 0.64 if e["kind"] == "RoofDome" else 0.6, 1.0
            elif e["adjacency"] != "Heated":
                row = annex2.get((e["kind"], e["adjacency"])) or annex2[("Wall", e["adjacency"])]
                cool = setpoint[e["zoneId"]] < 19
                e["uValueWM2k"] = row["transmittance"][cool]
                if row["solar"]:
                    e["gValue"] = row["solar"][cool]
    skin = sum(exact(e["areaM2"]) for e in exposed(elements))
    volume = sum(exact(z["volumeM3"]) for z in document["zones"])
    plant = document["ventilation"]
    accounts, light, fan_hours = [], mpf(0), mpf(0)
    for zone in document["zones"]:
        own = [e for e in elements if e["zoneId"] == zone["id"]]
        share = exact(zone["volumeM3"]) / volume
        leakage = mpf("0.2") * exact(document["heatedVolumeM3"]) * share
        required = mpf(AIR_CHANGE[zone["usageProfile"]]) * exact(zone["volumeM3"])
        if reference and home:
            bridge, streams = mpf("0.05") * skin * share, air_streams(mpf(0), exact(zone["volumeM3"]) / 2, leakage, mpf(0))
        else:
            bridge = sum(exact(e["areaM2"]) for e in exposed(own) if e["kind"] != "CurtainWall") * mpf("0.1" if zone["thetaIHeatC"] < 19 else "0.05") if reference else bridge_surcharge(document) * skin * share
            streams = air_streams(max(exact(plant["airflowM3H"]), mpf(0)) * share, required, leakage, exact(plant["heatRecoveryEta"]))
        accounts.append((zone["id"], zone_account(document, zone, own, bridge, streams)))
        light += exact(zone["lightingPowerWM2"]) * exact(zone["areaM2"]) * hours_of_use(zone["usageProfile"], "lightingHoursA") / 1000
        schedule = FAN_DAYS.get((zone["usageProfile"], zone.get("fanSchedule")))
        fan_hours += share * (mpf(schedule[0] * schedule[1]) if schedule else hours_of_use(zone["usageProfile"], "fanHoursA"))
    grade = automation("C" if reference and home else document["automationClass"])
    heat = document["heating"]
    delivered = mpf("0.95") ** 3 * mpf("0.98") if reference else credited_efficiency(heat)
    water = document["dhw"]
    floor = exact(document["netFloorAreaM2"])
    tapped = floor * max(mpf("16.5") - floor / water["dwellingCount"] / 20, mpf("8.5")) if home else sum(z["occupants"] for z in document["zones"]) * max(exact(water["specificDemandKwhPersonA"]), mpf(0))
    chiller = None if reference and home else document["cooling"]["plant"]
    heat_carrier, water_carrier = "natural_gas" if reference else heat["energyCarrier"], "natural_gas" if reference and home else water["energyCarrier"]
    standing = sum(max(exact(water[loss]), mpf(0)) for loss in ("storageLossKwhA", "distributionLossKwhA"))
    services = [
        (heat_carrier, [sum(a[m]["qH"] for _, a in accounts) * grade / delivered for m in range(12)]),
        (water_carrier, by_day((tapped + standing) * grade / (delivered if water_carrier == heat_carrier else min(delivered, mpf(1))))),
        ("electricity", by_day(max(exact(plant["fanPowerW"]), mpf(0)) * fan_hours / 1000 + (0 if home else light * max(exact(document["lighting"]["controlFactor"]), mpf(0)) * grade))),
    ]
    if chiller:
        services.append((chiller["energyCarrier"], [sum(a[m]["qC"] for _, a in accounts) * grade / exact(chiller["eer"]) for m in range(12)]))
    wanted = [sum(use[m] for carrier, use in services if carrier == "electricity") for m in range(12)]
    credit = mpf(0) if reference else sum(min(made, used) for made, used in zip(sunlight_power(document), wanted))
    return {
        "zones": accounts,
        "qH": sum(row["qH"] for _, a in accounts for row in a),
        "qC": sum(row["qC"] for _, a in accounts for row in a),
        "hTPrime": (sum(exact(e["areaM2"]) * exact(e["uValueWM2k"]) * mpf(EXPOSURE[e["adjacency"]]) for e in elements) / skin + (mpf("0.05") if reference else bridge_surcharge(document))) if home else None,
        "qP": sum(sum(use) * carrier_factor(carrier) for carrier, use in services) - credit * carrier_factor("electricity"),
    }


def by_day(annual):
    return [annual * days / 365 for days in DAYS]


def sunlight_power(document):
    record = document["renewables"]
    evidence = record.get("pvMonthly")
    if evidence:
        return [exact(value) * exact(evidence["meanPeakPowerKw"]) * exact(evidence["performanceFactor"]) for value in evidence["planeIrradiationKwhM2"]]
    return [exact(record["pvAreaM2"]) * exact(record["pvEfficiency"]) * exact(g) * 24 * days / 1000 for g, days in zip(document["climate"]["gHWM2"], DAYS)]


def annex3_means(document):
    """🏢️ Mean transmittance of each non-residential component row and setpoint; a slab without its 5 m edge split leaves its row undecided."""
    if document["buildingCategory"] == "Residential":
        return {}
    setpoint, rows = {z["id"]: float(z["thetaIHeatC"]) for z in document["zones"]}, {}
    for e in exposed(document["elements"]):
        warm = setpoint[e["zoneId"]]
        if warm >= 12 and e["kind"] != "GroundSlabInterior":
            rows.setdefault((ANNEX3_ROW.get(e["kind"], "1"), warm), []).append(e)
    means = {}
    for (row, warm), members in rows.items():
        if any(e["kind"] == "Floor" and e["adjacency"] == "Ground" for e in members):
            continue
        flow = sum(exact(e["areaM2"]) * exact(e["uValueWM2k"]) / (2 if e["adjacency"] in ("Ground", "Unheated") else 1) for e in members)
        means[f"din18599.geg.mean-u.{row}.{struct.pack('>d', warm).hex()}"] = (flow / sum(exact(e["areaM2"]) for e in members), mpf(ANNEX3[row][warm < 19]))
    return means


def surrounding(document):
    """📦️ The components that can close the heated volume; a detached building has no heated neighbour."""
    return [e for e in document["elements"] if document["attachment"] != "Detached" or e["adjacency"] != "Heated"]


def slab_misses_edge(document):
    """⭕️ Interior slab parts lie 5 m inside the outside edge: a set grown by 5 m has at least the area (sqrt(A) + 5 sqrt(pi))^2."""
    inner, edge = (sum(exact(e["areaM2"]) for e in document["elements"] if e["kind"] == kind and e["adjacency"] == "Ground") for kind in ("GroundSlabInterior", "GroundSlabPerimeter"))
    grown = (sqrt(inner) + 5 * sqrt(pi)) ** 2 - inner if document["attachment"] == "Detached" else mpf(0)
    return inner > 0 and (edge <= 0 or edge < grown)


def ordinary_use(zone):
    """🌡️ Dwellings, offices and classrooms are heated to at least 19 C unless another occupancy profile is recorded."""
    return zone.get("occupancyProfile") in ORDINARY_USE


def envelope_doubts(document):
    """🚧️ Why a value within an envelope limit proves nothing yet."""
    kinds, doubts = surrounding(document), []
    above = [e for e in kinds if "Roof" in e["kind"] or e["kind"] in ("Wall", "Floor") and e["adjacency"] == "UnheatedAttic" or (e["kind"], e["adjacency"]) == ("Floor", "Heated")]
    below = [e for e in kinds if "Slab" in e["kind"] or e["kind"] == "Floor" and e["adjacency"] != "UnheatedAttic"]
    beside = [e for e in kinds if e["kind"] in ("Wall", "CurtainWall", "Window", "GlazedDoor")]
    if not (above and below and beside):
        doubts.append("part missing")
    if sum(exact(e["areaM2"]) for e in kinds) < cbrt(36 * pi) * cbrt(max(exact(document["heatedVolumeM3"]), 2 * exact(document["netFloorAreaM2"]))) ** 2:
        doubts.append("too small for the volume")
    used = {e["zoneId"] for e in document["elements"]}
    if any(z["thetaIHeatC"] >= 12 and z["id"] not in used for z in document["zones"]):
        doubts.append("zone without components")
    home = document["buildingCategory"] == "Residential"
    dwelling = sum(exact(z["areaM2"]) for z in document["zones"] if z["usageProfile"] == "WFH" and (home or z.get("occupancyProfile") is None))
    other = sum(exact(z["areaM2"]) for z in document["zones"]) - dwelling
    if home and other > dwelling or not home and dwelling > other:
        doubts.append("category against use")
    return doubts


def annex3_verdicts(document):
    """🏢️ Check id to the verdict of each Annex 3 mean; a doubt or a lossless component opens a pass, an existing building opens a failure."""
    setpoint, verdicts = {z["id"]: z for z in document["zones"]}, {}
    for check, (mean, limit) in annex3_means(document).items():
        row, warm = check.split(".")[3], struct.unpack(">d", bytes.fromhex(check.rsplit(".", 1)[1]))[0]
        members = [e for e in exposed(document["elements"]) if ANNEX3_ROW.get(e["kind"], "1") == row and float(setpoint[e["zoneId"]]["thetaIHeatC"]) == warm]
        relaxed = warm < 19 and mean > mpf(ANNEX3[row][0]) and any(ordinary_use(setpoint[e["zoneId"]]) for e in members)
        doubtful = relaxed or envelope_doubts(document) or row == "1" and slab_misses_edge(document) or any(e["uValueWM2k"] == 0 for e in members)
        verdicts[check] = ("open" if document["constructionState"] == "ExistingBuilding" else "fail") if mean > limit else "open" if doubtful else "pass"
    return verdicts


def envelope_basis_open(document):
    """🏗️ Whether the row on the envelope classification stays open although Annex 3 groups exist: components of a zone below 12 C dropped out against its use, or a slab lacks its edge."""
    cold = {z["id"] for z in document["zones"] if z["thetaIHeatC"] < 12 and ordinary_use(z)}
    return document["buildingCategory"] != "Residential" and (slab_misses_edge(document) or any(e["zoneId"] in cold for e in exposed(document["elements"])))


def governing_share(document):
    """⚖️ The recorded factor governs an existing building; in a new building it may only tighten the statutory share."""
    recorded = exact(document["gegQpFactor"])
    return recorded if document["constructionState"] == "ExistingBuilding" else min(recorded, STATUTORY_SHARE)


def expectations(document):
    """⚖️ Check id to (computed, limit) in the SI units of the report."""
    actual, reference = building(document), building(document, reference=True)
    expected = {
        "din18599.geg.qp": (actual["qP"] * KWH, governing_share(document) * reference["qP"] * KWH),
    }
    if actual["hTPrime"] is not None:
        expected["din18599.geg.ht-prime"] = (actual["hTPrime"], reference["hTPrime"])
    return expected | annex3_means(document)


def transmission_basis(document):
    """🌡️ Whether H′T decides: `open` where Annex 1 names no reference value where another temperature factor between 0 and 1 of one component would turn the verdict, or where a doubt about the envelope withholds a pass."""
    outside = exposed(document["elements"])
    if any(e["kind"] == "CurtainWall" for e in outside):
        return "open"
    skin, inner = sum(exact(e["areaM2"]) for e in outside), [e["id"] for e in outside if e["adjacency"] != "Outdoor"]
    reference = {e["id"]: residential_reference_u(e) for e in outside}
    excess = {e["id"]: exact(e["areaM2"]) * (exact(e["uValueWM2k"]) - reference[e["id"]]) for e in outside}
    value, limit = expectations(document)["din18599.geg.ht-prime"]
    recorded = bridge_surcharge(document)
    surcharge = proven_surcharge(document) if value <= limit else recorded
    fixed = (surcharge - mpf("0.05")) * skin + sum(amount for name, amount in excess.items() if name not in inner)
    farthest = (fixed + sum(excess[name] for name in inner if (excess[name] > 0) == (value <= limit))) / skin
    documented = documented_surcharge(document)
    if value > limit and documented is not None and value - recorded + documented <= limit:
        return "open"
    if value <= limit and envelope_doubts(document):
        return "open"
    return "pass" if value <= limit and farthest <= mpf("1e-9") else "fail" if value > limit and farthest > mpf("1e-9") else "open"


@functools.lru_cache(maxsize=None)
def registry():
    source = SUBSET.parents[5] / "⚖️compliance/📜️annex-and-tables/🔖️ndp/🔣️.json"
    return {row["id"]: row for row in json.loads(source.read_text(encoding="utf-8"))["entries"] if row["id"].startswith(("ndp.din18599.gmodg.", "ndp.din18599.f-x."))}


def supported(verdict):
    """🔖️ The status a verdict may show: a pass waits until the registry holds every statutory number as verified."""
    statutory = [row["status"] for name, row in registry().items() if name.startswith("ndp.din18599.gmodg.")]
    return "unverifiedBasis" if verdict == "open" or verdict == "pass" and set(statutory) != {"verified"} else verdict


def own_comparisons(document):
    """🧭️ Check id to (value, this model's own comparison value or its reference building); no source for a limit is recorded, so they inform and never decide."""
    own = json.loads((CASES / "🧭️own-comparison-values/🔣️.json").read_text(encoding="utf-8"))
    actual, reference, heat, water, allowance = building(document), building(document, reference=True), document["heating"], document["dhw"], own["hotWater"]
    pairs = {f"din18599.4.lighting-power.{z['id']}": (exact(z["lightingPowerWM2"]), mpf(own["lightingPowerWM2"][z["usageProfile"]])) for z in document["zones"]}
    pairs["din18599.5.heating-efficiency"] = (credited_efficiency(heat), exact(own["heatingSystemEfficiency"]))
    pairs["din18599.2.heating-demand"] = (actual["qH"] * KWH, reference["qH"] * KWH)
    if document["buildingCategory"] == "Residential":
        floor = exact(document["netFloorAreaM2"])
        tapped = floor * max(mpf("16.5") - floor / water["dwellingCount"] / 20, mpf("8.5"))
        losses = [exact(water["storageLossKwhA"]), exact(water["distributionLossKwhA"])]
        assumed = [max(exact(allowance["storageOfUseful"]) * tapped, allowance["storageFloorKwhA"]), max(exact(allowance["distributionOfUseful"]) * tapped, allowance["distributionFloorKwhA"])]
        pairs["din18599.8.dhw"] = ((tapped + sum(losses)) * KWH, (tapped + sum(assumed)) * KWH)
    if document["cooling"]["plant"]:
        pairs["din18599.7.cooling"] = (actual["qC"] * KWH, actual["qH"] * exact(own["coolingToHeatingRatio"]) * KWH)
    return pairs


def unsettled(document):
    """🌫️ Whether the balance rests on an entry it had to replace, or on glazing whose transparent share is not recorded."""
    heat, plant = document["heating"], document["cooling"]["plant"]
    delivered = exact(heat["generationEfficiency"]) * exact(heat["distributionEfficiency"]) * exact(heat["storageEfficiency"]) * exact(heat["transferEfficiency"])
    water, air = document["dhw"], document["ventilation"]
    if delivered != credited_efficiency(heat) or min(water["specificDemandKwhPersonA"], water["storageLossKwhA"], water["distributionLossKwhA"], air["airflowM3H"], air["fanPowerW"], document["lighting"]["controlFactor"]) < 0:
        return True
    return (
        not 0 <= document["ventilation"]["heatRecoveryEta"] <= 1
        or delivered < mpf("0.05")
        or bool(plant) and plant["eer"] < 0.5
        or document["deltaUWbWM2k"] < 0
        or min(document["climate"]["gHWM2"]) < 0
        or any(min(e["areaM2"], e["uValueWM2k"]) < 0 for e in document["elements"])
        or any(z["thermalMassClass"] == "Custom" and z["cWirkWhM2k"] <= 0 for z in document["zones"])
        or any(e["kind"] in GLAZED and e["areaM2"] > 0 and (e.get("transparentAreaRatio") is None or not 0 <= e["transparentAreaRatio"] <= 1) for e in document["elements"])
    )


def open_comparisons(document):
    """🫥️ The own comparisons whose value is only an estimate: the row stays open and shows nothing in the place of a limit."""
    unsure, zeros = unsettled(document), open_zeros(document)
    heating = unsure or any(path.endswith(".uValueWM2k") for path in zeros)
    return {check for check, is_open in (("din18599.2.heating-demand", heating), ("din18599.7.cooling", unsure or bool(zeros))) if is_open}


@functools.lru_cache(maxsize=None)
def stated_zero_rules():
    source = SUBSET.parents[5] / "⚖️compliance/0️⃣️stated-zeros/🐍️.py"
    spec = importlib.util.spec_from_file_location("stated_zeros", source)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def possible_zero_paths(document):
    """0️⃣ The entries whose 0 can be meant; persons, their hot-water demand and lighting power count outside of homes only."""
    home = document["buildingCategory"] == "Residential"
    paths = [("dhw.storageLossKwhA", True), ("dhw.distributionLossKwhA", True), ("dhw.specificDemandKwhPersonA", not home), ("zones[].occupants", not home), ("zones[].lightingPowerWM2", not home)]
    return [{"template": path, "member": None, "used": used} for path, used in paths]


def open_zeros(document):
    """🕳️ The favourable entries of 0 that nobody stated with a reason."""
    statements = document.get("statedZeros") or []
    return [path for path in favourable_zeros(document) if stated_zero_rules().basis(statements, possible_zero_paths(document), path, document)["basis"] != "stated"]


def contradicted_statements(document):
    return [f"din18599.1.statedZero.{index + 1}" for index, _ in stated_zero_rules().faults(document.get("statedZeros") or [], possible_zero_paths(document), document)]


def zero_verdicts(document):
    """🚦️ Check id to (status, utilisation) of the row of the zeros, of the contradicted statements and of the primary energy, which this model never decides."""
    still_open, (demand, limit) = open_zeros(document), expectations(document)["din18599.geg.qp"]
    verdicts = {check: ("fail", 1.0) for check in contradicted_statements(document)}
    if favourable_zeros(document):
        verdicts["din18599.2.zero-entries"] = ("unverifiedBasis" if still_open else "info", 0.0)
    verdicts["din18599.geg.qp"] = ("unverifiedBasis", float(demand / limit))
    return verdicts


def favourable_zeros(document):
    """🕳️ Paths of the entries of 0 that take a loss or a demand out of the balance: a component without loss, glazing without sun in a cooled building, heat recovery without a fan, and hot water or lighting that costs nothing."""
    home, water, air, paths = document["buildingCategory"] == "Residential", document["dhw"], document["ventilation"], []
    paths += [f"elements[id={e['id']}].uValueWM2k" for e in exposed(document["elements"]) if e["areaM2"] > 0 and e["uValueWM2k"] == 0]
    if document["cooling"]["plant"]:
        paths += [f"elements[id={e['id']}].{field}" for e in document["elements"] if e["kind"] in GLAZED and e["areaM2"] > 0 for field in ("gValue", "fc", "transparentAreaRatio") if e.get(field) == 0]
    if air["airflowM3H"] > 0 and air["heatRecoveryEta"] > 0 and air["fanPowerW"] == 0:
        paths.append("ventilation.fanPowerW")
    people = sum(z["occupants"] for z in document["zones"])
    if home or water["specificDemandKwhPersonA"] * people:
        paths += [f"dhw.{field}" for field in ("storageLossKwhA", "distributionLossKwhA") if water[field] == 0]
    else:
        paths += ["dhw.specificDemandKwhPersonA"] if water["specificDemandKwhPersonA"] == 0 else [f"zones[id={z['id']}].occupants" for z in document["zones"]]
    if not home:
        paths += [f"zones[id={z['id']}].lightingPowerWM2" for z in document["zones"] if z["lightingPowerWM2"] == 0]
        paths += ["lighting.controlFactor"] if document["lighting"]["controlFactor"] == 0 else []
    return paths


def compare(document, report):
    rows = {row["id"]: row for row in report["checks"]}
    mismatches = []
    still_open = open_comparisons(document)
    own = {check: (value, mpf(0) if check in still_open else comparison) for check, (value, comparison) in own_comparisons(document).items()}
    expected = expectations(document) | own
    for check in own:
        found = rows.get(check, {})
        if str(found.get("status", "")).lower() != ("unverifiedbasis" if check in still_open else "info") or found.get("remedies"):
            mismatches.append([check, "verdict", "open without remedies" if check in still_open else "information without remedies", found.get("status")])
    if document["constructionState"] == "ExistingBuilding":
        mismatches += [[check, "verdict", "no failure by a limit for new buildings", "Fail"] for check, row in rows.items() if check.startswith(("din18599.geg.ht-prime", "din18599.geg.mean-u.")) and str(row["status"]).lower() == "fail"]
    zeros, row = open_zeros(document), rows.get("din18599.2.zero-entries", {})
    named = [remedy["target"]["path"] for remedy in row.get("remedies", [])]
    if favourable_zeros(document) and str(row.get("status", "")).lower() != ("unverifiedbasis" if zeros else "info"):
        mismatches.append(["din18599.2.zero-entries", "verdict", "open" if zeros else "information", row.get("status")])
    contradicted = sorted(check for check, row in rows.items() if check.startswith("din18599.1.statedZero.") and str(row["status"]).lower() == "fail")
    if contradicted != sorted(contradicted_statements(document)):
        mismatches.append(["din18599.1.statedZero", "rows", contradicted_statements(document), contradicted])
    if sorted(named) != sorted(zeros):
        mismatches.append(["din18599.2.zero-entries", "paths", zeros, named])
    if str(rows["din18599.geg.qp"]["status"]).lower() != "unverifiedbasis":
        mismatches.append(["din18599.geg.qp", "verdict", "a comparison with this model's reference plant stays open", rows["din18599.geg.qp"]["status"]])
    if "din18599.geg.ht-prime" in expected:
        basis = transmission_basis(document)
        turned = basis == "pass" and any(path.endswith("uValueWM2k") for path in zeros) or basis == "fail" and document["constructionState"] == "ExistingBuilding"
        wanted, found = "unverifiedBasis" if turned else supported(basis), str(rows["din18599.geg.ht-prime"]["status"])
        if found.lower() != wanted.lower():
            mismatches.append(["din18599.geg.ht-prime", "verdict", wanted, found])
    for check, verdict in annex3_verdicts(document).items():
        if str(rows[check]["status"]).lower() != supported(verdict).lower():
            mismatches.append([check, "verdict", supported(verdict), rows[check]["status"]])
    if envelope_basis_open(document) and str(rows.get("din18599.geg.mean-u.basis", {}).get("status", "")).lower() != "unverifiedbasis":
        mismatches.append(["din18599.geg.mean-u.basis", "verdict", "open", rows.get("din18599.geg.mean-u.basis")])
    for check in [name for name in rows if name in ("din18599.1.heated-volume", "din18599.1.net-floor-area", "din18599.1.climate-composition", "din18599.10.residential-internal-gains") or name.startswith("din18599.1.element-zone.")]:
        if str(rows[check]["status"]).lower() == "pass":
            mismatches.append([check, "verdict", "entries that agree inform, they satisfy no requirement", "pass"])
    for check, pair in expected.items():
        for role, value in zip(("computed", "limit"), pair):
            found = rows[check][role]["value"] if check in rows else None
            if found is None or abs(mpf(found) - value) > abs(value) * mpf("1e-9"):
                mismatches.append([check, role, float(value), found])
    return {"ok": not mismatches, "compared": 2 * len(expected), "mismatches": mismatches}


def example_document(text):
    """📄️ The fields of an example file that decide the envelope and primary energy limits, read without the Rust reader."""
    camel = lambda word: re.sub(r"-(\w)", lambda m: m[1].upper(), word)
    pascal = lambda word: camel("-" + word)
    def value(raw):
        if raw == "_":
            return None
        parts = [float(part) if re.fullmatch(r"-?\d+(\.\d+)?", part) else part for part in raw.split(",")]
        return parts if len(parts) > 1 else parts[0]
    lines = text.splitlines()
    document = {"cooling": {"plant": None}}
    group = document
    for token in shlex.split(lines[1]):
        *path, raw = token.split("=")
        for name in path[:-1]:
            if name == "plant":
                group["plant"] = group = {}
            elif name != "target":
                group = document.setdefault(camel(name), {})
        if path[-1] == "cooling":
            continue
        group[camel(path[-1])] = value(raw)
    for line in lines[2:]:
        opened = re.match(r"([\w-]+) \[(.*)\] \{", line)
        if opened:
            columns, rows = [camel(cell.split(":")[0]) for cell in opened[2].split()], document.setdefault(camel(opened[1]), [])
        elif line.strip() not in ("", "}"):
            rows.append(dict(zip(columns, map(value, shlex.split(line)))))
    for owner, fields in [(document, ("buildingCategory", "attachment", "useClass", "method", "automationClass", "constructionState"))] + [(row, ("usageProfile", "thermalMassClass")) for row in document["zones"]] + [(row, ("kind", "adjacency")) for row in document["elements"]]:
        for field in fields:
            owner[field] = pascal(owner[field])
    for zone in document["zones"]:
        zone["usageProfile"] = {"Wfh": "WFH"}.get(zone["usageProfile"], zone["usageProfile"])
        zone["fanSchedule"] = zone["fanSchedule"] and camel(zone["fanSchedule"])
        zone["occupancyProfile"] = zone.get("occupancyProfile") and camel(zone["occupancyProfile"])
    return document


def example_promises():
    """🏷️ An example that names itself compliant exceeds no limit; one that names itself non-compliant exceeds at least one."""
    kept = 0
    for asset in sorted((SUBSET / "🖼️assets").glob("*/🗣️.dsl.semio")):
        label = re.search(r'native\("([^"]+)"', (SUBSET / "📚️examples" / asset.parent.name / "🦀️.rs").read_text(encoding="utf-8"))[1].lower()
        if "compliant" not in label:
            continue
        exceeded = [check for check, (computed, limit) in expectations(example_document(asset.read_text(encoding="utf-8"))).items() if computed > limit]
        assert bool(exceeded) == ("non-compliant" in label), (asset.parent.name, exceeded)
        kept += 1
    assert kept >= 2, kept


def edited_example(case):
    """✏️ An example with the edits of a case: components left out or added, and fields set by component kind, by id or on a record of the document."""
    asset = next(path for path in (SUBSET / "🖼️assets").glob("*/🗣️.dsl.semio") if path.parent.name.endswith("\ufe0f" + case["example"]))
    document = example_document(asset.read_text(encoding="utf-8"))
    document["elements"] = [e for e in document["elements"] if e["id"] not in case.get("without", [])]
    for addition in case.get("add", []):
        document["elements"].append(next(e for e in document["elements"] if e["id"] == addition["like"]) | addition["fields"])
    for kind, fields in case.get("kinds", {}).items():
        [e.update(fields) for e in document["elements"] if e["kind"] == kind]
    for collection in ("elements", "zones"):
        for name, fields in case.get(collection, {}).items():
            next(row for row in document[collection] if row["id"] == name).update(fields)
    for name, value in case.get("document", {}).items():
        document[name] = {**document[name], **value} if isinstance(document.get(name), dict) else value
    return document


def unsafe_entries():
    """🚧️ The committed cases of entries that once made a building look better: envelope rows with value, limit and verdict, and energies."""
    cases = json.loads((CASES / "🚧️unsafe-entries.json").read_text(encoding="utf-8"))
    for case in cases["envelope"]:
        document = edited_example(case)
        verdicts = annex3_verdicts(document) or {"din18599.geg.ht-prime": transmission_basis(document)}
        [check] = [name for name in verdicts if name.startswith(case["check"])]
        yield case, dict(zip(("value", "limit"), map(float, expectations(document)[check]))) | {"verdict": verdicts[check]} | ({"basisOpen": envelope_basis_open(document)} if "basisOpen" in case["expected"] else {})
    for case in cases["energy"]:
        balance = building(edited_example(case))
        yield case, {"qHKwh": float(balance["qH"]), "qPKwh": float(balance["qP"])}


def web_edit(path, value):
    """🌍️ The numbers and verdicts a visitor sees after one edit of the example `demo`."""
    document = example_document((SUBSET / "🖼️assets/🎬️demo/🗣️.dsl.semio").read_text(encoding="utf-8"))
    if path == "heating.energyCarrier":
        document["heating"]["energyCarrier"] = value
    elif path:
        collection, name, field = re.fullmatch(r"(\w+)\[id=([\w-]+)\]\.(\w+)", path).groups()
        next(row for row in document[collection] if row["id"] == name)[field] = float(value)
    result, limits = building(document), expectations(document)
    (loss, loss_limit), (energy, energy_limit) = limits["din18599.geg.ht-prime"], limits["din18599.geg.qp"]
    zones, floor = sum(exact(zone["areaM2"]) for zone in document["zones"]), exact(document["netFloorAreaM2"])
    status = supported(transmission_basis(document))
    return {
        "ht_prime": f"{float(loss):.3f}", "ht_limit": f"{float(loss_limit):.3f}", "ht_status": status[0].upper() + status[1:],
        "qp_kwh": f"{float(energy / KWH):.0f}", "qp_limit_kwh": f"{float(energy_limit / KWH):.0f}", "qp_status": "UnverifiedBasis",
        "qh_kwh": f"{float(result['qH']):.0f}", "qc_kwh": f"{float(result['qC']):.0f}",
        "floor_status": "Fail" if zones > floor else "UnverifiedBasis" if zones < floor else "Info",
        "floor_m2": f"{float(zones):.1f}", "floor_limit_m2": f"{float(floor) if zones > floor else 0:.1f}",
    }


def self_check():
    for row in table(CASES / "🌬️ventilation-shares.tsv"):
        value = air_conductance(air_streams(*(mpf(row[key]) for key in ("plant_m3_h", "required_m3_h", "infiltration_m3_h", "recovery"))))
        assert almosteq(value, mpf(row["hv_w_k"])), row["case"]
    for row in table(CASES / "residential-reference-ventilation.tsv"):
        value = air_conductance(air_streams(mpf(0), mpf(row["net_m3"]) / 2, mpf(row["gross_m3"]) / 5, mpf(0)))
        assert almosteq(value, mpf(row["reference_hv_w_k"])), row["case"]
    for row in table(CASES / "☀️pv-yield.tsv"):
        name, *inputs, expected = row.values()
        inputs = [mpf(value) for value in inputs]
        product = inputs[0] * inputs[1] * inputs[2]
        valid = all(isfinite(value) and value >= 0 for value in inputs) and product <= mpf("1.7976931348623157e308")
        assert (float(product) == float(expected)) if expected != "invalid" else not valid, name
    poor = example_document((SUBSET / "🖼️assets/❌️noncompliant-detached/🗣️.dsl.semio").read_text(encoding="utf-8"))
    for row in table(CASES / "🏚️existing-building.tsv"):
        limits = expectations(poor | {"constructionState": row["construction_state"], "gegQpFactor": float(row["qp_factor"])})
        existing = row["construction_state"] == "ExistingBuilding"
        exceeds = {check: computed > limit for check, (computed, limit) in limits.items()}
        assert (row["qp_exceeds"] == "true") == exceeds["din18599.geg.qp"], row
        assert row["ht_verdict"] == ("Pass" if not exceeds["din18599.geg.ht-prime"] else "UnverifiedBasis" if existing else "Fail"), row
    for row in table(CASES / "🌍️web-edits.tsv"):
        found = web_edit(row["path"], row["value"])
        assert found == {name: row[name] for name in found}, (row, found)
    for case, found in unsafe_entries():
        assert found.keys() == case["expected"].keys() and all(found[key] == value if isinstance(value, (str, bool)) else almosteq(mpf(found[key]), mpf(value), rel_eps=mpf("1e-9")) for key, value in case["expected"].items()), (case["name"], found)
    listed = {row["id"]: mpf(row["value"]) for row in table(CASES / "🏛️statutory-limits.tsv")}
    own = {"section15.primary-energy-factor": STATUTORY_SHARE, "section16.ratio": "1", "annex1.delta-u-wb": "0.05", "annex1.u.wall-outdoor": FLAT_U["Outdoor"], "annex1.u.ground-unheated": "0.35", "annex1.u.door": RESIDENTIAL_U["Door"], "annex3.weight": "0.5"}
    own |= {f"annex1.u.{name}": RESIDENTIAL_U[kind] for name, kind in (("roof", "Roof"), ("window", "Window"), ("roof-glazing", "RoofGlazing"), ("roof-dome", "RoofDome"))}
    own |= {f"annex3.{name}.{level}": ANNEX3[number][cool] for number, name in (("1", "opaque"), ("2", "transparent"), ("3", "curtain-wall"), ("4", "roof-glazing")) for cool, level in enumerate(("normal", "reduced"))}
    assert listed == {f"ndp.din18599.gmodg.{name}": mpf(value) for name, value in own.items()}
    assert listed == {name: mpf(str(row["naDe"])) for name, row in registry().items() if name.startswith("ndp.din18599.gmodg.")}
    assert {name.rsplit(".", 1)[1]: mpf(str(row["naDe"])) for name, row in registry().items() if ".f-x." in name} == {"ground": mpf(EXPOSURE["Ground"]), "unheated": mpf(EXPOSURE["Unheated"]), "attic": mpf(EXPOSURE["UnheatedAttic"])}
    peak = {("mono", False): "0.135", ("mono", True): "0.182", ("poly", False): "0.125", ("poly", True): "0.166"}
    for row in table(CASES / "☀️pv-peak.tsv"):
        name, area, cell, year, expected = row.values()
        area = mpf(area)
        valid = isfinite(area) and area > 0 and int(year) > 0
        assert valid == (expected != "invalid"), name
        assert not valid or almosteq(area * mpf(peak[cell, int(year) >= 2017]) * mpf("0.9"), mpf(expected)), name


def main(argv):
    if len(argv) == 3 and argv[1] == "--transmission":
        document = json.loads(Path(argv[2]).read_text(encoding="utf-8"))
        value, limit = expectations(document)["din18599.geg.ht-prime"]
        print(json.dumps({"din18599.geg.ht-prime": (supported(transmission_basis(document)), float(value / limit))}))
        return 0
    if len(argv) == 3 and argv[1] == "--zeros":
        print(json.dumps(zero_verdicts(json.loads(Path(argv[2]).read_text(encoding="utf-8")))))
        return 0
    if len(argv) == 1:
        self_check()
        example_promises()
        print("oracle_self_checks_ok")
        return 0
    document = json.loads(Path(argv[1]).read_text(encoding="utf-8"))
    if len(argv) == 2:
        print(json.dumps({check: [float(value) for value in pair] for check, pair in expectations(document).items()}))
        return 0
    result = compare(document, json.loads(Path(argv[2]).read_text(encoding="utf-8")))
    print(json.dumps(result))
    return 0 if result["ok"] else 1


if __name__ == "__main__":
    raise SystemExit(main(sys.argv))
