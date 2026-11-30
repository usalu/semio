"""Patches the independent Python oracle of the warden for the memory repair (one-off, kept as the record of the change)."""
import glob

HOST = glob.glob("/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity")[0]
PATH = HOST + "/🛡️warden/🧪️tests/🐍️.py"
text = open(PATH, encoding="utf-8").read()


def sub(old, new, count=1):
    global text
    found = text.count(old)
    assert found == count, (found, count, old[:120])
    text = text.replace(old, new)


sub("""        room = min(swap_free + growable, total * policy["swapRoomMaximumBasisPoints"] // 10000)""", """        room = min(swap_free + growable, total * policy["swapRoomMaximumBasisPoints"] // 10000, policy["swapRoomMaximumMegabytes"])""")
sub("""    def cap_of(s):
        return min(s["capMegabytes"], cap_limit)""", """    def cap_of(s):
        return min(s["capMegabytes"], cap_limit, total * s["capBasisPoints"] // 10000 if s.get("capBasisPoints") is not None else cap_limit)""")
sub("""    spare = avail >= resume and (headroom is None or headroom >= head_guard) and depth == 0 and pressure == 0
""", """    growth = host.get("swapGrowthMegabytesPerMinute")
    growing = growth is not None and growth >= policy["swapGrowthGuardMegabytesPerMinute"]
    spare = avail >= resume and (headroom is None or headroom >= head_guard) and depth == 0 and pressure == 0 and not growing
""")
sub("""    severe = avail < danger or (headroom is not None and headroom < head_danger) or (depth == 2 and avail < guard) or acute
""", """    severe = avail < danger or (headroom is not None and headroom < head_danger) or (depth == 2 and avail < guard) or acute or pressure == 2
    roomy = pressure < 2 and avail >= guard and (headroom is None or headroom >= head_guard) and depth < 2
""")
sub("""pressure >= 1 or comp >= 1 or ((swap_worked or depth >= 1) and avail < resume):""", """pressure >= 1 or comp >= 1 or ((swap_worked or growing or depth >= 1) and avail < resume):""")
sub("""        else:
            trigger = "swap"
    quiet = pressure < 2 and avail >= guard and not (headroom is not None and headroom < head_guard) and not swap_worked""", """        else:
            trigger = "swap-growth" if growing and not swap_worked else "swap"
    quiet = pressure < 2 and avail >= guard and not (headroom is not None and headroom < head_guard) and not swap_worked and not growing""")
sub("""    held = policy["pressureDeficitMegabytes"] if (acute or (not severe and (pressure >= 1 or comp >= 1))) else 0""", """    held = policy["pressureDeficitMegabytes"] if (acute or pressure == 2 or (not severe and (pressure >= 1 or comp >= 1))) else 0""")
sub("""    def damped(s):
        if level == "danger" and severe:
            return False
        return s.get("suspensions", 0)""", """    def suspendable(s):
        return s["canSuspend"] and s["canCancel"] and policy["victimMinimumMegabytes"] <= s["megabytes"] <= policy["suspendFootprintMaximumMegabytes"]

    def damped(s):
        return s.get("suspensions", 0)""")
sub("""    def kills(s):
        return s["canCancel"] and not s.get("keepsProgress")
""", """    def kills(s):
        return s["canCancel"] and not s.get("keepsProgress") and s["megabytes"] >= policy["victimMinimumMegabytes"]
""")
sub("""    cancelled = []
    initial_room""", """    cancelled = []
    for s in sorted([x for x in subjects if x.get("unadmitted") is not None and x["canCancel"] and x["id"] not in acted and (x["unadmitted"] == "refused" or level == "danger")], key=lambda x: (x["elapsedSeconds"], -x["megabytes"], x["pid"])):
        if count("cancel") >= policy["maximumCancelsPerTick"]:
            break
        actions.append({"action": "cancel", "id": s["id"], "reason": "unadmitted"})
        acted.add(s["id"])
        cancelled.append(s)
    initial_room""")
