"""🎁️ Independent check of the bundle fixture, replaying the bundle semantics from the JSON assets alone."""

import json
import pathlib
import sys

root = pathlib.Path(__file__).resolve().parents[7]
editor = root / "✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor"
catalogue = editor / "🕹️interaction/🗂️catalogue"
load = lambda path: json.loads(path.read_text(encoding="utf-8"))
library = {item["item"]: item for item in load(catalogue / "📚️library/🔣️.json")["items"]}
bundles = {bundle["bundle"]: bundle for bundle in load(catalogue / "🎁️bundles/🔣️.json")["bundles"]}
law = load(catalogue / "🎁️bundles/🧪️tests/🧫️fixtures/🔣️.json")
SCHEDULES = ("daily", "weekly", "constants")
failures = []


def check(actual, expected, what):
    if actual != expected:
        failures.append(f"{what}: {actual!r} != {expected!r}")


def hours(pairs):
    values, start = [], 0
    for until, value in pairs:
        values += [value] * (until - start)
        start = until
    check(len(values), 24, f"hours of {pairs}")
    return tuple(values)


def replay(bundle, zones):
    schedules = {family: [] for family in SCHEDULES}
    rows = {zone: {} for zone in zones}
    for zone in zones:
        for key in bundles[bundle]["items"]:
            item, made = library[key], {}
            check(item["zone"] and bool(item["source"]), True, f"{key} is a sourced zone entry")
            for entry in item["objects"]:
                family, values = entry["family"], entry["values"]
                if family in SCHEDULES:
                    value = hours(values["day"]) if family == "daily" else tuple(made[ref[1:]] for ref in values["dailyScheduleIds"]) if family == "weekly" else values["value"]
                    if value not in schedules[family]:
                        schedules[family].append(value)
                    made[entry["key"]] = (family, schedules[family].index(value))
                else:
                    resolved = {name: made.get(value[1:], value) if isinstance(value, str) and value.startswith("@") else value for name, value in values.items()}
                    rows[zone].setdefault(family, []).append(resolved)
    return schedules, rows


check(law["preset"]["family"] in SCHEDULES, False, "the preset is a load")
for case in law["cases"]:
    name = case["bundle"]
    zones = list(dict.fromkeys(int(i) for i in case["selection"] if int(i) in law["zones"]))
    check(zones, case["zones"], f"{name} zones")
    schedules, rows = replay(name, zones)
    for family, added in case["addedSchedules"].items():
        check(len(schedules[family]), added, f"{name} {family}")
    for zone in zones:
        for family, expected in case["rowsPerZone"].items():
            check(len(rows[zone].get(family, [])), expected, f"{name} {family} {zone}")
        for family, values in case["values"].items():
            for field, expected in values.items():
                check(rows[zone][family][0][field], expected, f"{name} {field}")
        if "setpointsMondayNoonC" in case:
            stat = rows[zone]["thermostats"][0]
            noon = [schedules["daily"][schedules["weekly"][stat[field][1]][1][1]][12] for field in ("heatingSetpointScheduleId", "coolingSetpointScheduleId")]
            check(noon, case["setpointsMondayNoonC"], f"{name} setpoints")
for case in law["refusals"]:
    chosen = [i for i in case["selection"] if int(i) in law["zones"]]
    check(case["bundle"] not in bundles or not chosen, True, f"refusal {case}")

print("\n".join(failures) or f"ok: {len(law['cases'])} cases, {len(law['refusals'])} refusals")
sys.exit(1 if failures else 0)
