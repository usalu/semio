#!/usr/bin/env python3
"""🐍️ Independent oracle of the local output policy. It shares no code with `../🟦️.ts`: it reads the same policy (`../🧬️schema/🔣️.json`) and the same language-agnostic fixture and recomputes every decision and every ticket status with the standard library only.

usage: python3 -I 🐍️.py        exit 0 when every vector agrees, 1 on any mismatch"""
import json, os, sys

HERE = os.path.dirname(os.path.abspath(__file__))
SCHEMA = json.load(open(os.path.join(HERE, "..", "🧬️schema", "🔣️.json"), encoding="utf8"))
POLICY = SCHEMA["definitions"]["Policy"]["const"]
FIXTURE = json.load(open(os.path.join(HERE, "🧫️fixtures", "🔣️.json"), encoding="utf8"))


def status_of(text):
    if text is None:
        return "unknown"
    try:
        value = json.loads(text)
    except ValueError:
        return "unknown"
    if not isinstance(value, dict):
        return "unknown"
    status = value.get("status")
    if status == "closed":
        return "closed"
    return "open" if isinstance(status, str) else "unknown"


def decide(row):
    if row["status"] == "unknown":
        return False, "unknown-ticket"
    if row["status"] == "open":
        return False, "open-ticket"
    if row["holders"] is None:
        return False, "holders-unknown"
    if len(row["holders"]) > 0:
        return False, "held"
    if row["pressure"]:
        limit, reason = POLICY["pressureIdleMilliseconds"], "pressure"
    elif row["bytes"] >= POLICY["bigBytes"]:
        limit, reason = POLICY["bigIdleMilliseconds"], "big"
    else:
        limit, reason = POLICY["idleMilliseconds"], "age"
    return (True, reason) if row["idleMs"] >= limit else (False, "recent")


def decide_trim(row):
    if row["status"] == "unknown":
        return False, "unknown-ticket"
    if row["folderBytes"] <= POLICY["openCapBytes"]:
        return False, "under-cap"
    if row["holders"] is None:
        return False, "holders-unknown"
    if len(row["holders"]) > 0:
        return False, "held"
    limit = POLICY["pressureIdleMilliseconds"] if row["pressure"] else POLICY["openEntryIdleMilliseconds"]
    return (True, "trim") if row["idleMs"] >= limit else (False, "recent")


def main():
    failures, checked = [], 0
    for case in FIXTURE["decisions"]:
        checked += 1
        got = decide(case["input"])
        if got != (case["allow"], case["reason"]):
            failures.append("decision %r: fixture %r, oracle %r" % (case["name"], (case["allow"], case["reason"]), got))
    for case in FIXTURE["trims"]:
        checked += 1
        got = decide_trim(case["input"])
        if got != (case["allow"], case["reason"]):
            failures.append("trim %r: fixture %r, oracle %r" % (case["name"], (case["allow"], case["reason"]), got))
    for case in FIXTURE["manifests"]:
        checked += 1
        got = status_of(case["text"])
        if got != case["status"]:
            failures.append("manifest %r: fixture %s, oracle %s" % (case["name"], case["status"], got))
    messages = SCHEMA["definitions"]["Messages"]["const"]["messages"]
    for reason in SCHEMA["definitions"]["Reasons"]["enum"]:
        checked += 1
        entry = messages.get("reason." + reason)
        if not entry or not entry.get("en") or not entry.get("de") or entry["en"] == entry["de"]:
            failures.append("reason %s lacks a distinct English and German text" % reason)
    for line in failures:
        print("MISMATCH " + line)
    print("%d vectors checked, %d mismatches" % (checked, len(failures)))
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main())
