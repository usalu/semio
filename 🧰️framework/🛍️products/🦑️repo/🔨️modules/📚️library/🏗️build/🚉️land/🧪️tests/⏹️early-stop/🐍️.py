"""⏹️ Independent oracle of the early stop of a landing: re-derives from each scripted case which gates start, how every row ends, why a skipped one is skipped and what the landing's result is; exits non-zero naming every case that differs from the fixture."""
import json, os, sys

CHEAP = ["lock-sync", "debug-lines", "dangling-imports", "limits", "rust-workspace"]
SLOW = ["typecheck", "rust", "tests"]


def derive(case):
    """One case: the cheap checks first, then the slow ones in the order they finish; `tight` leaves no memory for `tests` until a gate ended."""
    if case.get("cancel"):
        return {"result": "cancelled"}
    rows = {gate: "failed" if gate in case["cheap"] else "passed" for gate in CHEAP}
    rows.update({"suite-law": "skipped", "bench": "passed"})
    reasons, started = {}, []
    ending = [gate for gate in CHEAP if rows[gate] == "failed"]
    if not ending:
        started = [gate for gate in SLOW if not (case.get("tight") and gate == "tests")]
    for gate in sorted(SLOW, key=lambda name: case["gates"][name]["step"]):
        if ending:
            rows[gate] = "skipped"
            reasons[gate] = {"kind": "cancelled" if gate in started else "not-run", "gates": list(ending)}
            continue
        if gate not in started:
            started.append(gate)
        ends = case["gates"][gate]["ends"]
        rows[gate] = {"passed": "passed", "live-red": "passed", "unverified": "unverified"}.get(ends, "failed")
        if ends == "caused":
            ending = [gate]
        if case.get("tight") and "tests" not in started and not ending:
            started.append("tests")
    if ending:
        rows["bench"] = "skipped"
        reasons["bench"] = {"kind": "not-run", "gates": list(ending)}
    result = "failed" if "failed" in rows.values() else "retry-later" if "unverified" in rows.values() else "passed"
    return {"result": result, "started": started, "rows": rows, "reasons": reasons}


def same(left, right):
    for key in set(left) | set(right):
        mine, theirs = left.get(key), right.get(key)
        if (sorted(mine) != sorted(theirs)) if key == "started" else mine != theirs:
            return False
    return True


def ends(entry):
    """Whether one finished check settles that the landing cannot pass."""
    row = entry["row"]
    return row["status"] == "failed" and not entry["thrown"] and (row["id"] in CHEAP or (row.get("verdict") == "caused" and bool(row.get("blame"))))


table = json.load(open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "🔣️.json"), encoding="utf-8"))
wrong = [case["name"] for case in table["cases"] if not same(derive(case), case["expected"])]
wrong += ["order %d" % at for at, row in enumerate(table["order"]) if sorted(row["files"], key=lambda name: name not in row["first"]) != row["expected"]]
wrong += ["end %d" % at for at, entry in enumerate(table["ends"]) if ends(entry) != entry["expected"]]
if wrong:
    sys.exit("differs: " + ", ".join(wrong))
print(len(table["cases"]) + len(table["order"]))
