"""🐍️ Independent Python oracle (standard library only) of the host warden: the decision law of one tick (runtime ceilings of compile units, guard, danger and resume lines, the headroom of available memory plus swap that can still grow, overdue suspensions, cancels, suspends, calm hysteresis), the classification of a process table into subjects (roots, identities, protected paths, never patterns, kinds, megabytes, owner label, ids), the discovery of workspace roots and the reading of swap facts from platform command text. It reads the policy and the pattern tables as data from the schema and the cases from the fixtures; it shares no code with the TypeScript implementation.
`python3 🐍️.py --decide` prints the decisions of every case as JSON, `--classify` the subjects of every classification case, `--discover` the workspaces of every discovery case, `--swap` the swap facts of every swap case, `--write` stores all as `expect` in the fixtures, `--check` fails when the stored expectations are stale."""
import hashlib
import json
import os
import re
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
SCHEMA = json.load(open(os.path.join(HERE, "..", "🧬️schema", "🔣️.json"), encoding="utf-8"))["definitions"]
FIXTURES = os.path.join(HERE, "🧫️fixtures", "🔣️.json")
POLICY = SCHEMA["Policy"]["const"]
KINDS = SCHEMA["Kinds"]["const"]
ROOTS = SCHEMA["Roots"]["const"]
IDENTITIES = SCHEMA["Identities"]["const"]
ANCHORS = SCHEMA["Anchors"]["const"]
NEVER = SCHEMA["Never"]["const"]
SERVICES = SCHEMA["Services"]["const"]
CEILINGS = json.load(open(os.path.join(HERE, "..", "..", "..", "..", "📦️artifacts", "🏗️native-build", "🎟️admission", "🏔️ceiling", "🧬️schema", "🔣️.json"), encoding="utf-8"))["definitions"]["UnitCeilingPolicyV1"]["const"]


def flag_values(tokens, flag):
    out = []
    for i, token in enumerate(tokens):
        if token == flag:
            out.append(tokens[i + 1] if i + 1 < len(tokens) else "")
        elif token.startswith(flag + "="):
            out.append(token[len(flag) + 1:])
    return out


def ceiling_of(command, policy=None):
    policy = policy or CEILINGS
    tokens = command.split()
    names = flag_values(tokens, "--crate-name")
    if not names or not names[0]:
        return None
    crate = names[0]
    target = (flag_values(tokens, "--target") or [""])[0] or "host"
    types = [x for value in flag_values(tokens, "--crate-type") for x in value.split(",") if x] + (["bin"] if "--test" in tokens else [])
    cls = policy["classes"][policy["workerClass"]]
    final = bool({"cdylib", "bin", "dylib", "staticlib"} & set(types))
    base = cls["finalMegabytes"] if final else cls["libraryMegabytes"]
    entry = next((e for e in policy["carving"] if e["crate"] == crate and e["target"] == target), None) or next((f for f in policy.get("families", []) if f["target"] == target and re.fullmatch(f["pattern"], crate)), None)
    out = {"unit": crate + "|" + target, "kind": "final" if final else "library", "megabytes": max(entry["budgetMegabytes"], base) if entry else base, "listed": entry is not None}
    if entry:
        out["measuredMegabytes"] = entry["measuredMegabytes"]
    return out


def heavy(subject):
    ceiling = subject.get("ceiling")
    return ceiling is not None and ceiling["kind"] == "final" and ceiling["listed"]


def sheltered(subject):
    return subject.get("grantMegabytes") is not None and subject["megabytes"] <= subject["grantMegabytes"]


def tier(subject):
    return 0 if subject.get("grantMegabytes") is None else 2 if sheltered(subject) else 1


def excess(subject):
    return 0 if subject.get("grantMegabytes") is None else max(0, subject["megabytes"] - subject["grantMegabytes"])


def order_key(subject):
    from fractions import Fraction
    return (1 if subject.get("capCritical") else 0, 1 if heavy(subject) else 0, Fraction(subject["elapsedSeconds"], max(1, subject["megabytes"])), subject["rank"], subject["pid"])


