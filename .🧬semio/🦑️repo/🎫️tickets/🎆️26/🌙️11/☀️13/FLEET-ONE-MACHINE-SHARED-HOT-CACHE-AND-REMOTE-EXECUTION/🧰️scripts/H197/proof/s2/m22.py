#!/usr/bin/env python3
"""Independent oracle of the shared retention order. Usage: 🐍️.py gen N SEED"""
import json, random, sys

def order(case):
    now, minimum = case["nowMs"], case["minimumAgeMs"]
    young = [c for c in case["candidates"] if now - c["createdMs"] < minimum]
    old = [c for c in case["candidates"] if now - c["createdMs"] >= minimum]
    old.sort(key=lambda c: (c["lastReadMs"], c["id"]))
    return {"eligible": [c["id"] for c in old], "guarded": sorted(c["id"] for c in young)}

def gen(n, seed):
    rnd = random.Random(seed); out = []
    for i in range(n):
        now = rnd.randint(10**10, 2 * 10**10); minimum = rnd.choice([0, 3600000, 86400000])
        cands = [{"id": "k%03d" % rnd.randint(0, 40) + str(j), "bytes": rnd.randint(0, 10**6), "createdMs": now - rnd.choice([0, 1000, minimum - 1, minimum, minimum + 1, 5 * 86400000]), "lastReadMs": now - rnd.randint(0, 10**8)} for j in range(rnd.randint(0, 12))]
        case = {"nowMs": now, "minimumAgeMs": minimum, "candidates": cands}
        case["expected"] = order(case); out.append(case)
    return out

if sys.argv[1] == "gen":
    print(json.dumps(gen(int(sys.argv[2]), int(sys.argv[3]))))
