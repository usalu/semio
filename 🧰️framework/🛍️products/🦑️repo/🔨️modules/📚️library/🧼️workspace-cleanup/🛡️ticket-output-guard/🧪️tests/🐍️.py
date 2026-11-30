#!/usr/bin/env python3
"""🛡️ Independent oracle of the ticket output ownership table. It shares no code with `../🟦️.ts`: it reads the owner table of `../🧬️schema/🔣️.json`, recomputes the verdict of every case of the language-agnostic fixture and the writer folder key (SHA-256 of the repository-relative slash path, first 24 hex digits, the key the Go purge reads) with the standard library only.

usage: python3 -I 🐍️.py            check the fixture, exit 0 when every case agrees, 1 on any mismatch
       python3 -I 🐍️.py --emit     print the fixture the table implies (the cross product of actor, status, pressure, tracked and writers)
Python 3.9 compatible."""
import hashlib, itertools, json, os, sys, unicodedata

HERE = os.path.dirname(os.path.abspath(__file__))
POLICY = json.load(open(os.path.join(HERE, "..", "🧬️schema", "🔣️.json"), encoding="utf8"))["definitions"]["Policy"]["const"]
FIXTURE_PATH = os.path.join(HERE, "🧫️fixtures", "🔣️.json")
TICKETS = [
    ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️29/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION",
    ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️10/☀️26/GET-PROCESS-WORKING-END-TO-END",
    "tickets/a/b",
]


def verdict(actor, status, pressure, tracked, writers):
    if status == "unknown":
        return False, "unknown-ticket"
    row = next((item for item in POLICY["owners"] if item["actor"] == actor), None)
    if row is None or row[status] == "refuse":
        return False, "not-owner"
    if row[status] == "pressure" and not pressure:
        return False, "needs-pressure"
    if tracked is None:
        return False, "tracked-unknown"
    if tracked and row["wholeFolder"]:
        return False, "tracked"
    if writers is None:
        return False, "writers-unknown"
    if writers:
        return False, "writers-live"
    return True, "permitted"


def key_of(ticket):
    return hashlib.sha256(unicodedata.normalize("NFC", ticket).encode("utf8")).hexdigest()[:24]


def product():
    cases = []
    actors = [item["actor"] for item in POLICY["owners"]] + ["stranger"]
    for actor, status, pressure, tracked, writers in itertools.product(actors, ["open", "closed", "unknown"], [False, True], [None, [], ["🗑️generated/lane/out.log"]], [None, [], [4242]]):
        allow, reason = verdict(actor, status, pressure, tracked, writers)
        cases.append({"actor": actor, "status": status, "pressure": pressure, "tracked": tracked, "writers": writers, "allow": allow, "reason": reason})
    return {"version": 1, "cases": cases, "keys": [{"ticket": ticket, "key": key_of(ticket)} for ticket in TICKETS]}


def main():
    if "--emit" in sys.argv:
        print("{\n  \"version\": 1,\n  \"cases\": [\n" + ",\n".join("    " + json.dumps(row, ensure_ascii=False, separators=(", ", ": ")) for row in product()["cases"]) + "\n  ],\n  \"keys\": [\n" + ",\n".join("    " + json.dumps(row, ensure_ascii=False, separators=(", ", ": ")) for row in product()["keys"]) + "\n  ]\n}")
        return 0
    fixture = json.load(open(FIXTURE_PATH, encoding="utf8"))
    mismatches = 0
    for row in fixture["cases"]:
        got = verdict(row["actor"], row["status"], row["pressure"], row["tracked"], row["writers"])
        if got != (row["allow"], row["reason"]):
            mismatches += 1
            print("MISMATCH", json.dumps(row, ensure_ascii=False), got)
    for row in fixture["keys"]:
        if key_of(row["ticket"]) != row["key"]:
            mismatches += 1
            print("MISMATCH key", row["ticket"])
    if fixture != product():
        mismatches += 1
        print("MISMATCH fixture is not the cross product of the table")
    print("%d cases, %d keys, %d mismatches" % (len(fixture["cases"]), len(fixture["keys"]), mismatches))
    return 1 if mismatches else 0


sys.exit(main())
