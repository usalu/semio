"""⏲️ Independent Python oracle (standard library only) of the bounded wait of a capacity request: what a request can count on while long-lived services keep their memory, and when it is refused.

The model, not the implementation:
1. a machine of `total` MB with `foreign` MB held by other applications keeps `floor` MB free and books at most `total - floor` MB (budget);
2. everything of ours that is not long-lived (an operation outside `longLivedOperations`) ends sooner or later and frees what it holds; long-lived grants stay and book their whole reservation;
3. `soon` is the most a request could get then: `min(total - foreign - held by services - floor, budget - booked by services)`; `drain` the same with every grant ended (the old ceiling);
4. a request is admitted at the first tick its least need fits the room it has now (the memory nobody holds, within what is not booked);
5. it is refused as `unreachable` once its least need exceeded `drain` for `unreachableMilliseconds` unbroken (the old rule, a dip restarts it), and as `service-held` once the ticks at which services stood in its way (its least need exceeded `soon` while a long-lived grant ran) summed to `serviceHeldMilliseconds`, a step counting at most `heartbeatMilliseconds` and never restarted.

`python3 🐍️.py` prints the holds and the timeline of every scenario of the fixture as JSON; `--check` compares it with expected.json."""
import json
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
FIX = json.loads((HERE / "🧫️fixtures" / "🔣️.json").read_text(encoding="utf-8"))
MEM, WAIT = FIX["policy"]["memory"], FIX["policy"]["wait"]
LONG = set(WAIT["longLivedOperations"])


def floor_of(total):
    return min(total, max(MEM["floorMinimumMegabytes"], min(MEM["floorMaximumMegabytes"], total * MEM["floorBasisPoints"] // 10000)))


def ceilings(total, foreign, grants, least):
    floor = floor_of(total)
    ours = [g for g in grants if "lentSinceMs" not in g and "nestedIn" not in g]
    services = [g for g in ours if g["operation"] in LONG]
    shorts = [g for g in ours if g["operation"] not in LONG]
    budget = (total - floor) * MEM["budgetBasisPoints"] // 10000
    available = total - foreign - sum(g["observedMegabytes"] for g in grants)
    drain = min(available + sum(g["observedMegabytes"] for g in ours), total) - floor
    drain = min(drain, budget)
    held = sum(g["reservedMegabytes"] for g in services)
    soon = max(0, min(min(available + sum(g["observedMegabytes"] for g in shorts), total) - floor, budget - held))
    holders = sorted(({"label": g.get("label") or "%s %s" % (g["operation"], g["id"][:6]), "jobs": g["jobs"], "megabytes": g["reservedMegabytes"]} for g in services), key=lambda h: (-h["megabytes"], h["label"]))
    return {"floor": floor, "drain": drain, "soon": soon, "held": held, "holders": holders, "blocked": bool(services) and least > soon,
            "unreachable": least > drain}


def foreign_at(spec, second):
    value = spec["baseMegabytes"]
    peaks = spec.get("peaks")
    if peaks and second >= peaks["firstSecond"] and (second - peaks["firstSecond"]) % peaks["everySeconds"] < peaks["lengthSeconds"]:
        value = peaks["megabytes"]
    settle = spec.get("settle")
    if settle and second >= settle["fromSecond"]:
        value = settle["megabytes"]
    return value


def live(sc, second):
    return [{**g, "jobs": g.get("jobs", 1)} for g in sc["grants"] if g["fromSecond"] <= second and ("toSecond" not in g or second < g["toSecond"])]


def simulate(sc, bounded):
    since = None
    spent = 0
    last = None
    for second in range(0, sc["horizonSeconds"], sc["tickSeconds"]):
        grants = live(sc, second)
        foreign = foreign_at(sc["foreign"], second)
        c = ceilings(sc["totalMegabytes"], foreign, grants, sc["least"])
        budget = (sc["totalMegabytes"] - c["floor"]) * MEM["budgetBasisPoints"] // 10000
        room = min(sc["totalMegabytes"] - foreign - sum(g["observedMegabytes"] for g in grants) - c["floor"], budget - sum(g["reservedMegabytes"] for g in grants))
        if sc["least"] <= room:
            return {"admittedAtSecond": second, "refusedAtSecond": None, "rule": None}
        if c["unreachable"]:
            since = second if since is None else since
            if (second - since) * 1000 >= WAIT["unreachableMilliseconds"]:
                return {"admittedAtSecond": None, "refusedAtSecond": second, "rule": "unreachable"}
        else:
            since = None
        if bounded:
            if c["blocked"] and last is not None:
                spent += min((second - last) * 1000, WAIT["heartbeatMilliseconds"])
            last = second
            if c["blocked"] and spent >= WAIT["serviceHeldMilliseconds"]:
                return {"admittedAtSecond": None, "refusedAtSecond": second, "rule": "service-held", "holders": c["holders"], "soon": c["soon"], "held": c["held"], "spentMilliseconds": spent}
    return {"admittedAtSecond": None, "refusedAtSecond": None, "rule": None}


def holds():
    out = []
    for case in FIX["holds"]:
        grants = [{**g, "jobs": g.get("jobs", 1)} for g in case["grants"]]
        c = ceilings(case["totalMegabytes"], case["foreignMegabytes"], grants, case["least"])
        out.append({"name": case["name"], "floor": c["floor"], "drain": c["drain"], "soon": c["soon"], "held": c["held"], "holders": c["holders"], "blocked": c["blocked"]})
    return out


def model():
    return {"holds": holds(), "scenarios": {sc["name"]: {"legacy": simulate(sc, False), "bounded": simulate(sc, True)} for sc in FIX["scenarios"]}}


if __name__ == "__main__":
    result = model()
    if "--check" in sys.argv:
        stored = json.loads((HERE / "expected.json").read_text(encoding="utf-8"))
        print("consistent" if stored == result else "differs")
        sys.exit(0 if stored == result else 1)
    print(json.dumps(result, ensure_ascii=False, indent=2))
