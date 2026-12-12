"""🪨️ Independent oracle for the loose-object drain: plays the shared vectors (`🧫️fixtures/🪨️loose-drain.json`) with its own implementation of the object id parse, the token bucket, the witness rule and the verdict, checks the fixture against the schema with `jsonschema` when it is installed, and reads the ids of a pack index with `git show-index` (third party) so the caller can compare its own index reader. Prints one JSON object.

Usage: python3 🪨️loose-drain.py <fixture> <schema> [<pack .idx>]
@see ../🧷️packgate/🪨️loose/🟦️.ts
@see ../🧷️packgate/🪨️loose/🦀️.rs
"""
import json
import re
import subprocess
import sys

OBJECT = re.compile(r"^\.git/objects/([0-9a-f]{2})/([0-9a-f]{38})$")


def object_id(path):
    found = OBJECT.match(path)
    return None if found is None else found.group(1) + found.group(2)


def take(policy, budget, now, wanted):
    window, rate, burst = policy["windowMilliseconds"], policy["ratePerMinute"], policy["burst"]
    credit, at = budget
    credit = min(burst * window, credit + max(0, now - at) * rate)
    taken = min(wanted, credit // window)
    return taken, (credit - taken * window, max(at, now))


def witness(facts):
    return all(facts[key] for key in ("packPut", "idxPut", "keepPut", "packLive", "idxLive", "packComplete")) and not facts["retireAuthorised"]


def verdict(policy, facts):
    if object_id(facts["path"]) is None:
        return "not-object"
    if facts["queued"]:
        return "queued"
    if not facts["witnessed"]:
        return "unwitnessed"
    if facts["ageMilliseconds"] < policy["minimumAgeMilliseconds"]:
        return "young"
    return "drain"


def window_peak(policy, steps):
    """The most unlinks of any window of windowMilliseconds, from the taken counts."""
    window, peak = policy["windowMilliseconds"], 0
    for start, _ in steps:
        peak = max(peak, sum(count for at, count in steps if start <= at < start + window))
    return peak


def main(fixture_file, schema_file, idx_file=None):
    with open(fixture_file, encoding="utf-8") as handle:
        fixture = json.load(handle)
    with open(schema_file, encoding="utf-8") as handle:
        schema = json.load(handle)
    policy = schema["definitions"]["LooseDrainPolicy"]["const"]
    report = {"mismatches": [], "checked": 0, "schema": "skipped", "peaks": {}}
    try:
        import jsonschema
        jsonschema.validate(fixture, {**schema, "$ref": "#/definitions/LooseDrainCases"})
        report["schema"] = "valid"
    except ImportError:
        pass
    for case in fixture["objectIds"]:
        report["checked"] += 1
        if object_id(case["path"]) != case["oid"]:
            report["mismatches"].append({"kind": "objectId", "path": case["path"]})
    for case in fixture["budgets"]:
        budget, taken = (0, case["start"]), []
        for step in case["steps"]:
            report["checked"] += 1
            count, budget = take(policy, budget, step["now"], step["wanted"])
            taken.append((step["now"], count))
            if count != step["taken"]:
                report["mismatches"].append({"kind": "budget", "id": case["id"], "now": step["now"], "expected": step["taken"], "actual": count})
        report["peaks"][case["id"]] = window_peak(policy, taken)
        if report["peaks"][case["id"]] > policy["windowBound"]:
            report["mismatches"].append({"kind": "window", "id": case["id"]})
    for case in fixture["witnesses"]:
        report["checked"] += 1
        if witness(case["facts"]) != case["witness"]:
            report["mismatches"].append({"kind": "witness", "id": case["id"]})
    for case in fixture["localWitnesses"]:
        report["checked"] += 1
        facts = case["facts"]
        if (facts["packOnDisk"] and facts["idxOnDisk"] and facts["keepOnDisk"] and not facts["fleetHolds"] and not facts["retireAuthorised"]) != case["witness"]:
            report["mismatches"].append({"kind": "localWitness", "id": case["id"]})
    for case in fixture["verdicts"]:
        report["checked"] += 1
        if verdict(policy, case["facts"]) != case["verdict"]:
            report["mismatches"].append({"kind": "verdict", "id": case["id"]})
    if idx_file is not None:
        with open(idx_file, "rb") as handle:
            listed = subprocess.run(["git", "show-index"], stdin=handle, capture_output=True, check=True, text=True).stdout
        report["ids"] = sorted(line.split()[1] for line in listed.splitlines() if line.strip())
    print(json.dumps(report))


main(*sys.argv[1:])
