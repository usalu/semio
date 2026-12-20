#!/usr/bin/env python3
"""📣️ Independent oracle of the conflict ledger. It shares no code with `../🟦️.ts` or `../🦀️.rs`: it replays the append vectors (dedupe by path + winner event + lost content, acknowledged records leave first once the soft limit is passed, unacknowledged records never leave, the hard limit refuses), writes the canonical text of a ledger (the bytes both engines must produce), counts what a blob reclaim must keep and checks the sha256 of a file.

usage: python3 -I oracle.py vectors FIXTURE      replays the vectors; prints {"kept":[..],"refused":[..]} per vector as JSON
       python3 -I oracle.py ledger FIXTURE KIND  prints the canonical text of the ledger of a wire fixture (KIND public or local)
       python3 -I oracle.py keep FILE...         prints the sorted loser hashes a reclaim must keep from the given ledger files
       python3 -I oracle.py sha256 FILE          prints the sha256 of the file
"""
import hashlib
import json
import sys

RECORD = ["path", "loserOrigin", "loserSha256", "loserBytes", "retrievable", "winnerOrigin", "winnerHlc", "winnerOperation", "winnerSha256", "baseSha256", "atMs", "reason"]


def key(record):
    return (record["path"], record["winnerHlc"], record["loserSha256"])


def replay(vector):
    held, refused = [], []
    for index, record in enumerate(vector["appends"]):
        if any(key(item) == key(record) for _, item in held):
            continue
        if sum(1 for _, item in held if item["atMs"] > vector["ackedMs"]) >= vector["hard"]:
            refused.append(index)
            continue
        held.append((index, record))
        while len(held) > vector["soft"]:
            position = next((n for n, (_, item) in enumerate(held) if item["atMs"] <= vector["ackedMs"]), None)
            if position is None:
                break
            held.pop(position)
    return {"kept": [index for index, _ in held], "refused": refused}


def text(value):
    return json.dumps(value, ensure_ascii=False, separators=(",", ":"))


def ordered(record, local):
    row = {name: record[name] for name in RECORD if name in record}
    if local:
        row["kept"] = record.get("kept")
    return row


def ledger(fixture, kind):
    body = {"version": 1, "originId": fixture["originId"], "conflicts": [ordered(record, kind == "local") for record in fixture["records"]]}
    if kind == "public":
        if fixture.get("ackedMs") is not None:
            body["ackedMs"] = fixture["ackedMs"]
        if fixture.get("pressure") is not None:
            body["pressure"] = {name: fixture["pressure"][name] for name in ["unacknowledged", "soft", "hard", "full"]}
    return text(body)


def keep(files):
    held = set()
    for name in files:
        try:
            with open(name, encoding="utf-8") as handle:
                value = json.load(handle)
        except (OSError, ValueError):
            continue
        for item in value.get("conflicts", []):
            if item.get("retrievable") is True:
                held.add(item["loserSha256"])
    return sorted(held)


def main():
    if len(sys.argv) < 3:
        sys.stderr.write(__doc__)
        return 2
    command = sys.argv[1]
    if command == "vectors":
        with open(sys.argv[2], encoding="utf-8") as handle:
            print(json.dumps([replay(vector) for vector in json.load(handle)["vectors"]]))
        return 0
    if command == "ledger" and len(sys.argv) == 4:
        with open(sys.argv[2], encoding="utf-8") as handle:
            fixture = json.load(handle)
        print(json.dumps([ledger(case, sys.argv[3]) for case in fixture["cases"]]))
        return 0
    if command == "keep":
        print(json.dumps(keep(sys.argv[2:])))
        return 0
    if command == "sha256":
        with open(sys.argv[2], "rb") as handle:
            print(hashlib.sha256(handle.read()).hexdigest())
        return 0
    sys.stderr.write(__doc__)
    return 2


sys.exit(main())
