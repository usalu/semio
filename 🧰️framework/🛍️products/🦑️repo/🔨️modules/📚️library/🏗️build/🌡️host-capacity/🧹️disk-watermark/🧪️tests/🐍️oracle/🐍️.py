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
        if level != "hard" or mode != "enforce" or (running["scope"] == "host" and running["level"] == "hard") or until is not None:
            return {"level": level, "action": "none"}
        frees = running["scope"] in ("host", "compact")
        reaches = frees and running["startFree"] + running["reclaim"] >= marks["hard"] + marks["hysteresis"] and now - running["startedMs"] < policy["escalateStallMilliseconds"]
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


def scaled(rule, total):
    if total is None or total <= 0:
        return rule["maximumBytes"]
    return min(rule["maximumBytes"], max(rule["minimumBytes"], total * rule["basisPoints"] // 10000))


def lookahead_of(policy, free, images, total=None):
    rule = policy["floor"]
    if free >= scaled(rule["engageBelow"], total):
        return 0
    outstanding = sum(max(0, i["capacity"] - i["alloc"]) for i in images)
    return min(scaled(rule["lookaheadMaximum"], total), outstanding * rule["lookaheadSharePercent"] // 100)


def image_marks(policy, capacity, override):
    out = {}
    for name in ("soft", "hard", "hysteresis"):
        merged = dict(policy["images"][name])
        merged.update(((override or {}).get("images") or {}).get(name, {}))
        out[name] = rule_bytes(merged, capacity, policy["alignBytes"])
    if out["hard"] >= out["soft"] and not (override or {}).get("images"):
        out["soft"] = out["hard"] + policy["alignBytes"]
    if out["hard"] >= out["soft"]:
        raise ValueError("order")
    return {"soft": out["soft"], "hard": out["hard"], "hysteresis": out["hysteresis"], "target": out["soft"] + out["hysteresis"]}


def reclaimable(image):
    return max(0, image["alloc"] - (image["capacity"] - image["free"]))


def partition_of(image):
    return image.get("partition", image["id"])


def decide_images(policy, images, marks_of, levels, last, host_level, host_free, host_soft, running, now, mode):
    new_levels = {}
    pressed = []

    def cooling(key, level):
        entry = last.get(key)
        if entry is None or entry["outcome"] == "escalated":
            return False
        rule = policy["levels"][level]
        wait = rule["settleMilliseconds"] if entry["freed"] >= policy["usefulBytes"] else rule["cooldownMilliseconds"]
        return now < entry["endedMs"] + wait

    for image in images:
        level = level_of(image["free"], marks_of(image), levels.get(image["id"], "ok"))
        new_levels[image["id"]] = level
        if level != "ok":
            pressed.append((image, level))
    if running or mode != "enforce":
        return new_levels, None
    pressed.sort(key=lambda row: (0 if row[1] == "hard" else 1, row[0]["free"], row[0]["id"]))
    for image, level in pressed:
        marks = marks_of(image)
        if level == "hard" and image["id"] in policy["images"]["growTargets"] and "partition" not in image and host_free - max(0, marks["target"] - image["free"]) >= host_soft and not cooling("grow:" + image["id"], "hard"):
            return new_levels, {"scope": "grow", "image": image["id"], "level": "hard"}
        if not cooling("image:" + partition_of(image), level):
            return new_levels, {"scope": "image", "image": image["id"], "level": level}
    if host_level != "ok":
        minimum = policy["images"]["compactMinimumBytes"]
        percent = policy["images"]["compactMinimumPercent"]
        due = [i for i in images if reclaimable(i) >= minimum and reclaimable(i) * 100 >= i["alloc"] * percent and not cooling("compact:" + partition_of(i), host_level)]
        due.sort(key=lambda i: (-reclaimable(i), i["id"]))
        if due:
            return new_levels, {"scope": "compact", "image": due[0]["id"], "level": host_level}
    return new_levels, None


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
    images = [dict({"id": i["id"], "capacity": i["capacityBytes"], "free": i["startFreeBytes"], "alloc": i["startAllocatedBytes"]}, **({"partition": i["partition"]} if "partition" in i else {})) for i in sc.get("images", [])]
    image_levels = {}
    image_last = {}
    memory = {"level": "ok", "running": None, "last": None}
    running = None
    observed = None
    view_free = None
    view_enabled = True
    snapshot = None
    pending = []
    started = set()
    busy = sc.get("leaseBusy")

    def image_marks_of(image):
        try:
            return image_marks(policy, image["capacity"], override)
        except ValueError:
            return image_marks(policy, image["capacity"], None)

    def find(image_id):
        return next(i for i in images if i["id"] == image_id)

    def measure(job):
        if job["scope"] in ("image", "grow"):
            return find(job["image"])["free"]
        return free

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
        spec = sc["reclaim"][job["scope"] if job["scope"] != "host" else job["level"]]
        if forced is None:
            if job["scope"] == "host":
                free += spec["freesBytes"]
            elif job["scope"] in ("image", "grow"):
                find(job["image"])["free"] += spec["freesBytes"]
            else:
                free += spec["hostFreesBytes"]
                find(job["image"])["alloc"] -= spec["hostFreesBytes"]
        freed = max(0, measure(job) - job["startMeasure"])
        if forced is not None:
            outcome = forced
        elif spec["exitCode"] != 0:
            outcome = "failed"
        elif freed >= policy["usefulBytes"]:
            outcome = "reclaimed"
        else:
            outcome = "futile"
        if job["scope"] == "host":
            memory["last"] = {"level": job["level"], "endedMs": t, "freed": freed, "outcome": outcome}
        else:
            image_last[job["key"]] = {"endedMs": t, "freed": freed, "outcome": outcome}
        row = {"atMs": t, "kind": "end", "level": job["level"], "outcome": outcome, "freedBytes": freed}
        if job["scope"] != "host":
            row["scope"] = job["scope"]
            row["image"] = job["image"]
        trace.append(row)
        running = None
        memory["running"] = None

    def begin(t, job, reclaim, args):
        nonlocal running
        spec = sc["reclaim"][job["scope"] if job["scope"] != "host" else job["level"]]
        job["ends"] = t + spec["durationMilliseconds"]
        job["startMeasure"] = measure(job)
        job["key"] = "host" if job["scope"] == "host" else job["scope"] + ":" + (job["image"] if job["scope"] == "grow" else partition_of(find(job["image"])))
        running = job
        memory["running"] = {"level": job["level"], "scope": job["scope"], "startedMs": t, "startFree": job["startMeasure"], "reclaim": reclaim}
        row = {"atMs": t, "kind": "start", "level": job["level"], "reclaimBytes": reclaim, "arguments": args}
        if job["scope"] != "host":
            row["scope"] = job["scope"]
            row["image"] = job["image"]
        trace.append(row)

    t = 0
    while t <= sc["endMilliseconds"]:
        for change in sc.get("changes", []):
            if change["atMs"] == t:
                free += change["deltaBytes"]
        for change in sc.get("imageChanges", []):
            if change["atMs"] == t:
                find(change["id"])["free"] += change["deltaBytes"]
        if running is not None and running["ends"] <= t:
            finish(t)
            publish(t)
        if has_controller:
            mark = len(trace)
            view_enabled = enabled
            lookahead = lookahead_of(policy, free, images, total)
            judged = max(0, free - lookahead)
            view_free = judged
            if enabled:
                d = decide(policy, judged, marks, memory, t, mode)
                lead = []
                if d["level"] != memory["level"]:
                    lead.append({"atMs": t, "kind": "level", "level": d["level"]})
                memory["level"] = d["level"]
                levels, want = decide_images(policy, images, image_marks_of, image_levels, image_last, d["level"], free, marks["soft"], running is not None, t, mode)
                for image in sorted(images, key=lambda i: i["id"]):
                    if levels[image["id"]] != image_levels.get(image["id"], "ok"):
                        lead.append({"atMs": t, "kind": "image-level", "image": image["id"], "level": levels[image["id"]]})
                image_levels.clear()
                image_levels.update(levels)
                trace[mark:mark] = lead
                lease_busy = busy is not None and busy[0] <= t < busy[1]
                compact_first = d["action"] == "start" and policy["floor"]["compactBeforeEvict"] and want is not None and want["scope"] == "compact" and running is None
                if d["action"] == "start" and not compact_first:
                    if not lease_busy:
                        reclaim, args = reclaim_of(policy, d["start"], judged, marks)
                        begin(t, {"scope": "host", "level": d["start"]}, reclaim, args)
                elif d["action"] == "escalate" and running is not None:
                    trace.append({"atMs": t, "kind": "escalate"})
                    finish(t, "escalated")
                elif d["action"] == "observe":
                    if observed != d["start"]:
                        observed = d["start"]
                        trace.append({"atMs": t, "kind": "observe", "level": d["start"]})
                elif want is not None and running is None and not lease_busy:
                    image = find(want["image"])
                    if want["scope"] == "grow":
                        reclaim = max(0, image_marks_of(image)["target"] - image["free"])
                        args = ["run", policy["images"]["growTargets"][image["id"]]]
                    elif want["scope"] == "image":
                        reclaim = max(policy["usefulBytes"], image_marks_of(image)["target"] - image["free"])
                        args = ["cache", "gc", "--reclaim=%d" % reclaim, "--area=" + ",".join(policy["images"]["areas"][partition_of(image)])]
                    else:
                        reclaim = reclaimable(image)
                        args = list(policy["images"]["compactArguments"])
                    begin(t, {"scope": want["scope"], "level": want["level"], "image": image["id"]}, reclaim, args)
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
            rust = next((i for i in images if i["id"] == "rust"), None)
            short = rust is not None and rust["free"] < image_marks_of(rust)["hard"] + a["need"]
            if free >= marks["hard"] + a["need"] and not short:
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
