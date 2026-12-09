"""🐍️ Independent Python oracle (standard library only) of elastic reservations read off the measured curve of an operation. A grant that retains its reservation is charged its whole reservation during the initial ramp window (60 s and three heartbeats), then its charge converges within the authored window to what it holds plus a growth margin: the largest of a floor, a factor times the steepest rise between two heartbeats within the rise window and a share of what the measured peak of its class still adds above what it holds. Its own past peak is no floor. A graph plan keeps its peak rule. The charge of a settled retained grant stays the smaller of this and the older settle rule. A grant whose resident set rises by the whole margin asks its reservation back as an in-place growth, which fits when the host carries the reservation in the world where the grant itself is released, and which preempts the lowest-priority youngest grant when every grant waits for its growth. `python3 🐍️.py` prints the charges, headroom and verdicts of every scenario of `../🧫️fixtures/🔣️.json` as one JSON line. It shares no code with the TypeScript implementation."""
import json
import math
import os

HERE = os.path.dirname(os.path.abspath(__file__))
FIX = json.load(open(os.path.join(HERE, "..", "🧫️fixtures", "🔣️.json"), encoding="utf-8"))
POLICY = json.load(open(os.environ.get("POLICY") or os.path.join(HERE, *[".."] * 7, "🛍️products", "🦑️repo", "🔨️modules", "📚️library", "🏗️build", "🔣️policy.json"), encoding="utf-8"))["hostCapacity"]
MEMORY = POLICY["memory"]
ELASTIC = MEMORY["elastic"]
HOST = FIX["host"]


def settled(row, age_ms):
    reserved, held = row["reservedMegabytes"], row["observedMegabytes"]
    if row["operation"] != "graph-plan" and age_ms >= MEMORY["settledAfterMilliseconds"] and held > 0:
        return min(reserved, max(math.ceil(held * MEMORY["retainedKeepBasisPoints"] / 10000), held + MEMORY["retainedKeepMegabytes"]))
    return reserved


def margin_of(row):
    held = row["observedMegabytes"]
    return max(ELASTIC["marginMinimumMegabytes"], ELASTIC["riseFactor"] * row.get("riseMegabytes", 0), math.ceil(max(0, row.get("curveMegabytes", 0) - held) * ELASTIC["curveKeepBasisPoints"] / 10000))


def elastic(row, age_ms, with_elastic=True):
    if not with_elastic or "peakMegabytes" not in row or row.get("observations", 0) < ELASTIC["minimumObservations"] or age_ms < ELASTIC["warmupMilliseconds"]:
        return None
    reserved, held = row["reservedMegabytes"], row["observedMegabytes"]
    if row["operation"] == "graph-plan":
        kept = max(held, math.ceil(row["peakMegabytes"] * ELASTIC["planPeakKeepBasisPoints"] / 10000))
        margin = max(ELASTIC["marginMinimumMegabytes"], math.ceil(max(0, reserved - kept) * ELASTIC["classKeepBasisPoints"] / 10000))
    else:
        kept, margin = held, margin_of(row)
    target = min(reserved, kept + margin)
    elapsed = min(age_ms - ELASTIC["warmupMilliseconds"], ELASTIC["convergeMilliseconds"])
    return reserved - (reserved - target) * elapsed // ELASTIC["convergeMilliseconds"]


def charge_of(row, age_ms, with_elastic=True):
    value = elastic(row, age_ms, with_elastic)
    return min(settled(row, age_ms), row["reservedMegabytes"] if value is None else value)


