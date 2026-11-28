#!/usr/bin/env python3
"""Independent oracle of the bounded wait for a quiet partition. Usage: 🐍️.py gen N SEED"""
import json, random, sys

def run(case):
    maximum, poll, cancel = case["maximumWaitMs"], case["pollMs"], case.get("cancelAtMs")
    attempts, i = case["attempts"], 0
    while True:
        t = min(i * poll, maximum)
        if cancel is not None and t >= cancel:
            return {"kind": "cancelled", "polls": i, "waitedMs": t}
        status = attempts[i] if i < len(attempts) else "held"
        if status != "held":
            return {"kind": "retired" if status == "retired" else status, "polls": i + 1, "waitedMs": t}
        if t >= maximum:
            return {"kind": "timed-out", "polls": i + 1, "waitedMs": t}
        i += 1

def gen(n, seed):
    rnd = random.Random(seed); out = []
    for k in range(n):
        poll = rnd.choice([1, 7, 1000, 5000]); maximum = rnd.choice([0, poll, poll * 3, poll * 3 + 1, 600000])
        attempts = [rnd.choice(["held", "held", "held", "retired", "refused", "not-due"]) for _ in range(rnd.randint(0, 6))]
        case = {"name": "case %d" % k, "maximumWaitMs": maximum, "pollMs": poll, "attempts": attempts}
        if rnd.random() < 0.3: case["cancelAtMs"] = rnd.randint(0, maximum + poll)
        case["expected"] = run(case); out.append(case)
    return out

if sys.argv[1] == "gen":
    print(json.dumps(gen(int(sys.argv[2]), int(sys.argv[3]))))
