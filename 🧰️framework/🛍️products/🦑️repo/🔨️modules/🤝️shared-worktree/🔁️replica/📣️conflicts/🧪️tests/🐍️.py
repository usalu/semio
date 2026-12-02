#!/usr/bin/env python3
"""📣️ Independent oracle of the conflict ledger rules. It shares no code with `../🟦️.ts`: it replays the vectors of a fixture (append, dedupe by path + winner event + lost content, keep the newest `cap`) and checks the sha256 of a file.

usage: python3 -I oracle.py vectors FIXTURE      replays the vectors; prints the kept indexes per vector as JSON
       python3 -I oracle.py sha256 FILE          prints the sha256 of the file
"""
import hashlib
import json
import sys


def replay(vector):
    held = []
    for index, record in enumerate(vector["appends"]):
        key = (record["path"], record["winnerHlc"], record["loserSha256"])
        if any((r["path"], r["winnerHlc"], r["loserSha256"]) == key for _, r in held):
            continue
        held.append((index, record))
        held = held[-vector["cap"]:]
    return [index for index, _ in held]


def main():
    if len(sys.argv) != 3:
        sys.stderr.write(__doc__)
        return 2
    if sys.argv[1] == "vectors":
        with open(sys.argv[2], encoding="utf-8") as handle:
            fixture = json.load(handle)
        print(json.dumps([replay(vector) for vector in fixture["vectors"]]))
        return 0
    if sys.argv[1] == "sha256":
        with open(sys.argv[2], "rb") as handle:
            print(hashlib.sha256(handle.read()).hexdigest())
        return 0
    sys.stderr.write(__doc__)
    return 2


sys.exit(main())
