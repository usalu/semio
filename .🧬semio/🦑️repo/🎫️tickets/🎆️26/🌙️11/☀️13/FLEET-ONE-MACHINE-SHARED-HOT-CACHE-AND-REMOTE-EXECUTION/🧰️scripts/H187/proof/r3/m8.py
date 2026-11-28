#!/usr/bin/env python3
"""Independent oracle of the image unit and the online re-shard, written from the rule in words and not from the TypeScript.
Usage: 🐍️.py gen N SEED > cases.json    (random re-shard snapshots with their expected output)
       🐍️.py bound < records.json       (largest returning and smallest failing size of the measured records)"""
import json, random, sys

GIB = 2 ** 30


def reshard(case):
    unit, now = case["unitBytes"], case["nowMs"]
    actions, drains, rows = [], {}, []
    for a in case["actions"]:
        if a["kind"] != "retire" or a["fromBytes"] <= unit:
            actions.append(a)
            continue
        image = case["images"].get(a["image"])
        if image is None:
            rows.append({"image": a["image"], "purpose": a["purpose"], "state": "gone", "sinceMs": None})
            continue
        since = case["drains"].get(a["image"], now)
        drains[a["image"]] = since
        if image["holders"] > 0 or image["linked"]:
            rows.append({"image": a["image"], "purpose": a["purpose"], "state": "drain", "sinceMs": since})
        else:
            actions.append(a)
            rows.append({"image": a["image"], "purpose": a["purpose"], "state": "retire", "sinceMs": since})
    return {"actions": actions, "drains": drains, "rows": rows}


def gen(n, seed):
    rnd = random.Random(seed)
    out = []
    for i in range(n):
        unit = rnd.choice([32, 32, 16, 64]) * GIB
        actions, images, drains = [], {}, {}
        for k in range(rnd.randint(1, 6)):
            name = "p%d#%d" % (rnd.randint(0, 3), k)
            kind = rnd.choice(["keep", "grow", "shrink", "birth", "retire", "retire", "quota"])
            frm = rnd.choice([0, 1, 8, 16, 32, 33, 40, 55, 96]) * GIB
            actions.append({"kind": kind, "purpose": name.split("#")[0], "image": name, "fromBytes": frm, "toBytes": rnd.choice([0, 8, 16, 32]) * GIB})
            if rnd.random() < 0.85:
                images[name] = {"holders": rnd.choice([0, 0, 1, 3]), "linked": rnd.random() < 0.15, "usedBytes": rnd.randint(0, 40) * GIB, "capacityBytes": frm}
            if rnd.random() < 0.4:
                drains[name] = rnd.randint(0, 10 ** 9)
        for extra in range(rnd.randint(0, 2)):
            drains["stale%d" % extra] = rnd.randint(0, 10 ** 9)
        case = {"name": "seeded-%d-%d" % (seed, i), "unitBytes": unit, "nowMs": rnd.randint(10 ** 9, 2 * 10 ** 9), "actions": actions, "images": images, "drains": drains}
        case["expected"] = reshard(case)
        out.append(case)
    return out


def main():
    if sys.argv[1] == "gen":
        print(json.dumps(gen(int(sys.argv[2]), int(sys.argv[3]))))
    elif sys.argv[1] == "bound":
        rows = json.load(sys.stdin)
        working = [r["capacityBytes"] for r in rows if r["returns"]]
        failing = [r["capacityBytes"] for r in rows if not r["returns"]]
        print(json.dumps({"largestReturningBytes": max(working or [0]), "smallestFailingBytes": min(failing) if failing else None}))


main()
