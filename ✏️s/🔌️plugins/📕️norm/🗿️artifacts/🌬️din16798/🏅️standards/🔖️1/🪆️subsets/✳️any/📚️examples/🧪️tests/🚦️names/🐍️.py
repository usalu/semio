"""Independent oracle of the example names: recomputes every judged row of each DSL example from its text and fails when a document breaks the promise of its name."""
import importlib.util
import json
import math
import pathlib
import re
import sys

ANY = pathlib.Path(__file__).resolve().parents[3]
CASES = ANY / "🧬️schema/💡️inferences/⚖️checks/🔀️comfort-choice/cases.json"
SUMMER_MAX = {"I": 25.5, "II": 26.0, "III": 27.0, "IV": 28.0}
OFFICE_WINTER_MIN = {"I": 21.0, "II": 20.0, "III": 19.0, "IV": 18.0}
LIVING_WINTER_MIN = {"I": 21.0, "II": 20.0, "III": 18.0, "IV": 16.0}
PMV = {"I": 0.2, "II": 0.5, "III": 0.7, "IV": 1.0}
PPD = {"I": 6.0, "II": 10.0, "III": 15.0, "IV": 25.0}
NOISE = {"I": 30.0, "II": 35.0, "III": 40.0}
BEDROOM_NOISE = {"en": {"I": 25.0, "II": 30.0, "III": 35.0}, "de": {"I": 27.0, "II": 30.0, "III": 30.0}}
DRAUGHT = {"en": {"I": 10.0, "II": 20.0, "III": 30.0}, "de": {"I": 10.0, "II": 15.0, "III": 30.0}}
LEAKAGE = {"A": 0.027, "B": 0.009, "C": 0.003, "D": 0.001}
DUCT_CLASS = {"A": 5, "B": 4, "C": 3, "D": 2}
FILTER_CLASSES = ("ePM10_50", "ePM2_5_65", "ePM1_55", "ePM1_80", "ePM1_80_G")
MISSING = ANY / "🧬️schema/💡️inferences/⚖️checks/🕳️missing-inputs/cases.json"
VOTE = ("air-speed-m-s", "rh-percent", "metabolic-rate-met")
CLIMATE = {
    **{f"din16798-1.{key}.summer.": ("t-op-summer-c", "clothing-clo", *VOTE) for key in ("pmv", "ppd")},
    **{f"din16798-1.{key}.winter.": VOTE for key in ("pmv", "ppd")},
    "din16798-1.top.summer.": ("t-op-summer-c",), "din16798-1.draught.": ("air-speed-m-s",), "din16798-1.rh.": ("rh-percent",), "din16798-1.noise.": ("noise-db",),
}
FAN = {"din16798-3.sfp.": ("sfp-w-m3-s",), "din16798-5-1.fan-flow.": ("fan-q-v-m3-s",), "din16798-3.duct.": ("duct-leakage-m3-s-m2",)}
RECORDED = ("din16798.zone.ventSystem.", "din16798-3.capacity.", "din16798-3.humid.")
REGISTRY = {row["id"].removeprefix("ndp.en16798-"): row for row in json.loads((ANY.parents[5] / "⚖️compliance/📜️annex-and-tables/🔖️ndp/🔣️.json").read_text(encoding="utf-8"))["entries"] if row["id"].startswith("ndp.en16798-")}


