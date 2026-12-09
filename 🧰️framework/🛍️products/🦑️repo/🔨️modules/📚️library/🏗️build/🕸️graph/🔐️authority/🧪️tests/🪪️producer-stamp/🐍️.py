#!/usr/bin/env python3
"""🐍️ Independent oracle of the graph producer stamp: sha256 of the canonical JSON of [admission, generation, record]; it shares no code with `🟦️.ts`.
usage: 🐍️.py <vectors.json>     print the stamp of every row."""
import hashlib, json, sys


def canonical(value):
    return json.dumps(value, sort_keys=True, separators=(",", ":"), ensure_ascii=False)


def stamp(row):
    return hashlib.sha256(canonical([row["admission"], row["generation"], row["record"]]).encode("utf8")).hexdigest()


if __name__ == "__main__":
    print(json.dumps([stamp(row) for row in json.load(open(sys.argv[1], encoding="utf8"))["rows"]]))
