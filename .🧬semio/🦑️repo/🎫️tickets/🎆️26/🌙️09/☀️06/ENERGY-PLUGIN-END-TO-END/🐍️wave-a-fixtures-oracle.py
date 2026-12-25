"""🔮️ Independent oracle for the wave A fixtures (EPW binding, multi-edit).

Run from the repository root: `.venv/bin/python -I <this file>` checks the fixtures, `--write` regenerates them.
Third-party references: pandas (multi-edit column assignment).
The EPW binding is address and flow bookkeeping; no installed third-party library models it.
"""
import json, sys
from pathlib import Path
import pandas as pd

A = Path("✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor")
W = A / "🎭️modes/✏️edit/🪟️windows"
SHELL = Path("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost")
PATHS = {
    "epw": W / "⚡️simulation/🧪️tests/🧫️fixtures/🌦️bind-epw/🔣️.json",
    "shell": SHELL / "🧪️tests/🧫️fixtures/📥️open-and-bind/🔣️.json",
    "multi": A / "🧮️reduce-and-helpers/🧪️tests/🧫️fixtures/🧺️multi-edit/🔣️.json",
}
EPW = {"artifactKind": "s.stdio.epw", "standard": "energyplus", "subset": "*"}
BIND = {"bindAction": "select-weather-file", "extensions": ".epw"}


def parse_address(text):
    head, bang, coordinate = text.partition("!")
    kind, at, rest = coordinate.partition("@")
    standard, slash, subset = rest.rpartition("/")
    if not (head and bang and at and slash and kind and standard and subset):
        return None
    return {"artifactId": head, "dialect": {"artifactKind": kind, "standard": standard, "subset": subset}}


def epw():
    cases = []
    for name, address in [
        ("linked", "doc-01J9ZQ!s.stdio.epw@energyplus/*"),
        ("other-document", "weather/denver!s.stdio.epw@energyplus/*"),
        ("wrong-kind", "doc-01J9ZQ!s.stdio.csv@rfc4180/*"),
        ("wrong-standard", "doc-01J9ZQ!s.stdio.epw@tmy3/*"),
        ("wrong-subset", "doc-01J9ZQ!s.stdio.epw@energyplus/design-day"),
        ("no-separator", "doc-01J9ZQ"),
        ("empty-id", "!s.stdio.epw@energyplus/*"),
        ("empty", ""),
    ]:
        target = parse_address(address)
        if target is None:
            expected = {"refusal": "energy.epw.address", "link": None}
        elif target["dialect"] != EPW:
            expected = {"refusal": "energy.epw.dialect", "link": None}
        else:
            expected = {"refusal": None, "link": {"target": target, "pin": "head", "role": "weather"}}
        cases.append({"name": name, "command": {"action": "select-weather-file", "args": {"value": address}}, "expected": expected})
    return {"importTreeItem": {"action": "openArtifactFile", "args": BIND}, "cases": cases}


