#!/usr/bin/env python3
"""📐️ Independent oracle of the largest fit of an elastic request admitted by the light lane: a request whose minimum is below its fixed memory enters the lane at its minimum and is granted `min(fixed, spare)`, never below the minimum, where `spare` is the available memory less the pressure charge less the floor less what the earlier requests of the round took. It shares no code with the TypeScript or Rust decision.

usage: python3 -I 🐍️.py   prints a JSON list (per case) of lists (per waiter) of the expected reserved megabytes."""
import json
import os

HERE = os.path.dirname(os.path.abspath(__file__))
FIXTURE = json.load(open(os.path.join(HERE, "🧫️fixtures", "🔣️.json"), encoding="utf8"))
POLICY = json.load(open(os.path.join(HERE, *[".."] * 6, "🛍️products", "🦑️repo", "🔨️modules", "📚️library", "🏗️build", "🔣️policy.json"), encoding="utf8"))["hostCapacity"]


def solve(case):
    memory, total = POLICY["memory"], FIXTURE["totalMegabytes"]
    floor = max(memory["floorMinimumMegabytes"], min(memory["floorMaximumMegabytes"], total * memory["floorBasisPoints"] // 10000))
    rules = memory["pressureCharge"]
    credited = FIXTURE["compressedMegabytes"] * memory["compressedReclaimBasisPoints"] // 10000
    charge = min(credited, total * rules["maximumBasisPoints"] // 10000, case["availableMegabytes"])
    spare = case["availableMegabytes"] - charge - floor
    answer = []
    for waiter in sorted(case["waiters"], key=lambda row: (-row["waitedSeconds"], row["id"])):
        fixed, minimum = waiter["megabytes"], waiter.get("minimumMegabytes", waiter["megabytes"])
        granted = max(minimum, min(fixed, spare)) if minimum < fixed else fixed
        spare = max(0, spare - granted)
        answer.append((waiter["id"], granted))
    by_id = dict(answer)
    return [by_id[waiter["id"]] for waiter in case["waiters"]]


if __name__ == "__main__":
    print(json.dumps([solve(case) for case in FIXTURE["cases"]]))