def module(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    loaded = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(loaded)
    return loaded


RATES = module("rates", ANY / "🧬️schema/🧪️tests/⚖️compliance/🐍️.py")
COMFORT = module("comfort", ANY / "🧪️tests/🌡️indoor-comfort/🐍️.py")


def confirmed(ids, annex):
    """Whether every cited row is read in print for the annex."""
    side = "naDe" if annex == "de" else "en"
    return all(REGISTRY[one].get("annexStatus", {}).get(side, REGISTRY[one])["status"] == "verified" for one in ids)


def values(*ids):
    return tuple(REGISTRY[one]["recommended"] if REGISTRY[one]["recommended"] is not None else REGISTRY[one]["naDe"] for one in ids)


def tables_agree():
    """This oracle keeps its own tables; each must hold the number of the registry row the program reads."""
    held = {}
    for roman in PMV:
        key = f"category-{roman.lower()}"
        held.update({f"1.pmv.{key}": PMV[roman], f"1.ppd.{key}": PPD[roman], f"1.co2.{key}": RATES.co2_limit_above(roman, "en")})
        for room, winter in (("office", OFFICE_WINTER_MIN), ("dwelling", LIVING_WINTER_MIN)):
            held.update({f"1.top.{room}.{key}.winter-min": winter[roman], f"1.top.{room}.{key}.summer-max": SUMMER_MAX[roman]})
        held[f"1.outdoor-air.person.{key}"] = RATES.required_outdoor_air_m3_h(1, 0, roman, "low") / 3.6
        for pollution in ("very_low", "low", "non_low"):
            held[f"1.outdoor-air.area.{key}.{pollution.replace('_', '-')}"] = RATES.required_outdoor_air_m3_h(0, 1, roman, pollution) / 3.6
        flow = lambda usage, method, people, area: RATES.design_flow({"comfortCategory": roman, "usageType": usage, "occupants": people, "floorAreaM2": area, "pollutionClass": "low", "ventMethod": method}, "en", 1.0) / 3.6
        held.update({f"1.outdoor-air.office.{key}.person": flow("office", "method_3", 1, 0), f"1.outdoor-air.office.{key}.area": flow("office", "method_3", 0, 1)})
        assert REGISTRY[f"1.co2.{key}"]["naDe"] == RATES.co2_limit_above(roman, "de"), key
        if roman in NOISE:
            held.update({f"1.noise.{room}.{key}": NOISE[roman] for room in ("office", "dwelling")})
            held.update({f"1.draught.{key}": DRAUGHT["en"][roman], f"1.outdoor-air.dwelling.{key}.person-with-area": flow("residential", "method_1", 1, 0), f"1.outdoor-air.dwelling.{key}.area": flow("residential", "method_1", 0, 1), f"1.outdoor-air.dwelling.{key}.person-only": flow("residential", "method_3", 1, 0)})
            assert REGISTRY[f"1.draught.{key}"]["naDe"] == DRAUGHT["de"][roman], key
            assert values(f"1.noise.bedroom.{key}") == (BEDROOM_NOISE["en"][roman],) and REGISTRY[f"1.noise.bedroom.{key}"]["naDe"] == BEDROOM_NOISE["de"][roman], key
            assert REGISTRY[f"1.noise.office.{key}"]["naDe"] == (35.0 if roman == "III" else NOISE[roman]), key
    held.update({f"3.sfp.class-{number}-max": RATES.sfp_bound(number) for number in range(8)})
    held.update({f"3.duct.leakage.atc-{number}": LEAKAGE[letter] for letter, number in DUCT_CLASS.items()})
    held.update({"1.illuminance.task-min": 500.0, "3.duct.leakage.exponent": 0.65, "1.outdoor-air.hygienic-min": RATES.hygienic_minimum({"occupants": 1}) / 3.6, "1.adaptive.slope": 0.33, "1.adaptive.intercept": 18.8, "1.adaptive.category-ii.upper": 3.0, "1.adaptive.category-ii.lower": 4.0})
    apart = {one: (number, *values(one)) for one, number in held.items() if abs(number - values(one)[0]) > 1e-12}
    assert not apart, apart
    return len(held)


def basis(document):
    """The registry rows each compared row of the report rests on, in the notation of the registry."""
    rows, annex = {}, document["annex"]
    for zone in document["zones"]:
        name, usage, category = zone["id"], zone["usage-type"], f"category-{zone['comfort-category'].lower()}"
        dwelling = usage != "office"
        room = "dwelling" if dwelling else "office"
        for season, limit in (("summer", "summer-max"), ("winter", "winter-min")):
            rows.update({f"din16798-1.{vote}.{season}.{name}": [f"1.{vote}.{category}"] for vote in ("pmv", "ppd")})
            rows[f"din16798-1.top.{season}.{name}"] = [f"1.top.{room}.{category}.{limit}"]
        rows[f"din16798-1.noise.{name}"] = [f"1.noise.{'bedroom' if usage == 'residential_bedroom' else room}.{category}"]
        rows[f"din16798-1.illuminance.{name}"] = ["1.illuminance.task-min"]
        rows[f"din16798-1.draught.{name}"] = [f"1.draught.{category}"]
        rows[f"din16798-1.co2.{name}"] = [f"1.co2.dwelling.{usage.removeprefix('residential_')}.{category}" if dwelling and annex == "en" else f"1.co2.{category}"]
        method, rates = zone["vent-method"], [] if dwelling else ["1.outdoor-air.hygienic-min"]
        if method.startswith("method_2"):
            rates += [f"1.co2.{category}", "1.co2-emission.person"]
        elif method.startswith("method_3"):
            rates += [f"1.outdoor-air.dwelling.{category}.person-only"] if dwelling else [f"1.outdoor-air.office.{category}.{part}" for part in ("person", "area")]
        elif dwelling and annex == "en":
            rates += [f"1.outdoor-air.dwelling.{category}.{part}" for part in ("person-with-area", "area")]
        else:
            rates += [f"1.outdoor-air.person.{category}", f"1.outdoor-air.area.{category}.{zone['pollution-class'].replace('_', '-')}"]
        rows[f"din16798-1.vent.{name}"] = rates
    for vent in document["vent-systems"]:
        rows[f"din16798-3.sfp.{vent['id']}"] = [f"3.sfp.class-{int(vent['sfp-required-class'])}-max"]
        rows[f"din16798-3.duct.{vent['id']}"] = [f"3.duct.leakage.atc-{DUCT_CLASS[vent['duct-class']]}", "3.duct.leakage.exponent"]
    return rows


def scalar(text):
    if text == "_":
        return None
    if text.startswith('"'):
        return text[1:-1]
    number = re.fullmatch(r"(-?\d+(?:\.\d+)?(?:e-?\d+)?)(m2|m3|m/s|pct|Pa|h|K)?", text)
    return float(number[1]) if number else text


def tokens(line):
    return re.findall(r'"[^"]*"|\{[^}]*\}|\S+', line)


def parse(text):
    document, table = {}, None
    for line in text.splitlines()[1:]:
        head = re.match(r"\s*(\S+) \[(.*)\] \{$", line)
        if head:
            table = (head[1], [column.split(":")[0] for column in head[2].split()])
            document[head[1]] = []
        elif line.strip() == "}":
            table = None
        elif table:
            cells = tokens(line)
            assert len(cells) == len(table[1]), line
            document[table[0]].append(dict(zip(table[1], map(scalar, cells))))
        else:
            document.update({key: scalar(value) for key, value in (cell.split("=", 1) for cell in tokens(line))})
    return document


def camel(row):
    return {re.sub(r"-(.)", lambda match: match[1].upper(), key): value for key, value in row.items()}


def below(value, limit):
    """The category table writes the vote and its share of dissatisfied strictly below the limit: equality is not met."""
    return value < limit


def comfort(zone):
    rows = {}
    for season, clo in (("summer", zone["clothing-clo"]), ("winter", 1.0)):
        vote = COMFORT.pmv_bisection(zone[f"t-op-{season}-c"], zone["air-speed-m-s"], min(zone["rh-percent"], 100.0), zone["metabolic-rate-met"], clo)
        rows[f"pmv.{season}"] = below(abs(vote), PMV[zone["comfort-category"]])
        rows[f"ppd.{season}"] = below(COMFORT.ppd(vote), PPD[zone["comfort-category"]])
    return rows


def vote_open(zone, season):
    """ISO 7730 clause 4.1: the vote says nothing outside its input ranges; met only without the movement of the body, it is no proof either."""
    temperature, clo, met = zone[f"t-op-{season}-c"], zone["clothing-clo"] if season == "summer" else 1.0, zone["metabolic-rate-met"]
    vapour = zone["rh-percent"] / 100 * 1000 * math.exp(16.6536 - 4030.183 / (temperature + 235))
    if not (10 <= temperature <= 30 and zone["air-speed-m-s"] <= 1 and 0.8 <= met <= 4 and clo <= 2 and zone["rh-percent"] <= 100 and vapour <= 2700):
        return {"pmv", "ppd"}
    moving = comfort({**zone, "air-speed-m-s": zone["air-speed-m-s"] + 0.3 * max(met - 1, 0)})
    return {key for key in ("pmv", "ppd") if not moving[f"{key}.{season}"]}


def judged(document):
    rows, annex, vents = {}, document["annex"], {vent["id"]: vent for vent in document["vent-systems"]}
    for zone in document["zones"]:
        category, usage, name = zone["comfort-category"], zone["usage-type"], zone["id"]
        assert zone["comfort-model"] == "fixed_hvac" and category in NOISE, name
        german_dwelling = annex == "de" and usage != "office"
        rows.update({f"din16798-1.{key}.{name}": met for key, met in comfort(zone).items()})
        if not german_dwelling:
            rows[f"din16798-1.top.summer.{name}"] = zone["t-op-summer-c"] <= SUMMER_MAX[category]
            rows[f"din16798-1.top.winter.{name}"] = zone["t-op-winter-c"] >= (OFFICE_WINTER_MIN if usage == "office" else LIVING_WINTER_MIN)[category]
            limit = RATES.co2_limit_above(category, annex)
            rows[f"din16798-1.co2.{name}"] = zone["co2-ppm"] - document["outdoor-co2-ppm"] <= limit
            sides = camel(zone)
            need = max(RATES.design_flow({**sides, "floorAreaM2": zone["floor-area-m2"]}, annex, limit) or 0.0, RATES.hygienic_minimum(sides))
            rows[f"din16798-1.vent.{name}"] = zone["outdoor-air-supplied-m3-h"] >= need - 1e-9
        rows[f"din16798-1.noise.{name}"] = zone["noise-db"] <= (BEDROOM_NOISE[annex][category] if usage == "residential_bedroom" else 35.0 if annex == "de" and category == "III" else NOISE[category])
        if usage == "office":
            rows[f"din16798-1.illuminance.{name}"] = zone["illuminance-lx"] >= 500.0
        if 20.0 <= (zone.get("local-air-temperature-c") or 0.0) <= 26.0:
            rows[f"din16798-1.draught.{name}"] = RATES.draught_rate_percent(zone["local-air-temperature-c"], zone["air-speed-m-s"], zone["turbulence-intensity-percent"]) <= DRAUGHT[annex][category]
        rows[f"din16798.zone.ventSystem.{name}"] = zone["vent-system-id"] in vents
    for name, vent in vents.items():
        served = sum(max(zone["outdoor-air-supplied-m3-h"], RATES.hygienic_minimum(camel(zone))) for zone in document["zones"] if zone["vent-system-id"] == name)
        rows[f"din16798-3.capacity.{name}"] = served <= vent["design-airflow-m3-h"]
        rows[f"din16798-3.sfp.{name}"] = vent["sfp-w-m3-s"] <= RATES.sfp_bound(vent["sfp-required-class"])
        rows[f"din16798-3.duct.{name}"] = vent["duct-leakage-m3-s-m2"] <= LEAKAGE[vent["duct-class"]] * vent["duct-test-pressure-pa"] ** 0.65 / 1000
        if vent["humidification-required-kg-h"]:
            rows[f"din16798-3.humid.{name}"] = vent["humidification-provided-kg-h"] >= vent["humidification-required-kg-h"]
    return rows


def demand(document, zone):
    """Outdoor air the zone claims from its system: the assigned flow, the hygienic minimum and a documented diffuser target."""
    sides = camel(zone)
    target = 0.0
    if zone.get("ventilation-effectiveness"):
        limit = RATES.co2_limit_above(zone["comfort-category"], document["annex"])
        target = RATES.design_flow({**sides, "floorAreaM2": zone["floor-area-m2"]}, document["annex"], limit) / zone["ventilation-effectiveness"]
    return max(zone["outdoor-air-supplied-m3-h"], RATES.hygienic_minimum(sides), target)


def verdicts(document):
    """Judged rows as report words: a met row on a value nobody has read in print or on an entry of 0 stays open, a comparison of recorded values or with an assumed reference informs, a failing row keeps failing."""
    cited = basis(document)
    met_word = lambda key: "info" if key.startswith(RECORDED) else "pass" if confirmed(cited[key], document["annex"]) else "unverifiedBasis"
    rows = {key: met_word(key) if met else "fail" for key, met in judged(document).items()}
    empty = lambda entry, fields: any(not entry[field] > 0 for field in fields)
    sized = lambda zone: zone["vent-method"].startswith("method_1") or (zone["vent-method"].startswith("method_3") and zone["usage-type"] == "office")

    def leave_open(key, word="unverifiedBasis"):
        if rows.get(key) not in (None, "fail"):
            rows[key] = word

    vents = {vent["id"]: vent for vent in document["vent-systems"]}
    rows["din16798-5-1.setback"] = "info" if document["zones"] else "unverifiedBasis"
    for zone in document["zones"]:
        name, sides = zone["id"], camel(zone)
        rows[f"din16798-1.rh.{name}"] = "info"
        for prefix, fields in CLIMATE.items():
            if empty(zone, fields):
                leave_open(prefix + name)
        for season in ("summer", "winter"):
            if not empty(zone, ("air-speed-m-s", "metabolic-rate-met", "rh-percent")):
                for vote in vote_open(zone, season):
                    leave_open(f"din16798-1.{vote}.{season}.{name}")
        if zone["usage-type"] in ("residential",):
            leave_open(f"din16798-1.noise.{name}")
        cold = min(max(zone["t-op-winter-c"], 20.0), 26.0)
        if RATES.draught_rate_percent(cold, zone["air-speed-m-s"], zone["turbulence-intensity-percent"]) > DRAUGHT[document["annex"]].get(zone["comfort-category"], 100.0):
            leave_open(f"din16798-1.draught.{name}")
        if not (20.0 <= (zone.get("local-air-temperature-c") or 0.0) <= 26.0 and 10.0 <= zone["turbulence-intensity-percent"] <= 60.0):
            rows[f"din16798-1.draught.{name}"] = "unverifiedBasis"
        if not zone["co2-ppm"] > 0 or zone["co2-ppm"] < document["outdoor-co2-ppm"]:
            leave_open(f"din16798-1.co2.{name}")
        need = max(RATES.design_flow({**sides, "floorAreaM2": zone["floor-area-m2"]}, document["annex"], RATES.co2_limit_above(zone["comfort-category"], document["annex"])) or 0.0, RATES.hygienic_minimum(sides))
        if need == 0 or (sized(zone) and empty(zone, ("floor-area-m2",))):
            leave_open(f"din16798-1.vent.{name}")
    for name, vent in vents.items():
        natural = vent["system-type"] == "natural"
        served = [zone for zone in document["zones"] if zone["vent-system-id"] == name]
        flow = sum(demand(document, zone) for zone in served)
        rows[f"din16798-3.capacity.{name}"] = "info" if flow <= vent["design-airflow-m3-h"] else "fail"
        if flow == 0 or any(zone.get("ventilation-effectiveness") and sized(zone) and empty(zone, ("floor-area-m2",)) for zone in served):
            leave_open(f"din16798-3.capacity.{name}")
        rows.update({f"din16798-5-1.{key}.{name}": "info" for key in ("fan", "fan-flow")})
        rows[f"din16798-3.hr.{name}"] = "notApplicable" if natural else "info"
        rows[f"din16798-3.filter.{name}"] = "info" if vent["filter-sup-class"] in FILTER_CLASSES else "unverifiedBasis"
        for prefix, fields in FAN.items():
            if empty(vent, fields):
                leave_open(prefix + name, "notApplicable" if natural else "unverifiedBasis")
        if empty(vent, ("sfp-w-m3-s", "fan-q-v-m3-s", "fan-t-run-h")):
            leave_open(f"din16798-5-1.fan.{name}", "notApplicable" if natural and empty(vent, ("sfp-w-m3-s", "fan-q-v-m3-s")) else "unverifiedBasis")
        need = vent["humidification-required-kg-h"]
        if need == 0:
            rows[f"din16798-3.humid.{name}"] = "notApplicable"
        elif need < 0 or natural:
            leave_open(f"din16798-3.humid.{name}")
    return rows


def kebab(key):
    known = {"localAirTemperatureC": "local-air-temperature-c", "tOpSummerC": "t-op-summer-c", "airSpeedMS": "air-speed-m-s", "floorAreaM2": "floor-area-m2", "outdoorAirSuppliedM3H": "outdoor-air-supplied-m3-h", "sfpWM3S": "sfp-w-m3-s", "fanQVM3S": "fan-q-v-m3-s", "fanTRunH": "fan-t-run-h", "ductLeakageM3SM2": "duct-leakage-m3-s-m2", "humidificationRequiredKgH": "humidification-required-kg-h", "humidificationProvidedKgH": "humidification-provided-kg-h"}
    return known.get(key) or re.sub(r"([A-Z])", lambda match: "-" + match[1].lower(), key)


def apart(document, changed):
    """The two rows the example documents do not carry: the adaptive band of Figure B.1 and the setback of an unoccupied room."""
    zone = document["zones"][0]
    if changed.get("comfort-model") == "adaptive":
        centre = 0.33 * document["theta-rm-c"] + 18.8
        met, asked = centre - 4 <= zone["t-op-summer-c"] <= centre + 3, not 1.0 <= zone["metabolic-rate-met"] <= 1.3
        cited = "1.adaptive.category-ii.upper"
    else:
        record = changed["unoccupied-ventilation"]
        met, asked = record["outdoorAirM3H"] >= 0.15 * 3.6 * record["assessedAreaM2"], record["assessedAreaM2"] < zone["floor-area-m2"]
        cited = "1.unoccupied.nonresidential-min"
    return "fail" if not met else "unverifiedBasis" if asked or not confirmed([cited], document["annex"]) else "pass"


def missing_inputs():
    office = next(parse(path.read_text(encoding="utf-8")) for path in ANY.glob("🖼️assets/*/*.dsl.semio") if re.sub(r"^[^0-9A-Za-z]+", "", path.parent.name) == "compliant-office")
    checked, outside = 0, []
    for case in json.loads(MISSING.read_text(encoding="utf-8"))["cases"]:
        changed = {kebab(key): value for key, value in case["set"].items()}
        document = {**office, "zones": [dict(zone) for zone in office["zones"]], "vent-systems": [dict(vent) for vent in office["vent-systems"]]}
        document["annex"] = changed.pop("annex", office["annex"])
        for key, value in changed.items():
            (document["vent-systems"] if key in document["vent-systems"][0] else document["zones"])[0][key] = value
        if {"comfort-model", "unoccupied-ventilation"} & changed.keys():
            assert apart(document, changed) == case["status"], case["name"]
            checked += 1
            continue
        rows = verdicts(document)
        if case["check"] not in rows:
            outside.append(case["name"])
            continue
        assert rows[case["check"]] == case["status"], (case["name"], rows[case["check"]])
        checked += 1
    assert outside == ["area-zero-occupancy", "unoccupied-regime-missing"], outside
    return checked


def promise(name):
    if name.startswith("noncompliant") or name.endswith("-fail"):
        return False
    return True if name.startswith("compliant") or name.endswith("-pass") else None


def comfort_choice():
    office = next(parse(path.read_text(encoding="utf-8")) for path in ANY.glob("🖼️assets/*/*.dsl.semio") if path.parent.name.endswith("compliant-office") and "non" not in path.parent.name)
    cases = json.loads(CASES.read_text(encoding="utf-8"))["cases"]
    for case in cases:
        zone = {**office["zones"][0], "t-op-summer-c": case["tOpSummerC"]}
        annex = case["annex"]
        fixed = {**comfort(zone), "top.summer": case["tOpSummerC"] <= SUMMER_MAX["II"]}
        adaptive, cooling = case["comfortModel"] == "adaptive", case["mechanicalCooling"]
        aside = adaptive and cooling != "present"
        limits = {"top.summer": "1.top.office.category-ii.summer-max", "adaptive": "1.adaptive.category-ii.upper"}
        open_or_pass = lambda key: "pass" if confirmed([limits.get(key, f"1.{key[:3]}.category-ii")], annex) else "unverifiedBasis"
        expected = {key: ("notApplicable" if met or cooling == "absent" else "unverifiedBasis") if aside else (open_or_pass(key) if met else "fail") for key, met in fixed.items()}
        if adaptive and annex == "de":
            expected["temperature.hourly"] = "unverifiedBasis"
        elif not aside:
            expected["adaptive"] = "notApplicable"
        else:
            centre = 0.33 * case["thetaRmC"] + 18.8
            within = centre - 4 <= case["tOpSummerC"] <= centre + 3
            expected["adaptive"] = "unverifiedBasis" if cooling == "unknown" else open_or_pass("adaptive") if within else "fail"
        assert expected == case["status"], (case["name"], expected)
    return len(cases)


def main():
    assert all(not below(limit, limit) and below(math.nextafter(limit, 0), limit) for limit in (*PMV.values(), *PPD.values()))
    broken, report = [], {}
    for path in sorted(ANY.glob("🖼️assets/*/*.dsl.semio")):
        name = re.sub(r"^[^0-9A-Za-z]+", "", path.parent.name)
        rows = judged(parse(path.read_text(encoding="utf-8")))
        failing = sorted(key for key, met in rows.items() if not met)
        report[name] = {"judged": len(rows), "failing": failing}
        if promise(name) is not None and promise(name) != (not failing):
            broken.append(name)
    print(json.dumps({"ok": not broken, "broken": broken, "registryRows": tables_agree(), "examples": report, "comfortChoiceCases": comfort_choice(), "missingInputCases": missing_inputs()}, ensure_ascii=False, indent=1))
    return 1 if broken else 0


if __name__ == "__main__":
    sys.exit(main())