def shell():
    coordinate = "{artifactKind}@{standard}/{subset}".format(**EPW)
    cases = []
    for name, args, picked, alive, tabs in [
        ("bind", BIND, "Denver.epw", True, True),
        ("bind-uppercase-extension", BIND, "DENVER.EPW", True, True),
        ("bind-without-tabs", BIND, "Denver.epw", True, False),
        ("picker-cancelled", BIND, None, True, True),
        ("wrong-extension", BIND, "notes.txt", True, True),
        ("invoking-session-gone", BIND, "Denver.epw", False, True),
        ("plain-open", {}, "Denver.epw", True, True),
    ]:
        bind = "bindAction" in args
        accepted = picked is not None and (not bind or picked.lower().endswith(args["extensions"]))
        dispatched = None
        if accepted and bind and alive:
            dispatched = {"action": args["bindAction"], "args": {"value": f"doc-new!{coordinate}"}}
        cases.append({
            "name": name, "args": args, "pickedName": picked, "documentId": "doc-new", "invokingSessionAlive": alive, "tabs": tabs,
            "expected": {
                "offeredExtensions": args["extensions"].split(",") if bind else None,
                "documentKept": accepted,
                "published": accepted and (tabs or not bind),
                "attachmentClosed": False,
                "appDestroyed": False,
                "dispatched": dispatched,
                "returnedToInvoker": accepted and bind and tabs and alive,
                "userNotified": (picked is not None and not accepted) or (accepted and bind and not alive),
            },
        })
    opened = []
    for name, kept, tabs in [("open-kept-in-tabs", True, True), ("open-kept-without-tabs", True, False), ("open-shared-in-tabs", False, True)]:
        expected = [f"kept:doc-new:{'shown' if tabs else 'unseen'}" if kept else "router"]
        expected += ["returned"] if tabs else []
        expected.append("then:read-weather-station")
        opened.append({"name": name, "args": {"documentId": "doc-new", "thenAction": "read-weather-station"}, "kept": kept, "tabs": tabs, "expected": expected})
    return {"dialect": coordinate, "cases": cases, "openLinked": opened}


ZONES = [
    {"id": 1, "name": "North", "volume_m3": 129.6, "multiplier": 1, "conditioned": True, "part_of_total_floor_area": True},
    {"id": 2, "name": "South", "volume_m3": 90.0, "multiplier": 2, "conditioned": True, "part_of_total_floor_area": True},
    {"id": 3, "name": "Attic", "volume_m3": 40.0, "multiplier": 1, "conditioned": False, "part_of_total_floor_area": False},
]
THERMOSTATS = [
    {"id": 62, "zone_id": 1, "heating_setpoint_schedule_id": 2, "cooling_setpoint_schedule_id": 3, "heating_throttle_range_k": 0.0, "cooling_throttle_range_k": 0.0},
    {"id": 63, "zone_id": 2, "heating_setpoint_schedule_id": 4, "cooling_setpoint_schedule_id": 5, "heating_throttle_range_k": 1.0, "cooling_throttle_range_k": 0.5},
]
SURFACE_IDS = [40]
ZONE_FIELDS = {
    "name": ("name", str, "renameZone", "newName"),
    "volumeM3": ("volume_m3", float, "changeZoneVolume", "newVolumeM3"),
    "multiplier": ("multiplier", int, "changeZoneMultiplier", "newMultiplier"),
    "conditioned": ("conditioned", lambda v: v == "true", "changeZoneConditioned", "newConditioned"),
}
THERMOSTAT_FIELDS = [
    ("zone", "zone_id", "changeThermostatZone", "newZoneId"),
    ("heatingSchedule", "heating_setpoint_schedule_id", "changeThermostatHeatingSetpointSchedule", "newHeatingSetpointScheduleId"),
    ("coolingSchedule", "cooling_setpoint_schedule_id", "changeThermostatCoolingSetpointSchedule", "newCoolingSetpointScheduleId"),
    ("heatingThrottleRangeK", "heating_throttle_range_k", "changeThermostatHeatingThrottleRange", "newHeatingThrottleRangeK"),
    ("coolingThrottleRangeK", "cooling_throttle_range_k", "changeThermostatCoolingThrottleRange", "newCoolingThrottleRangeK"),
]


def records(frame):
    return json.loads(frame.reset_index().to_json(orient="records", double_precision=15))


def zone_case(name, selection, zone, prop, value):
    before = pd.DataFrame(ZONES).set_index("id")
    after = before.copy()
    column, parse, mutation, argument = ZONE_FIELDS[prop]
    refused = prop == "multiplier" and int(value) < 1
    targets = [zone]
    if zone in selection and prop != "name":
        targets = [i for i in selection if i in before.index]
    mutations = []
    if not refused:
        parsed = parse(value)
        changed = [i for i in targets if before.at[i, column] != parsed]
        after.loc[changed, column] = parsed
        mutations = [{"mutation": mutation, "id": i, argument: parsed} for i in changed]
    return multi_case(name, selection, "set-zone-property", {"zone": zone, "property": prop, "value": value}, "zones", records(after), mutations, refused)