def swap_depth(policy, host):
    total = host["totalMegabytes"]
    used = host.get("swapUsedMegabytes")
    free = host.get("swapFreeMegabytes")
    compressed = host.get("compressedMegabytes")
    growth = max(0, (host.get("swapVolumeFreeMegabytes") or 0) - policy["swapDiskReserveMegabytes"])
    capacity = used + free + growth if used is not None and free is not None else 0
    allocated = used + free if used is not None and free is not None else 0
    file = host.get("swapFileMegabytes", policy["swapFileDefaultMegabytes"])
    guard_line = min(policy["guardMaximumMegabytes"], max(policy["guardMinimumMegabytes"], total * policy["guardBasisPoints"] // 10000))
    resume_line = max(guard_line, total * policy["resumeBasisPoints"] // 10000)
    if free is None or used is None or allocated == 0 or used * 10000 < allocated * policy["swapFreeMinimumUsedBasisPoints"] or used * 10000 < file * policy["swapFreeMinimumUsedBasisPointsOfFile"]:
        raw = 0
    elif free * 10000 < file * policy["swapFreeDangerBasisPointsOfFile"]:
        raw = 2
    elif free * 10000 < file * policy["swapFreeGuardBasisPointsOfFile"]:
        raw = 1
    else:
        raw = 0
    available = host["availableMegabytes"]
    out = host.get("swapOutMegabytesPerSecond")
    stressed = host["pressure"] != "normal" or (out is not None and out >= policy["swapActiveMegabytesPerSecond"])
    free_depth = 0 if raw == 0 else raw if available < guard_line or (growth < file and stressed) else (1 if available < resume_line else 0)

    def depth_of(value, whole, guard_bp, danger_bp):
        if value is None:
            return 0
        if value * 10000 >= whole * danger_bp:
            return 2
        return 1 if value * 10000 >= whole * guard_bp else 0

    rate = host.get("compressedGrowthMegabytesPerMinute")
    grown = rate is not None and rate >= policy["compressedGrowthGuardMegabytesPerMinute"]
    owned = host.get("compressedOwnedMegabytes")
    counted = compressed if host["pressure"] == "critical" else ((compressed if owned is None else owned) if grown else None)
    live = host["pressure"] != "normal" or (out is not None and out >= policy["swapActiveMegabytesPerSecond"]) or free_depth > 0 or host["availableMegabytes"] < guard_line
    moving = host["pressure"] == "critical" or host["availableMegabytes"] < guard_line or (out is not None and out >= policy["swapActiveMegabytesPerSecond"]) or grown
    lines = [
        ("swap-used", depth_of(used, total, policy["swapUsedGuardBasisPoints"], policy["swapUsedDangerBasisPoints"]) if moving else 0),
        ("swap-share", depth_of(used, capacity, policy["swapShareGuardBasisPoints"], policy["swapShareDangerBasisPoints"]) if capacity and moving else 0),
        ("compressed", depth_of(counted, total, policy["compressedGuardBasisPoints"], policy["compressedDangerBasisPoints"]) if live else 0),
        ("swap-free", free_depth),
    ]
    depth = max(d for _, d in lines)
    source = next((n for n, d in lines if d == depth), None) if depth > 0 else None
    exhaustion = max(lines[2][1], lines[3][1])
    exhaustion_source = None if exhaustion == 0 else ("compressed" if lines[2][1] == exhaustion else "swap-free")
    return depth, source, exhaustion, exhaustion_source


def decide(policy, host, everyone, previous):
    subjects = [s for s in everyone if not s.get("service")]
    total = host["totalMegabytes"]
    avail = host["availableMegabytes"]
    guard = min(policy["guardMaximumMegabytes"], max(policy["guardMinimumMegabytes"], total * policy["guardBasisPoints"] // 10000))
    danger = min(policy["dangerMaximumMegabytes"], max(policy["dangerMinimumMegabytes"], total * policy["dangerBasisPoints"] // 10000))
    resume = max(guard, total * policy["resumeBasisPoints"] // 10000)
    swap = host["swapOutMegabytesPerSecond"]
    swap_busy = swap is not None and swap >= policy["swapActiveMegabytesPerSecond"]
    sustained = policy["swapSustainedSeconds"] * 1000
    elapsed = host.get("intervalMilliseconds", policy["tightMilliseconds"])
    swap_ms = min(2 * sustained, max(0, previous.get("swapMilliseconds", 0) + (elapsed if swap_busy else -elapsed)))
    swap_worked = swap_ms >= sustained
    head_guard = min(policy["headroomGuardMaximumMegabytes"], max(policy["headroomGuardMinimumMegabytes"], total * policy["headroomGuardBasisPoints"] // 10000))
    head_danger = min(policy["headroomDangerMaximumMegabytes"], max(policy["headroomDangerMinimumMegabytes"], total * policy["headroomDangerBasisPoints"] // 10000))
    swap_free = host.get("swapFreeMegabytes")
    if swap_free is None:
        room = None
        headroom = None
    else:
        growable = max(0, (host.get("swapVolumeFreeMegabytes") or 0) - policy["swapDiskReserveMegabytes"])
        room = min(swap_free + growable, total * policy["swapRoomMaximumBasisPoints"] // 10000, policy["swapRoomMaximumMegabytes"])
        headroom = avail + room
    depth, source, comp, comp_source = swap_depth(policy, host)
    pressure = {"normal": 0, "warn": 1, "critical": 2}[host["pressure"]]
    cap_limit = total * policy["capMaximumBasisPoints"] // 10000

    def cap_of(s):
        if s.get("grantMegabytes") is not None:
            return cap_limit
        return min(s["capMegabytes"], cap_limit, total * s["capBasisPoints"] // 10000 if s.get("capBasisPoints") is not None else cap_limit)

    def exceeds(s):
        return s.get("ceiling") is not None and s["canCancel"] and s["megabytes"] > s["ceiling"]["megabytes"]

    def over(s):
        return exceeds(s) and s.get("grantMegabytes") is None

    def cap_crossed(s):
        return s["canCancel"] and (over(s) or (s.get("capMegabytes") is not None and s.get("capCritical") and s["megabytes"] > cap_of(s)))

    growth = host.get("swapGrowthMegabytesPerMinute")
    growing = growth is not None and growth >= policy["swapGrowthGuardMegabytesPerMinute"]
    spare = avail >= resume and (headroom is None or headroom >= head_guard) and depth == 0 and pressure == 0 and not growing

    def grant_over(s):
        return s["canCancel"] and not s.get("infrastructure") and s.get("grantMegabytes") is not None and not spare and excess(s) >= max(policy["grantOverMinimumMegabytes"], s["grantMegabytes"] * policy["grantOverBasisPoints"] // 10000)

    crossed = [s for s in subjects if cap_crossed(s) or grant_over(s)]
    crossed_ids = set(s["id"] for s in crossed)
    overage = sum((s["megabytes"] - (s["ceiling"]["megabytes"] if over(s) else cap_of(s))) if cap_crossed(s) else excess(s) for s in crossed)
    acute = swap_worked and pressure >= 1 and avail < resume
    severe = avail < danger or (headroom is not None and headroom < head_danger) or (depth == 2 and avail < guard) or acute or pressure == 2
    spared = avail >= guard and (headroom is None or headroom >= head_danger)
    roomy = pressure < 2 and spared and depth < 2
    if severe or pressure == 2 or comp == 2:
        level = "danger"
    elif avail < guard or (headroom is not None and headroom < head_guard) or pressure >= 1 or comp >= 1 or ((swap_worked or growing or depth >= 1) and avail < resume):
        level = "guard"
    else:
        level = "calm"
    base = level
    if base == "calm" and crossed:
        level = "guard"
    trigger = None
    if level != "calm" and base == "calm":
        trigger = "cap" if any(cap_crossed(s) for s in crossed) else "grant"
    elif level != "calm":
        line_guard, line_head = (danger, head_danger) if level == "danger" else (guard, head_guard)
        if avail < line_guard:
            trigger = "available"
        elif headroom is not None and headroom < line_head:
            trigger = "headroom"
        elif level == "danger":
            if depth == 2 and avail < guard:
                trigger = source
            elif comp == 2:
                trigger = comp_source
            elif pressure == 2:
                trigger = "pressure"
            else:
                trigger = "swapping"
        elif pressure == 1:
            trigger = "pressure"
        elif comp >= 1:
            trigger = comp_source
        elif depth >= 1 and avail < resume and source is not None:
            trigger = source
        else:
            trigger = "swap-growth" if growing and not swap_worked else "swap"
    quiet = pressure < 2 and avail >= guard and not (headroom is not None and headroom < head_guard) and not swap_worked and not growing
    if level == "calm":
        calm_ticks = (previous["calmTicks"] if previous["level"] == "calm" or previous["calmTicks"] > 0 else 0) + 1
    else:
        calm_ticks = previous["calmTicks"] + 1 if quiet and avail >= resume else 0
    calm_base = previous.get("calmMilliseconds", 0)
    if level == "calm":
        calm_ms = (calm_base if previous["level"] == "calm" or previous["calmTicks"] > 0 else 0) + elapsed
    else:
        calm_ms = calm_base + elapsed if quiet and avail >= resume else 0
    calm_long = previous.get("calmMilliseconds") is None or calm_ms >= policy["resumeCalmSeconds"] * 1000
    oscillating = previous.get("resumedSeconds") is not None and previous["resumedSeconds"] < policy["resumeHoldSeconds"]
    quiet_ready = quiet and calm_ticks >= policy["calmTicks"] and avail >= resume
    held = policy["pressureDeficitMegabytes"] if (acute or pressure == 2 or (not severe and (pressure >= 1 or comp >= 1))) else 0
    target = resume if depth >= 1 else guard
    deficit_all = max(target - avail, 0 if headroom is None else head_guard - headroom, held, overage, 1)

    def resident(s):
        return s.get("residentMegabytes", s["megabytes"])

    def suspendable(s, floor):
        return s["canSuspend"] and s["canCancel"] and resident(s) >= floor and s["megabytes"] <= policy["suspendFootprintMaximumMegabytes"]

    def damped(s):
        return s.get("suspensions", 0) >= policy["flapMaximumSuspensions"] or (s.get("resumedSeconds") is not None and s["resumedSeconds"] < policy["resumeHoldSeconds"])

    actions = [{"action": "resume", "id": s["id"], "reason": "calm"} for s in everyone if s.get("service") and s["suspended"]]
    acted = set()
    capped = 0

    for s in sorted(subjects, key=order_key):
        if exceeds(s):
            if not over(s) or level != "danger" or not (avail < guard or swap_busy or pressure == 2):
                actions.append({"action": "report", "id": s["id"], "reason": "ceiling"})
                continue
            actions.append({"action": "cancel", "id": s["id"], "reason": "ceiling"})
            acted.add(s["id"])
            capped += s["megabytes"]
    for s in sorted(subjects, key=order_key):
        if s.get("capMegabytes") is None or not s["canCancel"] or s["id"] in acted or over(s):
            continue
        cap = cap_of(s)
        if s["megabytes"] <= cap:
            continue
        if s.get("capCritical") and level != "danger":
            actions.append({"action": "report", "id": s["id"], "reason": "cap", "capMegabytes": cap})
            continue
        actions.append({"action": "cancel", "id": s["id"], "reason": "cap", "capMegabytes": cap})
        acted.add(s["id"])
        capped += s["megabytes"]

    def count(name):
        return sum(1 for a in actions if a["action"] == name and a["reason"] not in ("cap", "ceiling"))

    overdue = sorted([s for s in subjects if s["suspended"] and s["suspendedSeconds"] >= (policy["heavySuspendMaximumSeconds"] if heavy(s) else policy["suspendMaximumSeconds"]) and s["id"] not in acted], key=order_key)
    cancelled = []
    for s in sorted([x for x in subjects if x.get("unadmitted") is not None and x["canCancel"] and x["megabytes"] >= policy["unadmittedCancelMinimumMegabytes"] and x["id"] not in acted and (level == "danger" or (level == "guard" and x["unadmitted"] == "refused"))], key=lambda x: (x["elapsedSeconds"], -x["megabytes"], x["pid"])):
        if count("cancel") >= policy["maximumCancelsPerTick"]:
            break
        actions.append({"action": "cancel", "id": s["id"], "reason": "unadmitted"})
        acted.add(s["id"])
        cancelled.append(s)
    initial_room = avail - guard if quiet and avail >= resume else 0
    used_room = 0
    recovered = (quiet_ready or (level == "calm" and calm_ticks >= policy["calmTicks"] and avail >= resume)) and calm_long
    settled = previous.get("resumedSeconds") is None or previous["resumedSeconds"] >= policy["resumeSettleSeconds"]
    woken = 0

    def kills(s):
        return s["canCancel"] and not s.get("keepsProgress") and not (s.get("admission") is not None and s.get("grantMegabytes") is None and not s.get("service")) and s["megabytes"] >= policy["victimMinimumMegabytes"]

    may_cancel = avail < guard or swap_busy or pressure == 2
    def stuck(s):
        return s["suspended"] and s["suspendedSeconds"] >= policy["suspendHardMaximumSeconds"]

    def resume_key(s):
        from fractions import Fraction
        return (0 if stuck(s) else 1, -(s["grantMegabytes"] if s.get("grantMegabytes") is not None else s["megabytes"]), -s["suspendedSeconds"], -(1 if s.get("capCritical") else 0), -(1 if heavy(s) else 0), -Fraction(s["elapsedSeconds"], max(1, s["megabytes"])), -s["rank"], s["pid"])

    def may_wake(s):
        return settled and woken == 0 if recovered else used_room + page_in(s) <= initial_room
    def page_in(s):
        measured = s.get("nonresidentMegabytes", 0)
        if measured is not None:
            return measured
        return s.get("stoppedFootprintMegabytes", s["megabytes"]) if base == "calm" and pressure == 0 else float("inf")

    for s in overdue:
        if stuck(s) and kills(s) and may_cancel and not recovered and count("cancel") < policy["maximumCancelsPerTick"]:
            actions.append({"action": "cancel", "id": s["id"], "reason": "limit"})
            acted.add(s["id"])
            cancelled.append(s)
    def cured(s):
        return level != "danger" and pressure == 0 and avail >= s["megabytes"]
    for s in overdue:
        if s["id"] in acted:
            continue
        shortage = page_in(s) > initial_room
        pressure_cancel = level != "calm" and not quiet and (not s.get("capCritical") or severe)
        if kills(s) and not cured(s) and (not sheltered(s) or (level == "danger" and severe and not spared)) and (shortage or pressure_cancel) and count("cancel") < policy["maximumCancelsPerTick"]:
            actions.append({"action": "cancel", "id": s["id"], "reason": "overdue"})
            acted.add(s["id"])
            cancelled.append(s)
    for s in (sorted(overdue, key=resume_key) if recovered else overdue):
        cost = page_in(s)
        if s["id"] not in acted and ((cured(s) and settled and woken == 0) or (may_wake(s) and (not quiet or quiet_ready or level == "calm") and (not kills(s) or (level != "calm" and quiet) or (s.get("capCritical") and not severe) or recovered))):
            actions.append({"action": "resume", "id": s["id"], "reason": "overdue"})
            acted.add(s["id"])
            used_room += cost
            woken += 1
    for s in sorted([x for x in overdue if stuck(x)], key=resume_key):
        if s["id"] not in acted and (not kills(s) or not may_cancel) and woken == 0:
            actions.append({"action": "resume", "id": s["id"], "reason": "overdue"})
            acted.add(s["id"])
            used_room += page_in(s)
            woken += 1

    if level == "danger" and severe and not quiet:
        deficit = deficit_all
        freed = capped + sum(s["megabytes"] for s in cancelled)
        candidates = [s for s in subjects if kills(s) and s["id"] not in acted and not s.get("held") and not (spared and sheltered(s)) and not (tier(s) == 2 and s["suspended"] and s["suspendedSeconds"] < policy["pauseDeadlineSeconds"]) and not s.get("infrastructure")]
        candidates.sort(key=lambda s: (1 if s.get("lastResort") else 0, tier(s), -excess(s), 1 if s.get("capCritical") else 0, -s["megabytes"], 0 if s["suspended"] else 1) + order_key(s))
        pool = list(candidates)
        deferred = []
        negligible = max(policy["victimMinimumMegabytes"], deficit * policy["victimDeficitBasisPoints"] // 10000)
        while pool:
            if freed >= deficit or count("cancel") == policy["maximumCancelsPerTick"]:
                break
            lead = pool[0]
            same = [c for c in pool if bool(c.get("lastResort")) == bool(lead.get("lastResort")) and tier(c) == tier(lead) and bool(c.get("capCritical")) == bool(lead.get("capCritical"))]
            covering = [] if tier(lead) == 1 else sorted((c for c in same if c["megabytes"] >= deficit - freed), key=order_key)
            s = covering[0] if covering else lead
            pool.remove(s)
            if tier(s) == 2 and not s["suspended"] and s["canSuspend"] and s["canCancel"] and not damped(s) and count("suspend") < policy["maximumSuspendsPerTick"]:
                actions.append({"action": "suspend", "id": s["id"], "reason": "danger"})
                acted.add(s["id"])
                continue
            if s["kind"] in policy["memoryForeignKinds"] or s["megabytes"] < negligible:
                deferred.append(s)
                continue
            actions.append({"action": "cancel", "id": s["id"], "reason": "danger"})
            acted.add(s["id"])
            freed += s["megabytes"]
        if freed < deficit and freed + sum(s["megabytes"] for s in deferred) >= deficit:
            for s in deferred:
                if freed >= deficit or count("cancel") == policy["maximumCancelsPerTick"]:
                    break
                actions.append({"action": "cancel", "id": s["id"], "reason": "danger"})
                acted.add(s["id"])
                freed += s["megabytes"]

    if level == "guard" and (not quiet or crossed):
        deficit = deficit_all
        floor = max(policy["victimMinimumMegabytes"], deficit * policy["victimDeficitBasisPoints"] // 10000)
        flapped = []
        every_running = sorted([s for s in subjects if not s["suspended"] and not (quiet and s.get("capCritical")) and not (spared and sheltered(s) and s["id"] not in crossed_ids) and (base != "calm" or s["id"] in crossed_ids)], key=lambda s: (0 if s["id"] in crossed_ids else 1, 1 if s.get("capCritical") else 0, 1 if sheltered(s) else 0, 0 if s.get("growing") else 1) + order_key(s))
        keep = 0 if acute else policy["keepRunning"]
        kept = set(s["id"] for s in [r for r in every_running if not grant_over(r)][-keep:]) if keep > 0 else set()
        covered = sum(s["megabytes"] for s in subjects if s["suspended"] and s["id"] not in acted)
        for s in [r for r in every_running if r["id"] not in acted]:
            if covered >= deficit or count("suspend") == policy["maximumSuspendsPerTick"]:
                break
            if s["id"] in kept or not suspendable(s, floor):
                continue
            if oscillating or woken > 0 or damped(s):
                if kills(s):
                    flapped.append(s)
                continue
            actions.append({"action": "suspend", "id": s["id"], "reason": level})
            acted.add(s["id"])
            covered += s["megabytes"]
        if covered < deficit and avail < resume and count("cancel") < policy["maximumCancelsPerTick"] and (previous.get("cancelledSeconds") is None or previous["cancelledSeconds"] >= policy["resumeSettleSeconds"]) and flapped:
            youngest = sorted(flapped, key=lambda s: (1 if sheltered(s) else 0, s["elapsedSeconds"], -s["megabytes"], s["pid"]))[0]
            actions.append({"action": "cancel", "id": youngest["id"], "reason": "guard"})
            acted.add(youngest["id"])

    if recovered and settled and woken == 0:
        waiting = sorted([s for s in subjects if s["suspended"] and s["id"] not in acted and s["id"] not in crossed_ids and s["suspendedSeconds"] >= policy["resumeCalmSeconds"] and page_in(s) <= initial_room - used_room], key=resume_key)
        if waiting:
            actions.append({"action": "resume", "id": waiting[0]["id"], "reason": "calm"})

    if not may_cancel:
        actions = [x for x in actions if not (x["action"] == "cancel" and x["reason"] in ("danger", "overdue", "limit"))]
    return {"level": level, "calmTicks": calm_ticks, "swapMilliseconds": swap_ms, "hold": level != "calm", "trigger": trigger, "guardMegabytes": guard, "dangerMegabytes": danger, "resumeMegabytes": resume, "swapRoomMegabytes": room, "headroomMegabytes": headroom, "headroomGuardMegabytes": head_guard, "headroomDangerMegabytes": head_danger, "actions": actions}


def owner_label(command, prefixes):
    space = command.find(" ")
    executable = command if space < 0 else command[:space]
    rest = "" if space < 0 else command[space:]
    text = executable[executable.rfind("/") + 1:] + rest
    for prefix in sorted([p for p in prefixes if p], key=len, reverse=True):
        text = text.replace(prefix, "")
    return text[:96]


def escape(text):
    return "".join("\\" + c if c in "\\^$.*+?()[]{}|" else c for c in text)


def expand(source, workspaces):
    anchors = {"workspace": workspaces, "browsers": [t.replace("<workspace>", w) for t in ANCHORS["browsers"] for w in workspaces]}
    empty = []

    def swap(match):
        names = anchors[match.group(1)]
        if not names:
            empty.append(1)
            return ""
        return "(?:" + "|".join(escape(n) for n in names) + ")"

    text = re.sub("<(" + "|".join(ANCHORS["names"]) + ")>", swap, source)
    return None if empty else text


def discover(rows, seed):
    found = set(seed)
    for row in rows:
        match = re.search(ANCHORS["workspace"], row["command"])
        if match:
            found.add(match.group(1))
    return sorted(found)


def parse_swap(platform, texts):
    if platform == "darwin":
        usage = re.search(r"free = ([\d.]+)([KMGT])", texts.get("usage") or "")
        scale = {"K": 1 / 1024, "M": 1, "G": 1024, "T": 1048576}
        free = int(float(usage.group(1)) * scale[usage.group(2)]) if usage else None
        lines = (texts.get("disk") or "").strip().split("\n")
        volume = None
        if len(lines) > 1:
            columns = lines[-1].split()
            if len(columns) > 3 and columns[3].isdigit():
                volume = int(columns[3]) // 1024
        size = (texts.get("fileSize") or "").strip()
        file = int(size) // 1048576 if size.isdigit() else 0
        return {"swapFreeMegabytes": free, "swapVolumeFreeMegabytes": volume, **({"swapFileMegabytes": file} if file > 0 else {})}
    if platform == "linux":
        def kib(name):
            match = re.search(r"^" + name + r":\s+(\d+) kB", texts.get("meminfo") or "", re.M)
            return int(match.group(1)) if match else None
        total = kib("SwapTotal")
        free = kib("SwapFree")
        return {"swapFreeMegabytes": None if total is None or free is None or total == 0 else free // 1024, "swapVolumeFreeMegabytes": None}
    return {"swapFreeMegabytes": None, "swapVolumeFreeMegabytes": None}


def classify(rows, tables, options):
    roots = tables["roots"]
    never = tables["never"]
    workspaces = options.get("workspaces", [])
    identities = [t for t in (expand(p, workspaces) for p in tables.get("identities", [])) if t is not None]
    kinds = [dict(k, pattern=t) for k, t in ((k, expand(k["pattern"], workspaces)) for k in tables["kinds"]) if t is not None]
    protect = options.get("protect", [])
    within = options.get("within")
    prefixes = options.get("prefixes", [])
    now = options.get("nowMs")
    since = options.get("suspendedSince", {})
    by_pid = {r["pid"]: r for r in rows}

    def chain(row):
        links = []
        seen = set()
        current = row
        while current is not None and current["pid"] not in seen and len(links) < 256:
            seen.add(current["pid"])
            links.append(current)
            current = by_pid.get(current["parent"])
        return links

    def matches(patterns, command):
        return any(re.search(p, command) for p in patterns)

    def root_of(row):
        for link in chain(row):
            if matches(roots, link["command"]):
                return link
        return None

    subjects = {}
    for row in rows:
        if root_of(row) is None and not matches(identities, row["command"]):
            continue
        if any(fragment in link["command"] for link in chain(row) for fragment in protect):
            continue
        if within is not None and within not in [link["pid"] for link in chain(row)[1:]]:
            continue
        if matches(never, row["command"]):
            continue
        kind = next((k for k in kinds if re.search(k["pattern"], row["command"])), None)
        if kind is not None:
            subjects[row["pid"]] = (row, kind)

    adopters = set()
    for pid in list(subjects):
        for link in chain(subjects[pid][0])[1:]:
            adopters.add(link["pid"])
    for row in rows:
        if row["pid"] not in adopters or row["pid"] in subjects:
            continue
        if any(fragment in link["command"] for link in chain(row) for fragment in protect):
            continue
        if within is not None and within not in [link["pid"] for link in chain(row)[1:]]:
            continue
        if matches(never, row["command"]):
            continue
        kind = next((k for k in kinds if re.search(k["pattern"], row["command"])), None)
        if kind is not None and kind.get("adopts"):
            subjects[row["pid"]] = (row, kind)
    for pid in list(subjects):
        row, kind = subjects[pid]
        if kind.get("standalone") and any(link["pid"] in subjects for link in chain(row)[1:]):
            del subjects[pid]

    kilobytes = {}
    for row in rows:
        for link in chain(row):
            if link["pid"] in subjects:
                kilobytes[link["pid"]] = kilobytes.get(link["pid"], 0) + row["memoryKilobytes"]
                break

    result = []
    for pid in sorted(subjects):
        row, kind = subjects[pid]
        ident = "%d.%s" % (pid, hashlib.sha256(row["start"].encode("utf-8")).hexdigest()[:8])
        suspended_seconds = 0
        if row["stopped"] and ident in since and now is not None:
            suspended_seconds = max(0, (now - since[ident]) // 1000)
        top = root_of(row) or row
        result.append({
            "id": ident, "pid": pid, "parent": row["parent"], "kind": kind["name"], "rank": kind["rank"],
            "elapsedSeconds": row["elapsedSeconds"], "megabytes": kilobytes.get(pid, 0) // 1024,
            "suspended": row["stopped"], "suspendedSeconds": suspended_seconds,
            "canSuspend": "suspend" in kind["actions"], "canCancel": "cancel" in kind["actions"],
            "start": row["start"], "owner": owner_label(top["command"], prefixes), "scope": kind["scope"], "signal": kind["signal"],
        })
        if "capMegabytes" in kind:
            result[-1]["capMegabytes"] = kind["capMegabytes"]
        if "capBasisPoints" in kind:
            result[-1]["capBasisPoints"] = kind["capBasisPoints"]
        if "admission" in kind:
            result[-1]["admission"] = kind["admission"]
        if kind.get("capCritical"):
            result[-1]["capCritical"] = True
        if kind.get("lastResort"):
            result[-1]["lastResort"] = True
        if kind.get("ceiling") == "unit":
            ceiling = ceiling_of(row["command"], options.get("ceilings"))
            if ceiling is not None:
                result[-1]["ceiling"] = ceiling
    return result


def default_tables():
    return {"roots": ROOTS, "identities": IDENTITIES, "never": NEVER, "kinds": KINDS}


def others(rows, subjects, count, prefixes):
    by_pid = {r["pid"]: r for r in rows}
    owned = set(s["pid"] for s in subjects)

    def owns(row):
        seen = 0
        at = row
        while at is not None and seen < 256:
            if at["pid"] in owned:
                return True
            at = by_pid.get(at["parent"])
            seen += 1
        return False

    def top(row):
        at = row
        for _ in range(256):
            parent = by_pid.get(at["parent"])
            if parent is None or parent["pid"] <= 1:
                break
            at = parent
        return at

    groups = {}
    for row in rows:
        if row["pid"] <= 1 or owns(row):
            continue
        root = top(row)
        g = groups.setdefault(root["pid"], {"root": root, "kb": 0, "n": 0})
        g["kb"] += row["memoryKilobytes"]
        g["n"] += 1
    ranked = sorted(groups.values(), key=lambda g: (-g["kb"], g["root"]["pid"]))[:count]
    return [{"pid": g["root"]["pid"], "megabytes": g["kb"] // 1024, "processes": g["n"], "command": owner_label(g["root"]["command"], prefixes)} for g in ranked]


def granted(case):
    by_pid = {r["pid"]: r for r in case["rows"]}
    booked = {}
    for grant in case["grants"]:
        row = by_pid.get(grant["pid"])
        if row is None or ("startMs" in grant and abs(case["nowMs"] - row["elapsedSeconds"] * 1000 - grant["startMs"]) > 5000):
            continue
        booked[grant["pid"]] = booked.get(grant["pid"], 0) + grant["reservedMegabytes"]
    valid = [g for g in case["grants"] if g["pid"] in by_pid and ("startMs" not in g or abs(case["nowMs"] - by_pid[g["pid"]]["elapsedSeconds"] * 1000 - g["startMs"]) <= 5000)]
    by_id = {g["id"]: g for g in valid}
    linked, growth_pids = set(), set()
    for growth in valid:
        parent = by_id.get(growth.get("parentId"))
        if parent is None or parent["pid"] == growth["pid"]:
            continue
        seen, at = set(), by_pid[growth["pid"]]["parent"]
        while at in by_pid and at not in seen and at != parent["pid"]:
            seen.add(at)
            at = by_pid[at]["parent"]
        if at != parent["pid"]:
            continue
        growth_pids.add(growth["pid"])
        key = (growth["pid"], parent["id"])
        if key not in linked:
            linked.add(key)
            booked[growth["pid"]] += parent["reservedMegabytes"]
        booked[parent["pid"]] += growth["reservedMegabytes"]
    booked = {pid: megabytes for pid, megabytes in booked.items() if megabytes > 0}
    children = {}
    for row in case["rows"]:
        children.setdefault(row["parent"], []).append(row["pid"])

    owning = set(s["pid"] for s in case["subjects"] if any(k["name"] == s["kind"] and k.get("ownGrant") is not None for k in KINDS))

    def tree(pid):
        total, seen, stack = 0, set(), [pid]
        while stack:
            at = stack.pop()
            if at in seen:
                continue
            seen.add(at)
            if at in by_pid:
                total += by_pid[at]["memoryKilobytes"]
                stack.extend(c for c in children.get(at, []) if c not in owning and (c not in booked or c in growth_pids))
        return total // 1024

    def sheltering(pid):
        seen, at = set(), by_pid[pid]["parent"] if pid in by_pid else None
        while at is not None and at not in seen:
            seen.add(at)
            if at in booked:
                return booked[at]
            at = by_pid[at]["parent"] if at in by_pid else None
        return None

    def carry(subject):
        if "grantMegabytes" in subject:
            return subject
        own = next((k.get("ownGrant") for k in KINDS if k["name"] == subject["kind"]), None)
        grant = booked.get(subject["pid"], own if own is not None else sheltering(subject["pid"]))
        return subject if grant is None else dict(subject, grantMegabytes=grant)

    present = set(s["pid"] for s in case["subjects"])
    out = [carry(s) for s in case["subjects"]]
    for pid in sorted(p for p in booked if p not in present):
        row = by_pid[pid]
        ident = "%d.%s" % (pid, hashlib.sha256(row["start"].encode("utf-8")).hexdigest()[:8])
        since = case.get("suspendedSince", {}).get(ident)
        out.append({"id": ident, "pid": pid, "parent": row["parent"], "kind": "granted", "rank": 70, "elapsedSeconds": row["elapsedSeconds"], "megabytes": tree(pid), "suspended": row["stopped"], "suspendedSeconds": max(0, (case["nowMs"] - since) // 1000) if row["stopped"] and since is not None else 0, "canSuspend": True, "canCancel": True, "keepsProgress": True, "start": row["start"], "owner": owner_label(row["command"], []), "scope": "tree", "signal": "SIGTERM", "lastResort": True, "grantMegabytes": booked[pid]})
    return out


def scope_pids(rows, subject):
    by_pid = {r["pid"]: r for r in rows}
    if subject["pid"] not in by_pid:
        return []
    top = by_pid[subject["pid"]]
    never = [re.compile(p) for p in NEVER]

    def allowed(r):
        return r["pid"] == subject["pid"] or not any(n.search(r["command"]) for n in never)

    scope = subject.get("scope", "tree")
    if scope == "group":
        return sorted(r["pid"] for r in rows if r["group"] == top["group"] and allowed(r))
    if scope != "tree":
        return [top["pid"]] if allowed(top) else []
    children = {}
    for r in rows:
        children.setdefault(r["parent"], []).append(r["pid"])
    order, seen, queue = [], set(), [top["pid"]]
    while queue:
        pid = queue.pop(0)
        if pid in seen:
            continue
        seen.add(pid)
        r = by_pid.get(pid)
        if r is None or not allowed(r):
            continue
        order.append(pid)
        queue.extend(children.get(pid, []))
    return order


def marks(case):
    by_pid = {r["pid"]: r for r in case["rows"]}
    services = [re.compile(p) for p in SERVICES]
    out = []

    def ancestry(pid):
        chain, seen, at = [], {pid}, by_pid.get(by_pid[pid]["parent"]) if pid in by_pid else None
        while at is not None and at["pid"] not in seen and len(chain) < 256:
            seen.add(at["pid"])
            chain.append(at)
            at = by_pid.get(at["parent"])
        return chain

    subject_pids = {subject["pid"] for subject in case["subjects"]}
    drivers = {row["pid"] for subject in case["subjects"] for row in ancestry(subject["pid"]) if row["pid"] in subject_pids}
    for subject in case["subjects"]:
        members = [by_pid[pid] for pid in scope_pids(case["rows"], subject) if pid in by_pid]
        chain = ancestry(subject["pid"])
        own = any(s.search(m["command"]) for m in members for s in services)
        inherited = not own and any(s.search(m["command"]) for m in chain for s in services)
        service = own or inherited
        measured = any("nonresidentKilobytes" in m for m in members)
        mark = dict(subject)
        if service:
            mark["service"] = True
        if inherited:
            mark["underService"] = True
        if subject["pid"] in drivers:
            mark["driver"] = True
        if measured:
            mark["residentMegabytes"] = sum(max(0, m["memoryKilobytes"] - m.get("nonresidentKilobytes", 0)) for m in members) // 1024
        out.append(mark)
    return out


def growings(case):
    policy = dict(POLICY)
    policy.update(case.get("policy", {}))
    entry, out = None, []
    for sample in case["samples"]:
        if entry is None or sample["atMs"] < entry["atMs"]:
            entry = {"atMs": sample["atMs"], "megabytes": sample["megabytes"], "growing": False}
        elif sample["atMs"] - entry["atMs"] >= policy["victimGrowthWindowSeconds"] * 1000:
            entry = {"atMs": sample["atMs"], "megabytes": sample["megabytes"], "growing": (sample["megabytes"] - entry["megabytes"]) * 60000 >= policy["victimGrowthMegabytesPerMinute"] * (sample["atMs"] - entry["atMs"])}
        out.append(entry["growing"])
    return out


def foreign(case):
    by_pid = {r["pid"]: r for r in case["rows"]}
    owned = set(s["pid"] for s in case["subjects"])
    exclude = set(case.get("exclude", []))

    def owns(row):
        at, steps = row, 0
        while at is not None and steps < 256:
            if at["pid"] in owned:
                return True
            at = by_pid.get(at["parent"])
            steps += 1
        return False

    kb = n = heavy = 0
    for row in case["rows"]:
        if row["pid"] <= 1 or row["pid"] in exclude or owns(row):
            continue
        kb += row["memoryKilobytes"]
        n += 1
        if row["memoryKilobytes"] >= case["heavyMegabytes"] * 1024:
            heavy += 1
    return {"megabytes": kb // 1024, "processes": n, "heavy": heavy}


def smaps_footprint(text):
    values = {}
    for line in text.split("\n"):
        match = re.match(r"^(\w+):\s+(\d+)\s+kB\s*$", line)
        if match:
            values[match.group(1)] = int(match.group(2))
    if "Pss" not in values:
        return None
    return values["Pss"] + values.get("SwapPss", 0)


def charge(case):
    out = []
    for row in case["rows"]:
        kilobytes = row["memoryKilobytes"]
        pid = str(row["pid"])
        if case["platform"] == "darwin" and case["darwinBytes"].get(pid) is not None:
            kilobytes = case["darwinBytes"][pid] // 1024
        elif case["platform"] == "linux" and kilobytes >= case["minimumKilobytes"] and pid in case["smaps"]:
            found = smaps_footprint(case["smaps"][pid])
            if found is not None:
                kilobytes = found
        out.append(kilobytes)
    return out


def holds(case):
    state = case["state"]
    if state is None:
        return False
    heavy = case["needMegabytes"] >= POLICY["holdMinimumMegabytes"] or case.get("operation") in POLICY["holdOperations"]
    fits = state.get("level") == "guard" and state.get("host") is not None and state.get("guardMegabytes") is not None and state["host"]["availableMegabytes"] - case["needMegabytes"] >= state["guardMegabytes"] and not state.get("suspended")
    return bool(state["hold"]) and not fits and case["nowMs"] - state["atMs"] <= POLICY["staleMilliseconds"] and heavy


def paging(sample):
    out = []
    for case in sample["cases"]:
        previous = {"level": "calm", "calmTicks": 0}
        cancelled = False
        for rate in case["swaps"]:
            host = dict(case["host"], swapOutMegabytesPerSecond=rate, intervalMilliseconds=case["intervalMilliseconds"])
            result = decide(POLICY, host, case["subjects"], previous)
            previous = {"level": result["level"], "calmTicks": result["calmTicks"], "swapMilliseconds": result["swapMilliseconds"]}
            cancelled = cancelled or any(a["action"] == "cancel" for a in result["actions"])
        state = {"hold": result["hold"], "atMs": 1000, "level": result["level"], "guardMegabytes": result["guardMegabytes"], "host": {"availableMegabytes": host["availableMegabytes"]}}
        admitted = not holds({"state": state, "nowMs": 1000, "needMegabytes": sample["unitMegabytes"], "operation": "cargo"})
        out.append({"level": result["level"], "trigger": result["trigger"], "cancel": cancelled, "admitted": admitted})
    return out


def compressed(sample):
    return [dict(zip(("level", "trigger"), (r["level"], r["trigger"])), cancel=any(a["action"] == "cancel" for a in r["actions"]), suspend=any(a["action"] == "suspend" for a in r["actions"])) for r in (decide(POLICY, case["host"], case["subjects"], {"level": "calm", "calmTicks": 0}) for case in sample["cases"])]


def decisions(fixture):
    out = []
    for case in fixture["decisions"]:
        policy = dict(POLICY)
        policy.update(case.get("policy", {}))
        out.append(decide(policy, case["host"], case["subjects"], case["previous"]))
    return out


def classifications(fixture):
    out = []
    for case in fixture["classifications"]:
        tables = case.get("tables") or default_tables()
        out.append(classify(case["rows"], tables, case.get("options", {})))
    return out


def discoveries(fixture):
    return [discover(case["rows"], case.get("seed", [])) for case in fixture["discoveries"]]


def swaps(fixture):
    return [parse_swap(case["platform"], case["texts"]) for case in fixture["swaps"]]


def swap_growth(case):
    samples = case["samples"]
    if len(samples) < 2:
        return None
    span = samples[-1]["atMs"] - samples[0]["atMs"]
    if span < case["windowSeconds"] * 500:
        return None
    return max(0, (samples[-1]["used"] - samples[0]["used"]) / (span / 60000))


def unadmitted(case):
    by_pid = {r["pid"]: r for r in case["rows"]}
    granted_pids = set(g["pid"] for g in case["grants"])
    waiting_pids = set(w["pid"] for w in case.get("waiting", []))
    heavy_pids = set(s["pid"] for s in case["subjects"] if s.get("admission") is not None)
    out = []
    for subject in case["subjects"]:
        if subject.get("admission") is None or subject.get("service") or subject["pid"] in granted_pids or subject["pid"] in waiting_pids or subject.get("grantMegabytes") is not None:
            continue
        below, stack, visited = False, [r["pid"] for r in case["rows"] if r["parent"] == subject["pid"]], {subject["pid"]}
        while stack and len(visited) < 4096:
            at_pid = stack.pop()
            if at_pid in visited:
                continue
            visited.add(at_pid)
            if at_pid in granted_pids or at_pid in waiting_pids:
                below = True
                break
            stack.extend(r["pid"] for r in case["rows"] if r["parent"] == at_pid)
        if below:
            continue
        at = by_pid.get(by_pid[subject["pid"]]["parent"]) if subject["pid"] in by_pid else None
        seen = {subject["pid"]}
        blocked = False
        while at is not None and at["pid"] not in seen and at["pid"] > 1 and len(seen) < 256:
            if at["pid"] in granted_pids or at["pid"] in waiting_pids or at["pid"] in heavy_pids:
                blocked = True
                break
            seen.add(at["pid"])
            at = by_pid.get(at["parent"])
        if not blocked:
            out.append(subject["pid"])
    return sorted(out)


def main():
    mode = sys.argv[1] if len(sys.argv) > 1 else "--check"
    fixture = json.load(open(FIXTURES, encoding="utf-8"))
    if mode in ("--acute", "--warning-churn"):
        sample = json.load(open(os.path.join(HERE, "🚨️swap-churn", "🔣️.json"), encoding="utf-8"))
        key, level = ("host", "danger") if mode == "--acute" else ("warningHost", "guard")
        previous = {"level": level, "calmTicks": 0}
        if mode == "--warning-churn":
            first = decide(POLICY, sample[key], sample["subjects"], {"level": "calm", "calmTicks": 0})
            previous["swapMilliseconds"] = first["swapMilliseconds"]
        print(json.dumps(decide(POLICY, sample[key], sample["subjects"], previous)))
    elif mode == "--paging":
        print(json.dumps(paging(json.load(open(os.path.join(HERE, "🧘️healthy-paging", "🔣️.json"), encoding="utf-8")))))
    elif mode == "--compressed":
        print(json.dumps(compressed(json.load(open(os.path.join(HERE, "🗜️unowned-compressed", "🔣️.json"), encoding="utf-8")))))
    elif mode == "--others":
        print(json.dumps([others(c["rows"], c["subjects"], c["count"], c.get("prefixes", [])) for c in fixture["others"]], ensure_ascii=False))
    elif mode == "--granted":
        print(json.dumps([granted(c) for c in fixture["granted"]], ensure_ascii=False))
    elif mode == "--marks":
        print(json.dumps([marks(c) for c in fixture["marks"]], ensure_ascii=False))
    elif mode == "--growings":
        print(json.dumps([growings(c) for c in fixture["growings"]]))
    elif mode == "--foreign":
        print(json.dumps([foreign(c) for c in fixture["foreign"]]))
    elif mode == "--charge":
        print(json.dumps([charge(c) for c in fixture["charges"]]))
    elif mode == "--holds":
        print(json.dumps([holds(c) for c in fixture["holds"]]))
    elif mode == "--decide":
        print(json.dumps(decisions(fixture), ensure_ascii=False))
    elif mode == "--classify":
        print(json.dumps(classifications(fixture), ensure_ascii=False))
    elif mode == "--discover":
        print(json.dumps(discoveries(fixture), ensure_ascii=False))
    elif mode == "--swap":
        print(json.dumps(swaps(fixture), ensure_ascii=False))
    elif mode == "--growth":
        print(json.dumps([swap_growth(c) for c in fixture["growths"]]))
    elif mode == "--unadmitted":
        print(json.dumps([unadmitted(c) for c in fixture["unadmitted"]]))
    elif mode in ("--write", "--check"):
        extras = (("granted", lambda f: [granted(c) for c in f["granted"]]), ("foreign", lambda f: [foreign(c) for c in f["foreign"]]), ("others", lambda f: [others(c["rows"], c["subjects"], c["count"], c.get("prefixes", [])) for c in f["others"]]), ("holds", lambda f: [holds(c) for c in f["holds"]]), ("charges", lambda f: [charge(c) for c in f["charges"]]), ("growths", lambda f: [swap_growth(c) for c in f["growths"]]), ("unadmitted", lambda f: [unadmitted(c) for c in f["unadmitted"]]), ("marks", lambda f: [marks(c) for c in f["marks"]]), ("growings", lambda f: [growings(c) for c in f["growings"]]))
        for key, produce in (("discoveries", discoveries), ("swaps", swaps)) + extras:
            for case, expect in zip(fixture[key], produce(fixture)):
                if mode == "--write":
                    case["expect"] = expect
                elif case.get("expect") != expect:
                    sys.exit("stale %s expectation: %s" % (key, case["name"]))
        for case, expect in zip(fixture["decisions"], decisions(fixture)):
            if mode == "--write":
                case["expect"] = expect
            elif case.get("expect") != expect:
                sys.exit("stale decision expectation: " + case["name"])
        for case, expect in zip(fixture["classifications"], classifications(fixture)):
            if mode == "--write":
                case["expect"] = expect
            elif case.get("expect") != expect:
                sys.exit("stale classification expectation: " + case["name"])
        if mode == "--write":
            with open(FIXTURES, "w", encoding="utf-8") as handle:
                json.dump(fixture, handle, ensure_ascii=False, indent=1)
                handle.write("\n")
    else:
        sys.exit("usage: 🐍️.py --acute|--warning-churn|--paging|--compressed|--decide|--classify|--discover|--swap|--others|--holds|--charge|--growth|--unadmitted|--marks|--growings|--write|--check")


if __name__ == "__main__":
    main()
