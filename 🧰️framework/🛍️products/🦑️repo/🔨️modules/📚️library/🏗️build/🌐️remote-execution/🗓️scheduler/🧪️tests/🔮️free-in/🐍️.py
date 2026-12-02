import json,sys

fixture=json.load(open(sys.argv[1]))
requester=next(m for m in fixture["machines"] if m["origin"]==fixture["requester"])
identity=("Arch","OSFamily","semio-toolchain","semio-target")
required=[p for p in requester["properties"] if p.split("=")[0] in identity]+["semio-checkout-test=1"]
need=fixture["need"]

def compatible(m):
    return m["origin"]!=requester["origin"] and all(p in m["properties"] for p in required)

def short(m):
    if not compatible(m) or m["draining"] or not m["reported"]:
        return None
    if m["load"]*1000>=m["cores"]*1500 or m["pressure"]=="critical":
        return None
    if m["swapOutMegabytesPerSecond"] is not None and m["swapOutMegabytesPerSecond"]*10000>=m["totalMegabytes"]*10:
        return None
    room=m["availableMegabytes"]-m["floorMegabytes"]
    missing=need-room
    if m["pressure"]=="warn" and need>1024 and missing<1024:
        missing=need+1024-room
    return max(0,missing)

def free_in(case):
    best=None
    for m in fixture["machines"]:
        missing=short(m)
        if missing is None:
            continue
        full=m["running"]>=m["concurrency"]
        if missing<=0 and not full:
            continue
        ends=sorted((max(0,r["expectedMs"]-r["elapsedMs"]),r["megabytes"]) for r in case["runs"].get(m["origin"],[]) if r["expectedMs"] is not None)
        freed=0
        for count,(at,megabytes) in enumerate(ends,1):
            freed+=megabytes
            if freed>=missing and count>=(1 if full else 0):
                best=at if best is None else min(best,at)
                break
    return best

print(json.dumps({c["name"]:free_in(c) for c in fixture["cases"]},ensure_ascii=False))
