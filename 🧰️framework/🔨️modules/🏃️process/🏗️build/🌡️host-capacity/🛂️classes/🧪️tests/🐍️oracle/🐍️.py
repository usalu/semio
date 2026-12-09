"""🛂️ Independent Python model of the priority classes and the placement charge: reads {rule, cases} on stdin and writes one answer per case. `python3 oracle --vectors` writes the language-neutral vectors every implementation reproduces; the policy comes from the shared schema."""
import json
import os
import random
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
POLICY = json.load(open(os.path.join(HERE, "..", "..", "🧬️schema", "🔣️.json"), encoding="utf8"))["definitions"]["Policy"]["const"]
RANK = {"land": 3, "agent": 2, "background": 1}


def charge(grant):
    if grant["placement"] == "local":
        return grant["reservedMegabytes"]
    measured = grant["measuredMegabytes"] or 0
    return min(grant["reservedMegabytes"], max(POLICY["clientFootprintFloorMegabytes"], measured))


def order(case):
    rows = sorted(case["waiters"], key=lambda w: (-RANK[w["priorityClass"]], w["arrivedAtMs"], w["id"]))
    return [w["id"] for w in rows]


def suspend(case):
    if case["spare"] >= case["need"]:
        return {"ids": [], "freedMegabytes": 0}
    pool = [g for g in case["grants"] if g["priorityClass"] != "land" and charge(g) > 0]
    pool.sort(key=lambda g: (-g["admittedAtMs"], g["id"]))
    pool = pool[: POLICY["landSuspendLimit"]]
    ids, freed = [], 0
    for g in pool:
        if case["spare"] + freed >= case["need"]:
            break
        ids.append(g["id"])
        freed += charge(g)
    if case["spare"] + freed >= case["need"]:
        return {"ids": ids, "freedMegabytes": freed}
    return {"ids": [], "freedMegabytes": 0}


RULES = {"charge": charge, "order": order, "suspend": suspend}


def grant(g, i):
    return {"id": f"g{i}", "priorityClass": g.choice(["land", "agent", "background"]), "placement": g.choice(["local", "remote"]), "reservedMegabytes": g.choice([0, 512, 3000, 3649]), "measuredMegabytes": g.choice([None, 0, 12, 100, 4000]), "admittedAtMs": g.randrange(5)}


def charge_cases():
    return [{"placement": p, "reservedMegabytes": r, "measuredMegabytes": m} for p in ("local", "remote") for r in (0, 30, 64, 3000) for m in (None, 0, 63, 64, 500, 5000)]


def order_cases():
    g = random.Random(5)
    return [{"waiters": [{"id": f"w{i}", "priorityClass": g.choice(["land", "agent", "background"]), "arrivedAtMs": g.randrange(6)} for i in range(g.randrange(1, 9))]} for _ in range(60)]


def suspend_cases():
    g = random.Random(6)
    named = [{"need": 512, "spare": -2405, "grants": [{"id": f"exec{i}", "priorityClass": "agent", "placement": "remote", "reservedMegabytes": 3000, "measuredMegabytes": None, "admittedAtMs": i} for i in range(5)]},
             {"need": 512, "spare": 600, "grants": []},
             {"need": 512, "spare": 100, "grants": [{"id": "a", "priorityClass": "land", "placement": "local", "reservedMegabytes": 9000, "measuredMegabytes": None, "admittedAtMs": 1}]},
             {"need": 512, "spare": 100, "grants": [{"id": "a", "priorityClass": "agent", "placement": "local", "reservedMegabytes": 300, "measuredMegabytes": None, "admittedAtMs": 1}, {"id": "b", "priorityClass": "agent", "placement": "local", "reservedMegabytes": 300, "measuredMegabytes": None, "admittedAtMs": 2}]}]
    drawn = [{"need": g.choice([256, 512, 4096]), "spare": g.randrange(-3000, 600), "grants": [grant(g, i) for i in range(g.randrange(0, 12))]} for _ in range(80)]
    return named + drawn


GENERATORS = {"charge": charge_cases, "order": order_cases, "suspend": suspend_cases}


def vectors():
    out = {"_comment": "Language-neutral vectors of the priority classes and the placement charge. Inputs are authored by `python3 oracle --vectors`; every expected value is computed by the independent Python model in the same file, never by an implementation under test."}
    for name, generate in GENERATORS.items():
        out[name] = [{"case": case, "expected": RULES[name](case)} for case in generate()]
    return out


if __name__ == "__main__":
    if "--vectors" in sys.argv:
        json.dump(vectors(), sys.stdout, ensure_ascii=False, separators=(", ", ": "))
        sys.stdout.write("\n")
    else:
        request = json.load(sys.stdin)
        json.dump([RULES[request["rule"]](case) for case in request["cases"]], sys.stdout)
