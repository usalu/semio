"""🐍️ Independent Python oracle (standard library only) of the out-of-memory replay: it replays the recorded host numbers of 2026-11-29 15:14 to 15:24 tick by tick against the decision law of the warden (the independent decision of `../🐍️.py`, which shares no code with the TypeScript implementation) with a simulated kernel and simulated memory, and prints or stores the trajectory.
The simulation (the assumptions the test states): the available memory of a tick is the recorded available memory plus the footprint of every process the law ended before it (the record shows no recovery from the recorded cancels, so none is subtracted); the kernel reports critical while that memory is below `model.criticalBelowAvailableMegabytes` and normal above it; a cancelled subject frees its whole charged footprint, a suspended one frees nothing; a subject keeps the footprint the record charged it.
`python3 🐍️.py --replay` prints the trajectories, `--write` stores them as `expect` of the variants, `--check` fails when the stored ones are stale."""
from pathlib import Path
import importlib.util
import json
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
FIXTURE = os.path.join(HERE, "🧫️fixtures", "🔣️.json")
FIXTURE_UPDATE_HELPER = next(parent / "🧰️framework/🔨️modules/🧪️test/🧫️fixture-update/🐍️.py" for parent in Path(__file__).resolve().parents if (parent / "🧰️framework/🔨️modules/🧪️test/🧫️fixture-update/🐍️.py").is_file())
FIXTURE_UPDATE_SPEC = importlib.util.spec_from_file_location("fixture_update", FIXTURE_UPDATE_HELPER)
fixture_update = importlib.util.module_from_spec(FIXTURE_UPDATE_SPEC)
FIXTURE_UPDATE_SPEC.loader.exec_module(fixture_update)
spec = importlib.util.spec_from_file_location("warden_oracle", os.path.join(HERE, "..", "🐍️.py"))
oracle = importlib.util.module_from_spec(spec)
spec.loader.exec_module(oracle)
KINDS = {kind["name"]: kind for kind in oracle.KINDS}


def subject_of(row):
    kind = KINDS.get(row["kind"])
    base = {"id": "p%d" % row["pid"], "pid": row["pid"], "kind": row["kind"], "elapsedSeconds": 2400 if row["kind"] == "slice-worker" else 300, "megabytes": row["megabytes"], "suspended": row["suspendedAtStart"], "suspendedSeconds": 400 if row["suspendedAtStart"] else 0}
    if kind is None:
        return {**base, "rank": 70, "canSuspend": True, "canCancel": True, "keepsProgress": True, "lastResort": True, "grantMegabytes": 2000}
    out = {**base, "rank": kind["rank"], "canSuspend": "suspend" in kind["actions"], "canCancel": "cancel" in kind["actions"]}
    for key in ("capMegabytes", "capBasisPoints"):
        if key in kind:
            out[key] = kind[key]
    if kind.get("capCritical"):
        out["capCritical"] = True
    return out


def replay(fixture, variant):
    policy = dict(oracle.POLICY)
    total = fixture["totalMegabytes"]
    clear = fixture["model"]["criticalBelowAvailableMegabytes"]
    subjects = [subject_of(row) for row in fixture["subjects"] if row["pid"] not in variant["exclude"]]
    previous = {"level": "calm", "calmTicks": 0}
    freed = 0
    flaps = {}
    resumed = {}
    trace = []
    before = None
    for tick in fixture["ticks"]:
        seconds = tick["second"]
        step = 1 if before is None else max(1, seconds - before)
        before = seconds
        for subject in subjects:
            if subject["suspended"]:
                subject["suspendedSeconds"] += step
            if subject["id"] in resumed:
                resumed[subject["id"]] += step
        available = tick["availableMegabytes"] + freed
        host = {"totalMegabytes": total, "availableMegabytes": available, "swapUsedMegabytes": fixture["host"]["swapUsedMegabytes"], "swapOutMegabytesPerSecond": tick["swapOutMegabytesPerSecond"], "compressedMegabytes": fixture["host"]["compressedMegabytes"], "pressure": "critical" if available < clear else "normal", "swapFreeMegabytes": fixture["host"]["swapFreeMegabytes"], "swapVolumeFreeMegabytes": fixture["host"]["swapVolumeFreeMegabytes"], "intervalMilliseconds": step * 1000}
        shown = []
        for subject in subjects:
            row = dict(subject)
            recent = [at for at in flaps.get(subject["id"], []) if seconds - at < policy["flapWindowSeconds"]]
            if recent:
                row["suspensions"] = len(recent)
            if subject["id"] in resumed and resumed[subject["id"]] < policy["flapWindowSeconds"]:
                row["resumedSeconds"] = resumed[subject["id"]]
            shown.append(row)
        decision = oracle.decide(policy, host, shown, previous)
        taken = []
        for action in decision["actions"]:
            subject = next(s for s in subjects if s["id"] == action["id"])
            taken.append([action["action"], subject["pid"], action["reason"], subject["megabytes"]])
            if action["action"] == "cancel":
                freed += subject["megabytes"]
                subjects.remove(subject)
            elif action["action"] == "suspend":
                subject["suspended"] = True
                subject["suspendedSeconds"] = 0
                flaps.setdefault(subject["id"], []).append(seconds)
            elif action["action"] == "resume":
                subject["suspended"] = False
                subject["suspendedSeconds"] = 0
                resumed[subject["id"]] = 0
        if taken or not trace or trace[-1]["level"] != decision["level"] or trace[-1]["pressure"] != host["pressure"]:
            trace.append({"second": seconds, "availableMegabytes": available, "pressure": host["pressure"], "level": decision["level"], "actions": taken})
        previous = {"level": decision["level"], "calmTicks": decision["calmTicks"], "swapMilliseconds": decision["swapMilliseconds"]}
    return {"trace": trace, "freedMegabytes": freed, "finalAvailableMegabytes": fixture["ticks"][-1]["availableMegabytes"] + freed, "remaining": sorted(s["pid"] for s in subjects)}


def main():
    mode = sys.argv[1] if len(sys.argv) > 1 else "--expect"
    fixture = json.load(open(FIXTURE, encoding="utf-8"))
    results = [replay(fixture, variant) for variant in fixture["variants"]]
    if mode == "--replay":
        print(json.dumps(results, ensure_ascii=False))
    elif mode == "--expect":
        for variant, result in zip(fixture["variants"], results):
            variant["expect"] = result
        print(fixture_update.expect_fixture(FIXTURE, json.dumps(fixture, ensure_ascii=False, indent=1) + "\n"))
    else:
        sys.exit("usage: 🐍️.py --replay|--expect")


if __name__ == "__main__":
    main()
