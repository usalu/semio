#!/usr/bin/env python3
"""🐍️ Independent oracle of the worker disk reading. It shares no code with `../🟦️.ts`: it reads the policy of `../../🧬️schema/🔣️.json` and the language-agnostic fixture and recomputes every reading and every level with the standard library only.

usage: python3 -I 🐍️.py        exit 0 when every vector agrees, 1 on any mismatch"""
import json, os, re, sys, unicodedata

HERE = os.path.dirname(os.path.abspath(__file__))
SCHEMA = json.load(open(os.path.join(HERE, "..", "..", "🧬️schema", "🔣️.json"), encoding="utf8"))
FINDINGS = SCHEMA["definitions"]["Policy"]["const"]["findings"]
FIXTURE = json.load(open(os.path.join(HERE, "🧫️fixtures", "🔣️.json"), encoding="utf8"))
GENERATED = re.compile("(^|/)\U0001F5D1️?generated$")


def count(value):
    return int(value) if isinstance(value, (int, float)) and not isinstance(value, bool) and value >= 0 else 0


def reading(record, now):
    volume = record.get("volume") if isinstance(record, dict) else None
    if not isinstance(volume, dict) or not isinstance(volume.get("freeBytes"), (int, float)) or not isinstance(volume.get("totalBytes"), (int, float)) or not isinstance(record.get("atMs"), (int, float)):
        return None
    images = tickets = 0
    largest = None
    for partition in [row for row in record.get("partitions", []) if isinstance(row, dict)]:
        name, size = str(partition.get("name")), count(partition.get("allocatedBytes"))
        if largest is None or size > largest["bytes"]:
            largest = {"name": name, "bytes": size}
        for top in [row for row in partition.get("top", []) if isinstance(row, dict)]:
            entry, bytes_ = str(top.get("path")), count(top.get("allocatedBytes"))
            if entry.startswith("fixed."):
                images += bytes_
            elif GENERATED.search(unicodedata.normalize("NFC", entry)) and name.startswith("root/"):
                tickets += bytes_
    return {"ageSeconds": max(0, (now - int(record["atMs"])) // 1000), "freeBytes": count(volume["freeBytes"]), "totalBytes": count(volume["totalBytes"]), "imagesBytes": images, "ticketOutputBytes": tickets, "largest": largest}


def level(disk):
    if disk is None:
        return "unknown"
    if disk["ageSeconds"] > FINDINGS["workerDiskStaleSeconds"]:
        return "stale"
    if disk["freeBytes"] < FINDINGS["workerDiskCriticalBytes"]:
        return "critical"
    return "low" if disk["freeBytes"] < FINDINGS["workerDiskLowBytes"] else "ok"


def main():
    failures = []
    for case in FIXTURE["cases"]:
        disk = reading(case["record"], case["nowMs"])
        if disk != case["disk"]:
            failures.append("reading %r: fixture %r, oracle %r" % (case["name"], case["disk"], disk))
        if level(disk) != case["level"]:
            failures.append("level %r: fixture %s, oracle %s" % (case["name"], case["level"], level(disk)))
    for line in failures:
        print("MISMATCH " + line)
    print("%d vectors checked, %d mismatches" % (len(FIXTURE["cases"]), len(failures)))
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main())
