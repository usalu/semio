#!/usr/bin/env python3
"""🤫️ Independent oracle of the hot volume decision. It shares no code with `../🟦️.ts`: it recomputes the action of every case of the language-agnostic fixture from the written rule and checks that the fixture is the full cross product.

usage: python3 -I 🐍️.py   exit 0 when every case agrees, 1 on any mismatch
Python 3.9 compatible."""
import itertools, json, os, sys

HERE = os.path.dirname(os.path.abspath(__file__))
FIXTURE = json.load(open(os.path.join(HERE, "🧫️fixtures", "🔣️.json"), encoding="utf8"))


def action(platform, kind, marker):
    if platform != "darwin":
        return "not-applicable"
    if kind == "unknown":
        return "unknown"
    if marker == "present":
        return "silent"
    return "provision" if kind == "system" else "silence"


def main():
    mismatches = 0
    for row in FIXTURE["cases"]:
        if action(row["platform"], row["kind"], row["marker"]) != row["action"]:
            mismatches += 1
            print("MISMATCH", row)
    product = [(p, k, m) for p, k, m in itertools.product(["darwin", "linux", "win32"], ["system", "volume", "unknown"], ["present", "absent", "unsafe"])]
    if [(r["platform"], r["kind"], r["marker"]) for r in FIXTURE["cases"]] != product:
        mismatches += 1
        print("MISMATCH fixture is not the cross product")
    print("%d cases, %d mismatches" % (len(FIXTURE["cases"]), mismatches))
    return 1 if mismatches else 0


if __name__ == "__main__":
    sys.exit(main())
