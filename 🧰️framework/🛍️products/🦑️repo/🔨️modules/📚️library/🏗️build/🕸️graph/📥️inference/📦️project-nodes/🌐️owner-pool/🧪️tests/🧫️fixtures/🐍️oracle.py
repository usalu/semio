import hashlib, json, math, sys

def clamp(v, lo, hi):
    return max(lo, min(hi, v))

def sizing(case, p):
    h = case["host"]
    total = h["totalMegabytes"]
    floor = floor_of(total, p)
    cm = case["childMegabytes"]
    fg = h["foreground"]
    ask = fg.get("ask")
    waiting = fg["waiting"]
    forecast = min(fg["unrealizedMegabytes"], total * p["ownHoldShareBasisPoints"] // 10000)
    hold = forecast + fg.get("retainedUnrealizedMegabytes", 0)
    room_now = h["availableMegabytes"] - floor - hold
    room_drained = room_now + case["children"] * cm
    def startable(queue):
        ahead = 0
        for waiter in queue:
            yield waiter, ahead + waiter["megabytes"]
            if waiter.get("top", False):
                ahead += waiter["megabytes"]
                if ahead > room_drained:
                    return
    reachable = list(startable(waiting))
    claimed = 0
    for waiter, _ in reachable:
        if claimed + waiter["megabytes"] <= room_drained:
            claimed += waiter["megabytes"]
    asked = ask["megabytes"] if ask is not None else 0
    held = hold + claimed + (asked if asked <= room_drained else max(0, room_drained) if ask is not None and ask.get("named") else 0)
    spare = h["availableMegabytes"] - floor - held
    swap = h["swapOutMegabytesPerSecond"] if h["swapOutMegabytesPerSecond"] is not None else 0
    def limit(kind, children):
        return {"limit": kind, "needMegabytes": cm, "freeMegabytes": max(0, spare - max(0, children - case["children"]) * cm), "heldMegabytes": held, "floorMegabytes": floor}
    lo, hi = h["totalMegabytes"] * p["swapActiveBasisPointsPerSecond"] / 10000, h["totalMegabytes"] * p["swapOutBasisPointsPerSecond"] / 10000
    share = 1 if h["swapOutMegabytesPerSecond"] is None or swap < lo else max(0, (hi - swap) / (hi - lo))
    cap = math.floor(case["children"] * share)
    if h["pressure"] == "critical" or (share < 1 and cap < 1):
        return {"children": 0, "reason": "pressure", "limit": limit("pressure", 0)}
    if ask is not None and ask["alone"]:
        return {"children": 0, "reason": "waiting", "limit": limit("waiting", 0)}
    idle = h.get("idleCores")
    cores_short = idle is None or (idle < 1 and idle + case["children"] >= 1)
    children_block = any(
        waiter["waitedMilliseconds"] >= p["yieldAfterMilliseconds"] and room_now < least <= room_drained
        for waiter, least in reachable)
    cores_held = cores_short and max((w["waitedMilliseconds"] for w in waiting), default=0) >= p["yieldAfterMilliseconds"] and sum(w["megabytes"] for w in waiting) <= room_now
    feeds = fg.get("feedsRead", False)
    if (children_block or cores_held) and not feeds:
        return {"children": 0, "reason": "waiting", "limit": limit("waiting", 0)}
    own_waits = [least for waiter, least in reachable if waiter["waitedMilliseconds"] > 0 and room_now < least <= total - floor]
    if own_waits and not feeds:
        fitting = [n for n in range(min([case["children"], p["maximumChildren"]] + ([cap] if share < 1 else [])) + 1) if (case["children"] - n) * cm + spare >= 0]
        return {"children": max(fitting, default=0), "reason": "nothing-fits", "starts": False, "limit": {**limit("memory", 0), "freeMegabytes": 0, "heldMegabytes": max(held, h["availableMegabytes"] - floor)}}
    reserved = math.ceil(h["cores"] * p["foregroundCoreShareBasisPoints"] / 10000) if waiting else 0
    minimum = max(1, math.ceil(h["cores"] * p["minimumShareBasisPoints"] / 10000))
    booked = max(0, h["cores"] - fg["cpu"] - reserved)
    by_cores = (case["children"] + math.floor(max(0, idle - reserved)) if waiting else h["cores"]) if idle is not None else (booked if waiting else max(booked, minimum))
    external = 0 if h["load"] is None else max(0, h["load"] - case["children"])
    by_load = max(minimum, math.floor(h["cores"] * p["loadCeilingBasisPointsPerCore"] / 10000 - external) if idle is None else case["children"] + math.floor(idle))
    by_memory = case["children"] + math.floor(spare / max(1, cm))
    bounds = [by_cores, by_load, by_memory, p["maximumChildren"]] + ([cap] if share < 1 else [])
    children = min(bounds)
    if h["pressure"] == "warn":
        children = min(children, max(1, case["children"]))
    wanted = min(h["cores"], p["maximumChildren"])
    if by_memory <= min(by_cores, by_load):
        kind = "memory"
    else:
        kind = "load" if by_load < by_cores else "cores"
    if children < 1:
        if by_memory < 1:
            return {"children": 0, "reason": "nothing-fits", "limit": limit(kind, 0)}
        return {"children": 1, "reason": "yielding", "limit": limit(kind, 1)}
    if children < wanted:
        return {"children": children, "reason": "nothing-fits" if kind == "memory" else "yielding", "limit": limit(kind, children)}
    return {"children": children, "reason": None, "limit": limit("none", children)}

def target(case, p):
    row = sizing(case, p)
    return {"children": row["children"], "reason": row["reason"]}

def limits(total, p):
    return {"recycleMegabytes": clamp(total * p["childRecycleShareBasisPoints"] // 10000, p["childRecycleMinimumMegabytes"], p["childRecycleMaximumMegabytes"]),
            "hardMegabytes": max(p["childHardMinimumMegabytes"], total * p["childHardShareBasisPoints"] // 10000)}

def child_megabytes(samples, p, live=()):
    recent = sorted([s for s in samples if s > 0][-p["peakSamples"]:] + [s for s in live if s > 0])
    if not recent:
        return p["childMegabytesDefault"]
    return math.ceil(recent[max(0, math.ceil(len(recent) * p["peakPercentile"] / 100) - 1)] * (100 + p["peakMarginPercent"]) / 100)

def floor_of(total, p):
    return clamp(total * p["floorShareBasisPoints"] // 10000, p["floorMinimumMegabytes"], p["floorMaximumMegabytes"])

def price(case, p):
    samples, live = case["samples"], case.get("live", [])
    measured = child_megabytes(samples, p, live)
    if len([s for s in samples if s > 0]) >= p["priceSamplesMinimum"]:
        return {"megabytes": measured, "measured": True}
    room = case["total"] - floor_of(case["total"], p)
    assumed = min(max(p["childMegabytesDefault"], case.get("remembered", 0)), room * p["priceRoomShareBasisPoints"] // 10000)
    seen = measured if any(s > 0 for s in [*samples, *live]) else 0
    if case.get("children") == 0 and "remembered" in case and max(case["remembered"], seen) < assumed:
        return {"megabytes": max(case["remembered"], seen), "measured": False, "own": True}
    return {"megabytes": max(assumed, seen), "measured": False}

def remembered(record, now, hard, p):
    if not isinstance(record, dict) or record.get("version") != 1:
        return None
    value, samples, age = record["childMegabytes"], record["samples"], now - record["measuredMs"]
    fresh = 0 <= age <= p["priceMaximumAgeMilliseconds"]
    return value if fresh and samples >= p["priceSamplesMinimum"] and 0 < value <= hard else None

def keep(case, now, hard, p):
    count = len([s for s in case["samples"] if s > 0])
    if count < p["priceSamplesMinimum"]:
        return None
    return {"version": 1, "childMegabytes": min(child_megabytes(case["samples"], p), hard), "samples": count, "measuredMs": now}

def recycle(case, p):
    return case["rss"] > case["recycleMegabytes"] and case["rss"] >= case["readyRss"] + p["recycleGrowthMegabytes"]

def seed(text):
    return int(hashlib.sha256(text.encode("utf8")).hexdigest()[:8], 16)

def mulberry(state):
    state = (state + 0x6D2B79F5) & 0xFFFFFFFF
    t = state
    t = ((t ^ (t >> 15)) * (t | 1)) & 0xFFFFFFFF
    t ^= (t + (((t ^ (t >> 7)) * (t | 61)) & 0xFFFFFFFF)) & 0xFFFFFFFF
    return ((t ^ (t >> 14)) & 0xFFFFFFFF) / 4294967296, state

def walk(case):
    state = seed(case["puller"])
    out = []
    for _ in range(case["draws"]):
        v, state = mulberry(state)
        out.append(int(v * case["n"]))
    return out

doc = json.load(open(sys.argv[1], encoding="utf8"))
p = doc["policy"]
print(json.dumps({
    "target": [target(c, p) for c in doc["target"]],
    "starts": [sizing(c, p).get("starts", True) for c in doc["target"]],
    "limit": [sizing(c, p)["limit"] for c in doc["target"]],
    "limits": [limits(c["total"], p) for c in doc["limits"]],
    "price": [price(c, p) for c in doc["price"]],
    "remembered": [remembered(c["record"], doc["clock"], doc["hardMegabytes"], p) for c in doc["remembered"]],
    "keep": [keep(c, doc["clock"], doc["hardMegabytes"], p) for c in doc["keep"]],
    "childMegabytes": [child_megabytes(c["samples"], p, c.get("live", [])) for c in doc["childMegabytes"]],
    "recycle": [recycle(c, p) for c in doc["recycle"]],
    "walk": [walk(c) for c in doc["walk"]],
}, ensure_ascii=False))
