"""🪓️ Independent Python oracle (standard library only) of the memory safety law of the host warden (2026-12-06): written from the law, sharing no code with the TypeScript implementation. `python3 🐍️.py --run <cases.json>` prints the verdict of every case as JSON, `--write <cases.json>` stores it as `expect`, `--check <cases.json>` fails when the stored one is stale. A case: `host`, `subjects`, `input` (`swapSustained`, `pending`: id to megabytes), `decision` (the raw decision: level, hold, trigger, actions).
@see ../🪓️memory-safety/🔣️.json
@see ../../🪓️memory-safety/🟦️.ts"""
import importlib.util
from pathlib import Path
import json
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
FIXTURE_UPDATE_HELPER = next(parent / "🧰️framework/🔨️modules/🧪️test/🧫️fixture-update/🐍️.py" for parent in Path(__file__).resolve().parents if (parent / "🧰️framework/🔨️modules/🧪️test/🧫️fixture-update/🐍️.py").is_file())
FIXTURE_UPDATE_SPEC = importlib.util.spec_from_file_location("fixture_update", FIXTURE_UPDATE_HELPER)
fixture_update = importlib.util.module_from_spec(FIXTURE_UPDATE_SPEC)
FIXTURE_UPDATE_SPEC.loader.exec_module(fixture_update)
with open(os.path.join(HERE, "..", "..", "🧬️schema", "🔣️.json"), encoding="utf8") as handle:
    POLICY = json.load(handle)["definitions"]["Policy"]["const"]
with open(os.path.join(HERE, "..", "..", "..", "..", "..", "..", "..", "🛍️products", "🦑️repo", "🔨️modules", "📚️library", "🏗️build", "🔣️policy.json"), encoding="utf8") as handle:
    POLICY["memoryLowAvailableBasisPoints"] = json.load(handle)["hostCapacity"]["memory"]["floorBasisPoints"]


def weight(subject):
    return max(subject["megabytes"], subject.get("nonresidentMegabytes") or 0, subject.get("stoppedFootprintMegabytes") or 0)


def hard(host):
    swap = host.get("swapUsedMegabytes")
    if host["pressure"] == "normal" or swap is None or swap < host["totalMegabytes"] * POLICY["memorySwapHardBasisPoints"] // 10000:
        return False
    live = (
        (host.get("swapOutMegabytesPerSecond") or 0) >= POLICY["memoryChurnMegabytesPerSecond"]
        or (host.get("swapGrowthMegabytesPerMinute") or 0) >= POLICY["memoryGrowthMegabytesPerMinute"]
        or (host.get("compressedGrowthMegabytesPerMinute") or 0) >= POLICY["memoryGrowthMegabytesPerMinute"]
    )
    ours = host.get("compressedOwnedMegabytes")
    return live or ours is None or ours >= ((host.get("compressedMegabytes") or 0) + swap) * POLICY["memorySwapHardOwnedShareBasisPoints"] // 10000


def active(host):
    total = host["totalMegabytes"]
    low = host["availableMegabytes"] < total * POLICY["memoryLowAvailableBasisPoints"] // 10000
    moving = (
        (host.get("swapOutMegabytesPerSecond") or 0) >= POLICY["memoryChurnMegabytesPerSecond"]
        or (host.get("swapGrowthMegabytesPerMinute") or 0) >= POLICY["memoryGrowthMegabytesPerMinute"]
        or (host.get("compressedGrowthMegabytesPerMinute") or 0) >= POLICY["memoryGrowthMegabytesPerMinute"]
    )
    return host["pressure"] == "critical" or hard(host) or (low and moving)


def sheltered(subject):
    if subject.get("interactiveService"):
        return True
    return bool(subject.get("service")) and not (subject.get("underService") and weight(subject) >= POLICY["memoryUnderServiceMinimumMegabytes"])


def inside(subject):
    return subject.get("grantMegabytes") is not None and subject["megabytes"] <= subject["grantMegabytes"]


def beyond(subject):
    return max(0, subject["megabytes"] - (subject.get("grantMegabytes") or 0))


def tier(subject):
    return 0 if subject.get("grantMegabytes") is None else 2 if inside(subject) else 1


def queued(subject):
    return subject.get("admission") is not None and subject.get("grantMegabytes") is None and not subject.get("service") and subject.get("unadmitted") != "refused"


def owned(host):
    mine = host.get("compressedOwnedMegabytes")
    return mine is None or mine * 10000 >= ((host.get("compressedMegabytes") or 0) + (host.get("swapUsedMegabytes") or 0)) * POLICY["memoryOwnedShareBasisPoints"]


