import json, sys

def verdict(state, i, p):
    fresh = {"identity": i["identity"], "failures": 0}
    if not i["active"] or i["identity"] is None:
        return {"state": fresh, "action": "none"}
    base = state if state["identity"] == i["identity"] else fresh
    if i.get("stalledMilliseconds") is not None and i["stalledMilliseconds"] >= p["stallMilliseconds"]:
        return {"state": fresh, "action": "restart", "reason": "stalled"}
    if i["address"] is None:
        if i["ageMilliseconds"] >= p["announceGraceMilliseconds"]:
            return {"state": fresh, "action": "restart", "reason": "silent"}
        return {"state": base, "action": "none"}
    if i["answered"] is not False:
        return {"state": {"identity": i["identity"], "failures": 0}, "action": "none"}
    failures = base["failures"] + 1
    if failures >= p["failuresToRestart"]:
        return {"state": fresh, "action": "restart", "reason": "unresponsive"}
    return {"state": {"identity": i["identity"], "failures": failures}, "action": "none"}

def progress(state, event, now, p):
    if event["stage"] not in p["stages"]:
        return {"state": dict(state), "message": None}
    ticks = state["ticks"] + 1
    ready = state["ready"] or event["stage"] == "ready"
    send = event["stage"] == "ready" or now - state["sentMs"] >= p["throttleMilliseconds"]
    sent = now if send else state["sentMs"]
    message = {"type": "progress", "entries": event.get("entries", 0), "ticks": ticks, "done": ready} if send else None
    return {"state": {"ticks": ticks, "sentMs": sent, "ready": ready}, "message": message}

doc = json.load(open(sys.argv[1], encoding="utf8"))
if len(sys.argv) > 2 and sys.argv[2] == "progress":
    pr = doc["progress"]
    print(json.dumps([progress(c["state"], c["event"], c["nowMs"], pr["policy"]) for c in pr["cases"]], ensure_ascii=False))
else:
    print(json.dumps([verdict(c["state"], c["input"], doc["policy"]) for c in doc["cases"]], ensure_ascii=False))
