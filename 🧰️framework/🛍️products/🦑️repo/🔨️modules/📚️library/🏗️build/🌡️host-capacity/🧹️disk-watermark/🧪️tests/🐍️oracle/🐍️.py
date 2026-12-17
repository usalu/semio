"""Independent Python implementation of the disk watermark reclaim.

Reads the authored policy and the scenarios (a free-space timeline with the
reclaims and the heavy admissions that meet it) from stdin and prints, for every
scenario, the trace of what the controller and the admission wait do, one step of
one second at a time. The TypeScript law replays the same scenarios through the
real controller with a fake clock and must produce the identical trace.
"""
import json
import sys

STEP = 1000


def rule_bytes(rule, total, align):
    if total is None or total <= 0:
        return rule["bytes"]
    return min(rule["bytes"], max(align, (total * rule["percent"]) // (100 * align) * align))


def resolve_marks(policy, platform, total, override):
    base = policy["platforms"].get(platform, policy["platforms"]["linux"])
    out = {}
    for name in ("soft", "hard", "hysteresis"):
        merged = dict(base[name])
        merged.update((override or {}).get(name, {}))
        out[name] = rule_bytes(merged, total, policy["alignBytes"])
    if out["hard"] >= out["soft"] and not override:
        out["soft"] = out["hard"] + policy["alignBytes"]
    if out["hard"] >= out["soft"]:
        raise ValueError("order")
    return {"soft": out["soft"], "hard": out["hard"], "hysteresis": out["hysteresis"], "target": out["soft"] + out["hysteresis"]}


def level_of(free, marks, previous):
    if free < marks["hard"] or (previous == "hard" and free < marks["hard"] + marks["hysteresis"]):
        return "hard"
    if free < marks["soft"] or (previous != "ok" and free < marks["target"]):
        return "soft"
    return "ok"


def cool_until(policy, level, last, now):
    if last is None or last["outcome"] == "escalated" or (level == "hard" and last["level"] == "soft"):
        return None
    rule = policy["levels"][level]
    until = last["endedMs"] + (rule["settleMilliseconds"] if last["freed"] >= policy["usefulBytes"] else rule["cooldownMilliseconds"])
    return until if now < until else None


def decide(policy, free, marks, memory, now, mode):
    level = level_of(free, marks, memory["level"])
    if level == "ok":
        return {"level": level, "action": "none"}
    running = memory["running"]
    until = cool_until(policy, level, memory["last"], now)
    if running is not None:
        if level != "hard" or mode != "enforce" or (running["level"] == "hard") or until is not None:
            return {"level": level, "action": "none"}
        reaches = running["startFree"] + running["reclaim"] >= marks["hard"] + marks["hysteresis"] and now - running["startedMs"] < policy["escalateStallMilliseconds"]
        return {"level": level, "action": "none"} if reaches else {"level": level, "action": "escalate", "start": "hard"}
    if mode == "observe":
        return {"level": level, "action": "observe", "start": level}
    if until is not None:
        return {"level": level, "action": "cool", "until": until}
    return {"level": level, "action": "start", "start": level}


def reclaim_of(policy, level, free, marks):
    rule = policy["levels"][level]
    reclaim = max(rule["minimumReclaimBytes"], marks["target"] - free)
    args = ["cache", "gc", "--reclaim=%d" % reclaim]
    if rule["areas"]:
        args.append("--area=" + ",".join(rule["areas"]))
    elif rule["excludedAreas"]:
        args.append("--except=" + ",".join(rule["excludedAreas"]))
        args.append("--within=" + str(rule["runMaximumMilliseconds"] // 1000))
    return reclaim, args


def simulate(policy, sc):
    trace = []
    total = sc["totalBytes"]
    override = sc.get("override")
    try:
        marks = resolve_marks(policy, sc["platform"], total, override)
    except ValueError:
        marks = resolve_marks(policy, sc["platform"], total, None)
    enabled = (override or {}).get("enabled", True) is not False
    mode = sc["mode"]
    has_controller = sc.get("controller", True)
    free = sc["startFreeBytes"]
    memory = {"level": "ok", "running": None, "last": None}
    running = None
    observed = None
    view_free = None
    view_enabled = True
    snapshot = None
    pending = []
    started = set()
    busy = sc.get("leaseBusy")

    def publish(t):
        nonlocal snapshot
        gc = "idle"
        if running is not None:
            gc = "running"
        elif view_free is not None and view_enabled:
            d = decide(policy, view_free, marks, memory, t, mode)
            if d["action"] == "cool":
                gc = "cooling"
        snapshot = {"atMs": t, "gc": gc, "mode": mode, "enabled": view_enabled}

    def finish(t, forced=None):
        nonlocal running, free
        job = running
        spec = sc["reclaim"][job["level"]]
        if forced is None:
            free += spec["freesBytes"]
        freed = max(0, free - job["startFree"])
        if forced is not None:
            outcome = forced
        elif spec["exitCode"] != 0:
            outcome = "failed"
        elif freed >= policy["usefulBytes"]:
            outcome = "reclaimed"
        else:
            outcome = "futile"
        memory["last"] = {"level": job["level"], "endedMs": t, "freed": freed, "outcome": outcome}
        trace.append({"atMs": t, "kind": "end", "level": job["level"], "outcome": outcome, "freedBytes": freed})
        running = None
        memory["running"] = None

    def begin(t, level, reclaim, args):
        nonlocal running
        spec = sc["reclaim"][level]
        running = {"level": level, "ends": t + spec["durationMilliseconds"], "startFree": free}
        memory["running"] = {"level": level, "startedMs": t, "startFree": free, "reclaim": reclaim}
        trace.append({"atMs": t, "kind": "start", "level": level, "reclaimBytes": reclaim, "arguments": args})

    t = 0
    while t <= sc["endMilliseconds"]:
        for change in sc.get("changes", []):
            if change["atMs"] == t:
                free += change["deltaBytes"]
        if running is not None and running["ends"] <= t:
            finish(t)
            publish(t)
        if has_controller:
            view_enabled = enabled
            view_free = free
            if enabled:
                d = decide(policy, free, marks, memory, t, mode)
                if d["level"] != memory["level"]:
                    trace.append({"atMs": t, "kind": "level", "level": d["level"]})
                memory["level"] = d["level"]
                lease_busy = busy is not None and busy[0] <= t < busy[1]
                if d["action"] == "start":
                    if not lease_busy:
                        reclaim, args = reclaim_of(policy, d["start"], free, marks)
                        begin(t, d["start"], reclaim, args)
                elif d["action"] == "escalate" and running is not None:
                    trace.append({"atMs": t, "kind": "escalate"})
                    finish(t, "escalated")
                elif d["action"] == "observe":
                    if observed != d["start"]:
                        observed = d["start"]
                        trace.append({"atMs": t, "kind": "observe", "level": d["start"]})
                if d["action"] != "observe":
                    observed = None
            else:
                memory["level"] = "ok"
            publish(t)
        adm = policy["admission"]
        due = [a for a in pending if a["next"] <= t]
        for a in sc.get("admissions", []):
            if a["atMs"] == t and a["id"] not in started:
                started.add(a["id"])
                due_new = {"id": a["id"], "need": a["needBytes"], "began": t, "waited": False, "next": t}
                pending.append(due_new)
                due.append(due_new)
        for a in due:
            result = None
            if free >= marks["hard"] + a["need"]:
                result = ("waited" if a["waited"] else "clear", None)
            else:
                state = snapshot if snapshot is not None and t - snapshot["atMs"] <= policy["state"]["staleMilliseconds"] else None
                elapsed = t - a["began"]
                if state is None:
                    result = ("no-controller", None)
                elif elapsed >= adm["maximumWaitMilliseconds"]:
                    result = ("gave-up", "timeout")
            if result is None:
                a["waited"] = True
                a["next"] = t + adm["pollMilliseconds"]
            else:
                pending.remove(a)
                row = {"atMs": t, "kind": "admission", "id": a["id"], "startedMs": a["began"], "outcome": result[0]}
                if result[1] is not None:
                    row["reason"] = result[1]
                trace.append(row)
        t += STEP
    return trace


def main():
    request = json.load(sys.stdin)
    print(json.dumps([simulate(request["policy"], scenario) for scenario in request["scenarios"]]))


if __name__ == "__main__":
    main()