def world(grants, available, with_elastic):
    total = HOST["totalMegabytes"]
    floor = min(MEMORY["floorMaximumMegabytes"], max(MEMORY["floorMinimumMegabytes"], total * MEMORY["floorBasisPoints"] // 10000))
    reserve = min(MEMORY["interactiveReserveMaximumMegabytes"], max(MEMORY["interactiveReserveMinimumMegabytes"], total * MEMORY["interactiveReserveBasisPoints"] // 10000))
    charges, unrealized, committed, held_sum = {}, 0, 0, 0
    for row, age in grants:
        held = row["observedMegabytes"]
        charges[row["id"]] = charge_of(row, age, with_elastic)
        held_sum += held
        unrealized += max(0, charges[row["id"]] - held)
        committed += max(charges[row["id"]], held)
    unmanaged = max(reserve, total - available - held_sum)
    share = total - floor - unmanaged
    return charges, unrealized, min(available - floor - unrealized, share * MEMORY["budgetBasisPoints"] // 10000 - committed)


def grants_of(case):
    rows = []
    for row in FIX["grants"]:
        row = dict(row, **case.get("overrides", {}).get(row["id"], {}))
        rows.append((row, case.get("ages", {}).get(row["id"], row["ageSeconds"]) * 1000))
    return rows


def verdict(megabytes, headroom):
    return "admit" if megabytes <= headroom else "wait"


def scenarios():
    out = []
    for case in FIX["cases"]:
        charges, unrealized, headroom = world(grants_of(case), HOST["availableMegabytes"], case["elastic"])
        out.append({"name": case["name"], "charges": charges, "unrealizedMegabytes": unrealized, "headroomMegabytes": headroom, "verdicts": {w["id"]: verdict(w["megabytes"], headroom) for w in FIX["waiters"]}})
    return out


def timeline():
    spec, rows = FIX["timeline"], []
    for age in spec["ages"]:
        charges, unrealized, headroom = world(grants_of({"ages": {spec["grant"]: age}}), HOST["availableMegabytes"], True)
        rows.append({"ageSeconds": age, "charge": charges[spec["grant"]], "headroomMegabytes": headroom, "verdict": verdict(spec["probeMegabytes"], headroom)})
    return rows


def regrow():
    out = []
    for case in FIX["regrow"]:
        row = next(dict(each, **({"operation": case["operation"]} if "operation" in case else {})) for each in FIX["grants"] if each["id"] == case["grant"])
        age = case.get("age", row["ageSeconds"]) * 1000
        charge = elastic(row, age)
        ask = None
        if row["operation"] != "graph-plan" and charge is not None and charge < row["reservedMegabytes"]:
            if (case["observedNow"] - row["observedMegabytes"]) * 10000 >= margin_of(row) * ELASTIC["regrowBasisPoints"]:
                ask = row["reservedMegabytes"]
        out.append({"name": case["name"], "ask": ask})
    return out


def growth():
    out = []
    for case in FIX["growth"]:
        rows = grants_of({})
        mine = next(row for row, _ in rows if row["id"] == case["grant"])
        others = [(row, age) for row, age in rows if row["id"] != case["grant"]]
        _, _, headroom = world(others, case["availableMegabytes"] + mine["observedMegabytes"], True)
        out.append({"name": case["name"], "headroomMegabytes": headroom, "verdict": verdict(case["ask"], headroom)})
    return out


def preemption():
    spec, out = FIX["preemption"], []
    for case in spec["cases"]:
        grants = [dict(operation="command", reservedMegabytes=g["reserved"], observedMegabytes=g["observed"], id=g["id"], priority=g["priority"], ageMs=g["admittedSecondsAgo"] * 1000) for g in case["grants"]]
        held = {g["id"]: max(charge_of(g, g["ageMs"]), g["observedMegabytes"]) for g in grants}
        asked = {a["grant"]: a["megabytes"] for a in case["asks"]}
        verdict_ = {"kind": "none"}
        if all(g["id"] in asked for g in grants):
            rank = sorted(grants, key=lambda g: (0 if g["priority"] == "batch" else 1, g["ageMs"], g["id"]))
            victims, released = [], 0
            for g in rank:
                victims.append(g["id"])
                released += held[g["id"]]
                if any(owner not in victims and need <= max(0, case["spareMegabytes"]) + released for owner, need in asked.items()):
                    verdict_ = {"kind": "preempt", "victims": victims, "releasedMegabytes": released}
                    break
        out.append({"name": case["name"], **verdict_})
    return out


print(json.dumps({"cases": scenarios(), "timeline": timeline(), "regrow": regrow(), "growth": growth(), "preemption": preemption()}, ensure_ascii=False))
