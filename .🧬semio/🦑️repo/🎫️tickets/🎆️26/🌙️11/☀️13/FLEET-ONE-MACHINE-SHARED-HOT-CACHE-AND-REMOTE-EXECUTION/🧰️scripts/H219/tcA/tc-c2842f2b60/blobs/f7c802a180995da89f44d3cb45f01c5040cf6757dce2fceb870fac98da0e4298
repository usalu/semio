#!/usr/bin/env python3
"""Independent oracle of the host cache budget allocator, written from the H93 design and not from the TypeScript.
Usage: 🐍️.py gen N SEED > cases.json   (random inputs with their expected plans)
       🐍️.py plan < inputs.json > plans.json   (plans for the given inputs)"""
import json, random, sys
from fractions import Fraction

GIB = 2 ** 30
AGES = [300000, 2100000, 12600000, 54000000, 345600000, 1209600000]


def commit(u, q, pol):
    raw = u + (u * pol["headroomNum"]) // pol["headroomDen"]
    a = q["alignBytes"]
    v = max(q["floorBytes"], raw)
    return -(-v // a) * a


def plan(case):
    host, pol, ps = case["host"], case["policy"], case["purposes"]
    phys = sum(i["physicalBytes"] for q in ps for i in q["images"])
    reserve = max(pol["reserveFloorBytes"], host["totalBytes"] * pol["reserveFractionPercent"] // 100)
    budget = max(0, min(host["totalBytes"] * pol["maxSharePercent"] // 100, phys + host["freeBytes"] - reserve))
    used = {q["name"]: sum(q["buckets"]) for q in ps}
    before = dict(used)
    byname = {q["name"]: q for q in ps}
    left = {(q["name"], b): q["buckets"][b] for q in ps for b in range(1, 6)}

    def total():
        return sum(commit(used[n], byname[n], pol) for n in byname) if ps else 0

    order = sorted(left, key=lambda k: (-Fraction(AGES[k[1]], byname[k[0]]["costMsPerGiB"]), k[0], -k[1]))
    evict = []
    hn, hd = pol["headroomNum"], pol["headroomDen"]
    for key in order:
        name, b = key
        while total() > budget and left[key] > 0:
            deficit = total() - budget
            e = min(left[key], max(byname[name]["alignBytes"], -(-(deficit * hd) // (hd + hn))))
            left[key] -= e
            used[name] -= e
            if evict and evict[-1][0] == name and evict[-1][1] == b:
                evict[-1][2] += e
            else:
                evict.append([name, b, e])
    after = total()
    commits = {n: commit(used[n], byname[n], pol) for n in byname}
    extra = {n: max(0, commit(max(byname[n]["peakBytes"], used[n]), byname[n], pol) - commits[n]) for n in byname}
    se = sum(extra.values())
    spare = max(0, budget - after)
    target = {}
    for n in byname:
        if se == 0 or spare == 0:
            target[n] = commits[n]
        else:
            share = extra[n] if se <= spare else (spare * extra[n]) // se
            a = byname[n]["alignBytes"]
            target[n] = commits[n] + (min(share, extra[n]) // a) * a
    actions, outp = [], []
    for q in ps:
        n = q["name"]
        if q["imageless"]:
            actions.append(["quota", n, "-", before[n], target[n]])
            outp.append((n, before[n], used[n], commits[n], target[n], []))
            continue
        a = q["alignBytes"]
        scap = (pol["imageCapBytes"] * pol["shardFillNum"] // pol["shardFillDen"]) // a * a
        k = max(1, -(-target[n] // scap))
        units = target[n] // a
        sizes = [(units // k + (1 if j < units % k else 0)) * a for j in range(k)]
        outp.append((n, before[n], used[n], commits[n], target[n], sizes))
        imgs = sorted(q["images"], key=lambda i: i["id"])
        actions += [["retire", n, i["id"], i["capacityBytes"], 0] for i in imgs if i["capacityBytes"] > pol["imageCapBytes"]]
        fit = [i for i in imgs if i["capacityBytes"] <= pol["imageCapBytes"]]
        for j, s in enumerate(sizes):
            if j >= len(fit):
                actions.append(["birth", n, "%s#%d" % (n, j), 0, s])
                continue
            im = fit[j]
            c = im["capacityBytes"]
            if s > c:
                actions.append(["grow", n, im["id"], c, s])
            elif im["unmappable"] and c * 2 > s * 3 and c - s >= 2 * a:
                actions.append(["shrink", n, im["id"], c, s])
            else:
                actions.append(["keep", n, im["id"], c, c])
        actions += [["retire", n, i["id"], i["capacityBytes"], 0] for i in fit[len(sizes):]]
    return {
        "budgetBytes": budget, "reserveBytes": reserve, "physicalNowBytes": phys,
        "unmet": after > budget, "deficitBytes": max(0, after - budget),
        "evictions": [{"purpose": e[0], "bucket": e[1], "bytes": e[2]} for e in evict],
        "purposes": [{"name": o[0], "usedBeforeBytes": o[1], "usedAfterBytes": o[2], "commitBytes": o[3], "targetBytes": o[4], "shards": o[5]} for o in outp],
        "actions": [{"kind": x[0], "purpose": x[1], "image": x[2], "fromBytes": x[3], "toBytes": x[4]} for x in actions],
    }


def policy(cap=32 * GIB):
    return {"reserveFloorBytes": 10 * GIB, "reserveFractionPercent": 8, "maxSharePercent": 60, "headroomNum": 1,
            "headroomDen": 4, "imageCapBytes": cap, "shardFillNum": 7, "shardFillDen": 8}


def gen(n, seed):
    rnd = random.Random(seed)
    names = ["r", "d", "g", "l", "n", "o", "p", "t", "cas"]
    cases = []
    for c in range(n):
        cap = rnd.choice([32, 64, 128]) * GIB
        total = rnd.choice([64, 128, 228, 460, 926, 2000]) * GIB
        ps = []
        for name in rnd.sample(names, rnd.randint(1, 9)):
            align = rnd.choice([64 * 2 ** 20, 256 * 2 ** 20, GIB])
            scale = rnd.choice([GIB // 8, GIB, 4 * GIB, 20 * GIB])
            buckets = [rnd.randint(0, 3) * rnd.randint(0, 10) * scale // 10 // 4096 * 4096 for _ in range(6)]
            if rnd.random() < 0.15:
                buckets = [0] * 6
            imageless = name == "cas" or rnd.random() < 0.03
            imgs = []
            if not imageless:
                for k in range(rnd.randint(0, 3)):
                    capimg = rnd.randint(1, 120) * GIB
                    u = rnd.randint(0, capimg // 2)
                    imgs.append({"id": "%s%d" % (name, k), "capacityBytes": capimg, "usedBytes": u,
                                 "physicalBytes": u + rnd.randint(0, u // 3 + 1), "unmappable": capimg <= cap and rnd.random() < 0.8})
            ps.append({"name": name, "floorBytes": rnd.choice([0, 64 * 2 ** 20, GIB, 4 * GIB]), "alignBytes": align,
                       "costMsPerGiB": rnd.choice([1, 10, 1000, 30000, 120000, 600000, 1000000]),
                       "peakBytes": sum(buckets) * rnd.choice([1, 1, 2]), "imageless": imageless, "buckets": buckets, "images": imgs})
        free = rnd.choice([0, 3 * GIB, 12 * GIB, 40 * GIB, total // 3, total // 2])
        cases.append({"host": {"totalBytes": total, "freeBytes": free}, "policy": policy(cap), "purposes": ps})
    return [{"input": c, "expected": plan(c)} for c in cases]


BOUNDS = [600000, 3600000, 21600000, 86400000, 604800000]


def bucket_of(age):
    for b, bound in enumerate(BOUNDS):
        if age <= bound:
            return b
    return 5


def victims(case):
    now, evs, cyc, cands = case["nowMs"], case["evictions"], case["cycleBytes"], case["candidates"]
    order, planned, minb = [], {}, {}
    for e in evs:
        if e["purpose"] not in planned:
            order.append(e["purpose"])
            planned[e["purpose"]] = 0
            minb[e["purpose"]] = 5
        planned[e["purpose"]] += e["bytes"]
        minb[e["purpose"]] = min(minb[e["purpose"]], e["bucket"])
    out, freed, short, target_of = [], {}, {}, {}
    for p in order:
        target = planned[p] if p not in cyc else min(planned[p], cyc[p])
        target_of[p] = target
        pool = sorted((c for c in cands if c["purpose"] == p and bucket_of(max(0, now - c["lastUseMs"])) >= minb[p]), key=lambda c: (c["lastUseMs"], c["id"]))
        got = 0
        for c in pool:
            if got >= target:
                break
            out.append({"purpose": p, "id": c["id"], "bytes": c["bytes"], "bucket": bucket_of(max(0, now - c["lastUseMs"])), "lastUseMs": c["lastUseMs"]})
            got += c["bytes"]
        freed[p] = got
        short[p] = max(0, target - got)
    return {"victims": out, "plannedBytes": target_of, "freedBytes": freed, "shortBytes": short}


def steps(case):
    pl, now = case["plan"], case["nowMs"]
    imgs, allowed = case["images"], case["allowed"]
    free = case["hostFreeBytes"]
    reserve = pl["reserveBytes"]
    acts = [a for a in pl["actions"] if a["kind"] in ("grow", "shrink", "birth", "retire")]
    evict_purposes = []
    for e in pl["evictions"]:
        if e["purpose"] not in evict_purposes:
            evict_purposes.append(e["purpose"])
    seq = [("grow", a) for a in acts if a["kind"] == "grow"]
    seq += [("evict", p) for p in evict_purposes]
    seq += [("shrink", a) for a in acts if a["kind"] == "shrink"]
    seq += [("birth", a) for a in acts if a["kind"] == "birth"]
    seq += [("retire", a) for a in acts if a["kind"] == "retire"]
    out, runs = [], 0
    births = {}
    for i, (kind, a) in enumerate(seq):
        if kind == "evict":
            tot = sum(e["bytes"] for e in pl["evictions"] if e["purpose"] == a)
            out.append({"index": i, "kind": "evict", "purpose": a, "image": "-", "fromBytes": 0, "toBytes": tot, "verdict": "run", "reason": "", "after": []})
            continue
        step = {"index": i, "kind": kind, "purpose": a["purpose"], "image": a["image"], "fromBytes": a["fromBytes"], "toBytes": a["toBytes"], "verdict": "run", "reason": "", "after": []}
        st = imgs.get(a["image"])
        existing = kind != "birth"
        after = []
        if kind == "retire":
            after = [s["index"] for s in out if s["kind"] == "birth" and s["purpose"] == a["purpose"]]
        step["after"] = after
        if not allowed.get(a["purpose"], False):
            step["verdict"], step["reason"] = "defer", "refused"
        elif not case["betweenStages"]:
            step["verdict"], step["reason"] = "defer", "stage-running"
        elif existing and st is None:
            step["verdict"], step["reason"] = "skip", "absent"
        elif existing and st["holders"] > 0:
            step["verdict"], step["reason"] = "defer", "held"
        elif kind == "retire" and st["linked"]:
            step["verdict"], step["reason"] = "defer", "linked"
        elif st is not None and st["lastActionAtMs"] is not None and now - st["lastActionAtMs"] < case["cooldownMs"]:
            step["verdict"], step["reason"] = "defer", "cooldown"
        elif kind == "birth" and any(
            imgs.get(r["image"]) is not None and (imgs[r["image"]]["holders"] > 0 or imgs[r["image"]]["linked"] or (imgs[r["image"]]["lastActionAtMs"] is not None and now - imgs[r["image"]]["lastActionAtMs"] < case["cooldownMs"]))
            for r in acts if r["kind"] == "retire" and r["purpose"] == a["purpose"]
        ):
            step["verdict"], step["reason"] = "defer", "retire-blocked"
        elif kind in ("grow", "birth") and free - (a["toBytes"] - a["fromBytes"]) < reserve:
            step["verdict"], step["reason"] = "defer", "no-room"
        elif kind == "retire" and any(s["verdict"] != "run" for s in out if s["index"] in after):
            step["verdict"], step["reason"] = "defer", "births-pending"
        elif runs >= case["maximumActions"]:
            step["verdict"], step["reason"] = "defer", "cycle-limit"
        if step["verdict"] == "run":
            runs += 1
            if kind in ("grow", "birth"):
                free -= a["toBytes"] - a["fromBytes"]
        out.append(step)
    return out


def gen_victims(n, seed):
    rnd = random.Random(seed)
    cases = []
    for _ in range(n):
        now = 10 ** 12
        purposes = rnd.sample(["r", "d", "g", "p", "t", "cas"], rnd.randint(1, 4))
        evs, cyc, cands = [], {}, []
        for p in purposes:
            for b in sorted(rnd.sample([1, 2, 3, 4, 5], rnd.randint(1, 3)), reverse=True):
                evs.append({"purpose": p, "bucket": b, "bytes": rnd.randint(1, 40) * 2 ** 26})
            if rnd.random() < 0.4:
                cyc[p] = rnd.randint(1, 30) * 2 ** 26
            for k in range(rnd.randint(0, 25)):
                age = int(rnd.choice([1, 20, 90, 600, 5000, 60000, 900000]) * rnd.random() * 1000 * 60) + 1
                cands.append({"purpose": p, "id": "%s-%d" % (p, k), "bytes": rnd.randint(1, 12) * 2 ** 26, "lastUseMs": max(0, now - age)})
        case = {"nowMs": now, "evictions": evs, "cycleBytes": cyc, "candidates": cands}
        cases.append({"input": case, "expected": victims(case)})
    return cases


def gen_steps(n, seed):
    rnd = random.Random(seed)
    cases = []
    for _ in range(n):
        inputs = gen(1, rnd.randint(0, 10 ** 6))[0]
        pl = inputs["expected"]
        names = sorted({a["image"] for a in pl["actions"] if a["kind"] in ("grow", "shrink", "retire", "birth")})
        now = 10 ** 12
        images = {}
        for name in names:
            if rnd.random() < 0.9:
                images[name] = {"holders": rnd.choice([0, 0, 0, 1, 3]), "linked": rnd.random() < 0.1, "lastActionAtMs": rnd.choice([None, None, now - 10 ** 6, now - 10 ** 8])}
        allowed = {p["name"]: rnd.random() < 0.9 for p in pl["purposes"]}
        case = {"plan": pl, "nowMs": now, "betweenStages": rnd.random() < 0.85, "hostFreeBytes": rnd.choice([0, 20, 40, 120, 400]) * 2 ** 30, "allowed": allowed, "images": images, "cooldownMs": 1800000, "maximumActions": rnd.choice([1, 2, 4, 50])}
        cases.append({"input": case, "expected": steps(case)})
    return cases


if __name__ == "__main__":
    if sys.argv[1] == "gen":
        json.dump(gen(int(sys.argv[2]), int(sys.argv[3])), sys.stdout, separators=(",", ":"))
    elif sys.argv[1] == "gen-victims":
        json.dump(gen_victims(int(sys.argv[2]), int(sys.argv[3])), sys.stdout, separators=(",", ":"))
    elif sys.argv[1] == "gen-steps":
        json.dump(gen_steps(int(sys.argv[2]), int(sys.argv[3])), sys.stdout, separators=(",", ":"))
    elif sys.argv[1] == "victims":
        json.dump([victims(c) for c in json.load(sys.stdin)], sys.stdout, separators=(",", ":"))
    elif sys.argv[1] == "steps":
        json.dump([steps(c) for c in json.load(sys.stdin)], sys.stdout, separators=(",", ":"))
    elif sys.argv[1] == "plan":
        json.dump([plan(c) for c in json.load(sys.stdin)], sys.stdout, separators=(",", ":"))
