#!/usr/bin/env python3
"""📜️ Independent oracle of the run records. It shares no code with `../🟦️.ts`: it recomputes the run ids and the run folders a bound removes from the language-agnostic fixture, with the standard library only.

usage: python3 -I 🐍️.py   check the fixture, exit 0 when every case agrees, 1 on any mismatch
Python 3.9 compatible."""
import datetime, json, os, re, sys
from pathlib import Path

HERE = os.path.dirname(os.path.abspath(__file__))
POLICY = json.load(open(os.path.join(HERE, "..", "🧬️schema", "🔣️.json"), encoding="utf8"))["definitions"]["Policy"]["const"]
FIXTURE = json.load(open(os.path.join(HERE, "🧫️fixtures", "🔣️.json"), encoding="utf8"))


def run_id(at_ms, pid, random):
    moment = datetime.datetime(1970, 1, 1, tzinfo=datetime.timezone.utc) + datetime.timedelta(milliseconds=at_ms)
    return "%s%03dZ-%d-%s" % (moment.strftime("%Y%m%dT%H%M%S"), at_ms % 1000, pid, random)


def removed(case):
    bound, now, alive = case["bound"], case["nowMs"], set(case["alive"])
    pattern = re.compile(bound["directoryPattern"])
    idle = [e for e in case["entries"] if e["directory"] and pattern.search(e["name"]) and not (e["record"] is not None and e["record"]["state"] == "running" and e["record"]["pid"] in alive)]
    idle.sort(key=lambda e: (-e["newestMs"], e["name"]))
    gone = []
    for index, entry in enumerate(idle):
        record = entry["record"]
        clean = record is not None and record["state"] == "finished" and record.get("exitCode") == 0
        limit = bound["maximumAgeMilliseconds"] if clean else bound["failedMaximumAgeMilliseconds"]
        if index >= bound["keepNewest"] and now - entry["newestMs"] > limit:
            gone.append(entry["name"])
    return sorted(gone)


def route(case, maximum):
    root, state = Path(case["root"]), case["state"]
    default = root.joinpath(*POLICY["directory"])
    if state is not None and state != "relative" and len(state.encode("utf-16-le")) // 2 <= maximum and root not in Path(state).parents and root != Path(state):
        return Path(state).joinpath(*POLICY["directory"][1:]).as_posix()
    checkout = POLICY["sealedCheckout"]
    if case["markers"] and root.parent.name == checkout["directory"] and re.fullmatch(r"[a-f0-9]{%d}" % checkout["idCharacters"], root.name):
        return root.parent.parent.joinpath(*POLICY["directory"]).as_posix()
    return default.as_posix()


def main():
    mismatches = 0
    owner = Path(HERE).parents[1] / "📸️checkout-snapshot" / "🧬️schema" / "🔣️.json"
    protocol = json.loads(owner.read_text(encoding="utf8"))["definitions"]["Protocol"]["const"]
    if POLICY["sealedCheckout"] != {"directory": protocol["directory"], "idCharacters": protocol["idCharacters"], "markers": [protocol["receiptName"], protocol["rowsName"]]}:
        mismatches += 1
        print("MISMATCH sealed checkout placement")
    machine = owner.parents[2] / "🏠️machine-state" / "🧬️schema" / "🔣️.json"
    maximum = json.loads(machine.read_text(encoding="utf8"))["definitions"]["Protocol"]["const"]["maximumDirectoryCharacters"]
    for case in FIXTURE["routing"]:
        got = route(case, maximum)
        if got != case["expected"]:
            mismatches += 1
            print("MISMATCH route", case, got)
    for row in FIXTURE["ids"]:
        got = run_id(row["atMs"], row["pid"], row["random"])
        if got != row["id"] or not re.search(POLICY["idPattern"], got):
            mismatches += 1
            print("MISMATCH id", row, got)
    for case in FIXTURE["selections"]:
        got = removed(case)
        if got != sorted(case["removed"]):
            mismatches += 1
            print("MISMATCH", case["name"], got)
    identity_schema = os.path.join(HERE, "..", "..", "..", "🔖️identity", "🧬️schema", "🔣️.json")
    with open(identity_schema, encoding="utf8") as source:
        tolerance = json.load(source)["definitions"]["Policy"]["const"]["toleranceMilliseconds"]
    for case in FIXTURE["outcomes"]:
        record = case["record"]
        deadline = record["startedAtMs"] + tolerance
        birth = case["birth"]
        if record["state"] == "finished":
            outcome = "finished"
        elif birth == "gone" or deadline < case["bootAtMs"] or isinstance(birth, int) and deadline < birth:
            outcome = "lost"
        else:
            outcome = "unverified"
        if outcome != case["outcome"]:
            mismatches += 1
            print("MISMATCH", case["name"], outcome)
    print("%d ids, %d selections, %d mismatches" % (len(FIXTURE["ids"]), len(FIXTURE["selections"]), mismatches))
    return 1 if mismatches else 0


if __name__ == "__main__":
    sys.exit(main())
