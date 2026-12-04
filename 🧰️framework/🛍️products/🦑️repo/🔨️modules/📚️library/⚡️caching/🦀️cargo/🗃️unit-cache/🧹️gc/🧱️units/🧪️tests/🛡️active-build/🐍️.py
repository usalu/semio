"""🐍️ Independent oracle of the active-build safety scenarios: reads the fixture path as argv[1] and the policy path of the build unit collector as argv[2], prints for every scenario the units each phase removes (`crate/hash`, sorted). A unit goes only when no holder covers its profile (the profile of a native compiler or a build lease, every profile of the lane of an entered lane, also when the holder appears after the plan) and it is at least the minimum age old. It shares no code with the TypeScript collector."""
import json
import sys

fixture = json.load(open(sys.argv[1], encoding="utf8"))
policy = json.load(open(sys.argv[2], encoding="utf8"))["definitions"]["Policy"]["const"]
minimum_hours = policy["minimumAgeMilliseconds"] / 3600000


def lane(profile):
    return "/".join(profile.split("/")[:3])


def covered(unit, holder, profile):
    if holder == "none":
        return False
    if holder in ("lane-marker", "restart-hold"):
        return lane(unit["profile"]) == lane(profile)
    return unit["profile"] == profile


def run(scenario):
    alive = list(scenario["units"])
    out = []
    for phase in scenario["phases"]:
        gone = [unit for unit in alive if not covered(unit, phase["holder"], scenario["holderProfile"]) and unit["ageHours"] >= minimum_hours]
        out.append(sorted(unit["crate"] + "/" + unit["hash"] for unit in gone))
        alive = [unit for unit in alive if unit not in gone]
    return out


print(json.dumps([run(scenario) for scenario in fixture["scenarios"]]))