def safety(host, subjects, swap_sustained, pending, quiet=None):
    total = host["totalMegabytes"]
    compressed = host.get("compressedMegabytes") or 0
    swap = host.get("swapUsedMegabytes") or 0
    now = active(host)
    released = not now and quiet is not None and quiet < POLICY["memoryReleaseSeconds"]
    rows = [
        ("compressed-ceiling", compressed if owned(host) else 0, "memoryCompressed", True),
        ("swap-ceiling", swap, "memorySwap", now),
        ("backing-ceiling", compressed + swap, "memoryBacking", now),
    ]
    free = host.get("swapFreeMegabytes")
    exhausted_now = (
        free is not None
        and swap + free > 0
        and swap * 10000 >= (swap + free) * POLICY["memorySwapFullBasisPoints"]
        and compressed + swap >= total * POLICY["memoryBackingGuardBasisPoints"] // 10000
        and free + max(0, (host.get("swapVolumeFreeMegabytes") or 0) - POLICY["swapDiskReserveMegabytes"]) < POLICY["memoryDeficitMinimumMegabytes"]
        and now
    )
    guard_line = min(POLICY["guardMaximumMegabytes"], max(POLICY["guardMinimumMegabytes"], total * POLICY["guardBasisPoints"] // 10000))
    short = host["pressure"] == "critical" or swap_sustained or hard(host) or host["availableMegabytes"] < guard_line
    moving = short or (host.get("compressedGrowthMegabytesPerMinute") or 0) >= POLICY["memoryGrowthMegabytesPerMinute"]
    depths = []
    guards = []
    for name, value, prefix, live in rows:
        guard = total * POLICY[prefix + "GuardBasisPoints"] // 10000
        danger = total * POLICY[prefix + "DangerBasisPoints"] // 10000
        if live:
            depths.append(0 if name != "compressed-ceiling" and not moving else (2 if name == "compressed-ceiling" or short else 1) if value >= danger else 1 if value >= guard else 0)
        else:
            depths.append(1 if released and value >= guard and (name == "compressed-ceiling" or moving) else 0)
        guards.append(value - guard if live or exhausted_now else 0)
    reached = max([2 if exhausted_now else 0] + depths)
    live_reached = max([2 if exhausted_now else 0] + [d for d, row in zip(depths, rows) if row[3]])
    churn = swap_sustained and (host["pressure"] != "normal" or live_reached >= 1)
    depth = 2 if churn else reached
    trigger = None
    if depth > 0:
        trigger = "swap-churn" if churn and reached < 2 else next(
            (rows[at][0] for at in range(3) if depths[at] == reached and (rows[at][3] or rows[at][1] >= total * POLICY[rows[at][2] + "GuardBasisPoints"] // 10000)),
            "swap-exhausted",
        )
    reach = max([POLICY["memoryDeficitMinimumMegabytes"]] + guards)
    floor = POLICY["memoryVictimMinimumMegabytes"] if hard(host) else max(POLICY["memoryVictimMinimumMegabytes"], reach * POLICY["memoryVictimDeficitBasisPoints"] // 10000)
    worsening = (host.get("compressedGrowthMegabytesPerMinute") or 0) >= POLICY["memoryGrowthMegabytesPerMinute"] or (host.get("swapGrowthMegabytesPerMinute") or 0) >= POLICY["memoryGrowthMegabytesPerMinute"]
    eligible = [s for s in subjects if not s.get("infrastructure") and not s.get("door") and not sheltered(s) and s["canCancel"] and not queued(s) and weight(s) >= max(floor, POLICY["memoryVictimTinyMegabytes"]) and s["id"] not in pending and s.get("label") not in POLICY["memoryProtectedLabels"]]
    everyone = eligible
    relief = sum(weight(s) for s in everyone)
    cleared = relief >= reach
    helpless = reach - relief if depth == 2 and not cleared and all(inside(s) for s in everyone) else 0
    danger_line = min(POLICY["dangerMaximumMegabytes"], max(POLICY["dangerMinimumMegabytes"], total * POLICY["dangerBasisPoints"] // 10000))
    critical_paging = host["pressure"] == "critical" and host["availableMegabytes"] < guard_line and (host.get("swapOutMegabytesPerSecond") or 0) >= POLICY["memoryChurnMegabytesPerSecond"]
    dire = exhausted_now or host["availableMegabytes"] < danger_line or critical_paging
    eligible = everyone if cleared or critical_paging else [s for s in everyone if not inside(s)]
    deficit = min(reach, sum(weight(s) for s in eligible)) if depth == 2 else 0
    suspend = []
    freed = sum(pending.values())
    chosen = []
    if depth == 2:
        taken = {entry[0] for entry in chosen}
        rest = [s for s in eligible if s["id"] not in taken]
        rest.sort(key=lambda s: (1 if inside(s) else 0, 1 if s.get("capCritical") else 0, 1 if s.get("lastResort") else 0, 1 if s["kind"] in POLICY["memoryForeignKinds"] else 0, 0 if s["suspended"] else 1, tier(s), -beyond(s), 0 if weight(s) >= deficit else 1, s["elapsedSeconds"] if weight(s) >= deficit else -weight(s), s["elapsedSeconds"], -weight(s), s["pid"]))
        swap_used = host.get("swapUsedMegabytes") or 0
        relieved = sum((s.get("nonresidentMegabytes") or 0) for s in subjects if s["suspended"])
        ours = host.get("compressedOwnedMegabytes")
        if ours is not None:
            ours = max(0, ours - relieved)
        elif all(isinstance(s.get("nonresidentMegabytes"), (int, float)) for s in subjects):
            ours = sum(s["nonresidentMegabytes"] for s in subjects if not s["suspended"])
        else:
            ours = None
        unmanaged = not exhausted_now and not hard(host) and trigger in ("swap-churn", "swap-ceiling") and (ours is None or ours * 10000 < POLICY["memoryChurnManagedShareBasisPoints"] * ((host.get("compressedMegabytes") or 0) + swap_used))
        per_tick = POLICY["memoryTerminateMaximumPerTick"] if worsening else 1
        acted = 0
        deferred = []

        def act(subject):
            nonlocal acted, freed
            pause = subject["canSuspend"] and not subject["suspended"] and (subject.get("capCritical") or (trigger == "swap-churn" and subject.get("growing") and subject["megabytes"] <= POLICY["suspendFootprintMaximumMegabytes"]) or (inside(subject) and not dire))
            acted += 1
            if pause:
                suspend.append(subject["id"])
                return
            chosen.append((subject["id"], trigger))
            freed += weight(subject)

        def skipped(subject):
            pause = subject["canSuspend"] and not subject["suspended"] and (subject.get("capCritical") or (trigger == "swap-churn" and subject.get("growing") and subject["megabytes"] <= POLICY["suspendFootprintMaximumMegabytes"]) or (inside(subject) and not dire))
            return (subject["suspended"] and not dire) or (inside(subject) and not dire and not pause) or (subject.get("pauseIneffective") and not dire) or (unmanaged and (ours is not None or not pause))

        def full():
            return freed >= deficit or acted >= per_tick or len(chosen) >= POLICY["memoryTerminateMaximumPerTick"]

        for subject in rest:
            if full():
                break
            if skipped(subject):
                continue
            if subject["kind"] in POLICY["memoryForeignKinds"] or weight(subject) * 10000 < POLICY["memoryReliefBasisPoints"] * deficit:
                deferred.append(subject)
                continue
            act(subject)
        if freed < deficit and freed + sum(weight(s) for s in deferred) >= deficit:
            for subject in deferred:
                if full():
                    break
                act(subject)
    return {
        "depth": depth,
        "trigger": trigger,
        "deficitMegabytes": deficit,
        "terminate": [{"id": entry[0], "trigger": entry[1]} for entry in chosen],
        "suspend": suspend,
        "helplessMegabytes": helpless,
        "inFlightMegabytes": sum(pending.values()),
        "suspendBlocked": depth == 2,
        "resumeBlocked": depth == 2,
        "underServiceMinimumMegabytes": POLICY["memoryUnderServiceMinimumMegabytes"],
    }


def apply(decision, verdict, subjects):
    if verdict["depth"] == 0:
        return {"level": decision["level"], "hold": decision["hold"], "trigger": decision["trigger"], "actions": decision["actions"]}
    services = {s["id"] for s in subjects if sheltered(s)}
    ended = {entry["id"] for entry in verdict["terminate"]}
    actions = []
    for action in decision["actions"]:
        if action["id"] in ended:
            continue
        if verdict["depth"] == 2 and (verdict["terminate"] or verdict["inFlightMegabytes"] > 0) and action["action"] == "cancel" and action["reason"] == "danger":
            continue
        if verdict["suspendBlocked"] and action["action"] == "suspend":
            continue
        if verdict["resumeBlocked"] and action["action"] == "resume" and action["id"] not in services:
            continue
        actions.append(action)
    actions = [a for a in actions if a["id"] not in verdict["suspend"]] + [{"action": "suspend", "id": i, "reason": "danger"} for i in verdict["suspend"]]
    actions += [{"action": "cancel", "id": entry["id"], "reason": "danger"} for entry in verdict["terminate"]]
    level = "danger" if verdict["depth"] == 2 else ("guard" if decision["level"] == "calm" else decision["level"])
    trigger = verdict["trigger"] if verdict["depth"] == 2 or decision["level"] == "calm" else decision["trigger"]
    return {"level": level, "hold": True, "trigger": trigger, "actions": actions}


def run(case):
    verdict = safety(case["host"], case["subjects"], case["input"]["swapSustained"], case["input"].get("pending", {}), case["input"].get("quietSeconds"))
    return {"safety": verdict, "applied": apply(case["decision"], verdict, case["subjects"])}


def main():
    mode, path = sys.argv[1], sys.argv[2]
    with open(path, encoding="utf8") as handle:
        document = json.load(handle)
    results = [run(case) for case in document["cases"]]
    if mode == "--run":
        print(json.dumps(results))
    elif mode == "--expect":
        for case, result in zip(document["cases"], results):
            case["expect"] = result
        print(fixture_update.expect_fixture(path, json.dumps(document, ensure_ascii=False, indent=1) + "\n"))
    else:
        sys.exit("usage: --run|--expect <cases.json>")


if __name__ == "__main__":
    main()