def thermostat_case(name, selection, thermostat, field, value):
    before = pd.DataFrame(THERMOSTATS).set_index("id")
    after = before.copy()
    args = {key: before.at[thermostat, column].item() for key, column, _, _ in THERMOSTAT_FIELDS}
    args[field] = value
    edited = [row for row in THERMOSTAT_FIELDS if args[row[0]] != before.at[thermostat, row[1]]]
    targets = [i for i in selection if i in before.index] if thermostat in selection else [thermostat]
    mutations = []
    for i in targets:
        for key, column, mutation, argument in edited:
            if key != "zone" or i == thermostat:
                if before.at[i, column] != args[key]:
                    after.at[i, column] = args[key]
                    mutations.append({"mutation": mutation, "id": i, argument: args[key]})
    return multi_case(name, selection, "set-thermostat-setpoints", {"thermostat": thermostat, **args}, "thermostats", records(after), mutations, False)


def multi_case(name, selection, action, args, collection, after, mutations, refused):
    return {"name": name, "selection": [str(i) for i in selection], "command": {"action": action, "args": args},
            "expected": {"refused": refused, "mutations": mutations, "undoSteps": 1 if mutations else 0, "after": {collection: after}}}


def heading(selection):
    families = ["zones" if i in [z["id"] for z in ZONES] else "surfaces" for i in selection]
    primary = families[0]
    count = families.count(primary)
    text = None
    if len(set(families)) > 1:
        label = {"zones": ("zone", "Zone"), "surfaces": ("surface", "Fläche")}[primary]
        text = {"en": f"Only {label[0]} items change", "de": f"Nur Elemente vom Typ {label[1]} ändern sich"}
    elif count > 1:
        text = {"en": f"{count} selected · edits apply to all", "de": f"{count} ausgewählt · Änderungen gelten für alle"}
    return {"selection": [str(i) for i in selection], "expected": text}


def multi():
    cases = [
        zone_case("multiplier-on-two", [1, 2], 1, "multiplier", "3"),
        zone_case("one-already-equal", [1, 2], 1, "multiplier", "2"),
        zone_case("name-primary-only", [1, 2], 1, "name", "Core"),
        zone_case("target-outside-selection", [1, 2], 3, "conditioned", "true"),
        zone_case("mixed-families", [1, 40, 2], 1, "volumeM3", "75"),
        zone_case("unknown-id-ignored", [1, 999], 1, "multiplier", "4"),
        zone_case("refusal-changes-nothing", [1, 2], 1, "multiplier", "0"),
        zone_case("no-op", [1, 3], 1, "multiplier", "1"),
        thermostat_case("thermostat-applies-edited-field-only", [62, 63], 62, "heatingThrottleRangeK", 2.0),
        thermostat_case("thermostat-zone-stays-primary", [62, 63], 62, "zone", 3),
    ]
    return {"before": {"zones": ZONES, "thermostats": THERMOSTATS, "surfaceIds": SURFACE_IDS}, "cases": cases,
            "headings": [heading([1]), heading([1, 2]), heading([1, 40])]}


def main():
    root = Path.cwd()
    for key, build in {"epw": epw, "shell": shell, "multi": multi}.items():
        path = root / PATHS[key]
        document = json.loads(json.dumps(build()))
        if "--write" in sys.argv:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(json.dumps(document, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
        assert json.loads(path.read_text(encoding="utf-8")) == document, f"{key}: fixture differs"
        assert len(str(path)) <= 256, f"{key}: path too long"
        print(f"ok {key} {len(document['cases'])} cases {len(str(path))} chars {PATHS[key]}")


main()