sub("""        def paused(s):
            return s["suspended"] and s["suspendedSeconds"] >= policy["pauseDeadlineSeconds"]

        pausing_failed = all(paused(s) for s in subjects if s["canSuspend"] and s["canCancel"])
        def eligible(s):
            return not s.get("held") and (paused(s) if s["canSuspend"] else pausing_failed)
        unsheltered_waiting = any(not sheltered(s) and kills(s) and s["id"] not in acted and not eligible(s) for s in subjects)
        candidates = [s for s in subjects if kills(s) and s["id"] not in acted and eligible(s) and not (sheltered(s) and unsheltered_waiting)]
        candidates.sort(key=lambda s: (1 if s.get("lastResort") else 0, 1 if sheltered(s) else 0, -excess(s), 1 if heavy(s) else 0, -s["megabytes"], 0 if s["suspended"] else 1) + order_key(s))""", """        candidates = [s for s in subjects if kills(s) and s["id"] not in acted and not s.get("held") and not (roomy and sheltered(s))]
        candidates.sort(key=lambda s: (1 if s.get("lastResort") else 0, 1 if sheltered(s) else 0, -s["megabytes"], 0 if s["suspended"] else 1) + order_key(s))""")
sub("""    if level in ("guard", "danger") and (not quiet or crossed):""", """    if level == "guard" and (not quiet or crossed):""")
sub("""            if s["id"] in kept or not s["canSuspend"] or not s["canCancel"] or damped(s):""", """            if s["id"] in kept or not suspendable(s) or damped(s):""")
sub("""    if not (avail < guard or swap_busy):
        actions = [""", """    if not (avail < guard or swap_busy or pressure == 2):
        actions = [""")
sub("""        if "capMegabytes" in kind:
            result[-1]["capMegabytes"] = kind["capMegabytes"]
""", """        if "capMegabytes" in kind:
            result[-1]["capMegabytes"] = kind["capMegabytes"]
        if "capBasisPoints" in kind:
            result[-1]["capBasisPoints"] = kind["capBasisPoints"]
        if "admission" in kind:
            result[-1]["admission"] = kind["admission"]
""")
sub("""    kilobytes = {}
    for row in rows:
        for link in chain(row):
            if link["pid"] in subjects:""", """    for pid in list(subjects):
        row, kind = subjects[pid]
        if kind.get("standalone") and any(link["pid"] in subjects for link in chain(row)[1:]):
            del subjects[pid]

    kilobytes = {}
    for row in rows:
        for link in chain(row):
            if link["pid"] in subjects:""")

sub('''def swaps(fixture):
    return [parse_swap(case["platform"], case["texts"]) for case in fixture["swaps"]]
''', '''def swaps(fixture):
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
    heavy_pids = set(s["pid"] for s in case["subjects"] if s.get("admission") is not None)
    out = []
    for subject in case["subjects"]:
        if subject.get("admission") is None or subject["pid"] in granted_pids:
            continue
        at = by_pid.get(by_pid[subject["pid"]]["parent"]) if subject["pid"] in by_pid else None
        seen = {subject["pid"]}
        blocked = False
        while at is not None and at["pid"] not in seen and at["pid"] > 1 and len(seen) < 256:
            if at["pid"] in granted_pids or at["pid"] in heavy_pids:
                blocked = True
                break
            seen.add(at["pid"])
            at = by_pid.get(at["parent"])
        if not blocked:
            out.append(subject["pid"])
    return sorted(out)
''', 1)
sub('''    elif mode == "--swap":
        print(json.dumps(swaps(fixture), ensure_ascii=False))''', '''    elif mode == "--swap":
        print(json.dumps(swaps(fixture), ensure_ascii=False))
    elif mode == "--growth":
        print(json.dumps([swap_growth(c) for c in fixture["growths"]]))
    elif mode == "--unadmitted":
        print(json.dumps([unadmitted(c) for c in fixture["unadmitted"]]))''', 1)
sub('''("charges", lambda f: [charge(c) for c in f["charges"]]))''', '''("charges", lambda f: [charge(c) for c in f["charges"]]), ("growths", lambda f: [swap_growth(c) for c in f["growths"]]), ("unadmitted", lambda f: [unadmitted(c) for c in f["unadmitted"]]))''', 1)
sub('--others|--holds|--charge|--write|--check', '--others|--holds|--charge|--growth|--unadmitted|--write|--check', 1)
open(PATH, "w", encoding="utf-8").write(text)
print("ok")
