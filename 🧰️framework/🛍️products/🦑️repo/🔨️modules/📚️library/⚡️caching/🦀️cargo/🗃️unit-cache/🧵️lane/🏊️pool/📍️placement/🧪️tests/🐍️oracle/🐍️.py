import json, sys

d = json.load(sys.stdin)
p, c = d["policy"], d["cases"]


def capacity(i):
    avail = max(0, min(i["hostFreeBytes"] - i["hostKeepBytes"], i["hostFreeBytes"] * i["reservePercent"] // 100))
    fitted = min(i["wantedBytes"], avail - avail % i["alignBytes"])
    if fitted > 0 and fitted >= max(min(p["minimumBirthBytes"], i["wantedBytes"]), min(i.get("requiredBytes", 0), i["wantedBytes"])):
        return {"kind": "fit", "capacityBytes": fitted}
    return {"kind": "short", "availableBytes": avail, "hostFreeBytes": i["hostFreeBytes"], "reserveBytes": i["hostFreeBytes"] - avail, "requiredBytes": max(min(p["minimumBirthBytes"], i["wantedBytes"]), min(i.get("requiredBytes", 0), i["wantedBytes"])), "desiredBytes": i["wantedBytes"], "fittedBytes": fitted}


def verdict(i):
    if not i["fresh"] or i["outcome"] not in ("refused", "failed"):
        return "enter"
    return "wait" if i["outcome"] == "refused" or i["waitedMilliseconds"] < p["birthWaitMilliseconds"] else "fail"


def aside(i):
    if not i["asideExists"]:
        return "none"
    return "complete" if i["imageReady"] else "restore"


def pick(i):
    r = p["relocation"]
    own_id = i.get("own")
    pressure = i.get("pressure", False)

    def unused(l):
        return not (l["inShard"] or l["aside"] or l["live"] or l["claimed"])

    own = [l for l in i["lanes"] if l["id"] == own_id and unused(l)]
    others = [l for l in i["lanes"] if l["id"] != own_id and unused(l) and (pressure or not l["queued"])
              and l["bytes"] >= r["minimumLaneBytes"] and i["nowMs"] - l["lastUsedMs"] >= r["idleMilliseconds"]]
    others.sort(key=lambda l: (-l["bytes"], l["id"]))
    room = max(0, i["hostFreeBytes"] - i["hostKeepBytes"])
    out, taken = [], 0
    for l in own + others:
        is_own = l["id"] == own_id
        if not is_own and taken >= r["maximumPerPass"]:
            break
        size = max(l["bytes"], r["minimumLaneBytes"] if is_own else 0)
        need = -(-size * (10000 + r["hostMarginBasisPoints"]) // 10000)
        if need <= room:
            out.append(l["id"])
            room -= need
            if not is_own:
                taken += 1
    return out


def home(i):
    missing = max(0, i["hardBytes"] + i["needBytes"] - (i["freeBytes"] - i["aheadBytes"]))
    return {"short": missing > 0, "missingBytes": missing}


def image(i):
    idle = [l for l in i["lanes"] if l.get("workspace") == i["workspace"] and not l["claimed"]]
    if not idle:
        return p["images"]["host"]
    best = sorted(idle, key=lambda l: (-l["lastUsedMs"], l["id"]))[0]
    return p["images"]["home"] + p["images"]["separator"] + best["id"] if best["inShard"] else p["images"]["home"]


def projected(i):
    pr = -(-i["projectedBytes"] * (10000 + p["projection"]["headroomBasisPoints"]) // 10000) if i.get("projectedBytes") is not None else 0
    most = max(i.get("minimumFreeBytes") or 0, pr)
    return most if most > 0 else None


def host_ahead(i):
    me = i["self"]
    total = 0
    for r in i["rows"]:
        if r["id"] != me["id"] and r["image"] != me["image"] and (r["atMs"], r["id"]) < (me["atMs"], me["id"]):
            total += max(0, r["projectedBytes"] - r.get("observedBytes", 0))
    return total


def fit(i):
    usable = i["maximumBytes"] - p["fit"]["containerOverheadBytes"]
    if i["needBytes"] <= i["freeBytes"]:
        return "fit"
    return "oversize" if i["needBytes"] > usable else "move"


json.dump({k: [f(r["input"]) for r in c[k]] for k, f in
           (("capacity", capacity), ("verdict", verdict), ("aside", aside), ("pick", pick), ("image", image), ("home", home), ("projected", projected), ("hostAhead", host_ahead), ("fit", fit))}, sys.stdout)
