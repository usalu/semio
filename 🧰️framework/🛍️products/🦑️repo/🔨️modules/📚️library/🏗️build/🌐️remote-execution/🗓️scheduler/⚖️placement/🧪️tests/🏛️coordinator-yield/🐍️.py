"""🏛️ Independent oracle of the coordinator rule: the hub executes nothing for other machines, and an action is placed only on a worker that may take it."""
import json
import pathlib

fixture = json.loads((pathlib.Path(__file__).parent / "🔣️.json").read_text(encoding="utf-8"))
suffix = fixture["policy"]["coordinatorOriginSuffix"]


def reserved(worker, operation):
    asker = operation["requester"] or operation["submittedBy"]
    return asker is not None and asker != worker["origin"] and worker["origin"].endswith(suffix)


def may_take(worker, operation):
    return (
        not reserved(worker, operation)
        and worker["headroom"]
        and not worker["draining"]
        and worker["origin"] != operation["requester"]
        and set(operation["requires"]) <= set(worker["properties"])
        and worker["freeMegabytes"] >= operation["peakMegabytes"]
    )


def holds(case):
    operation, expected = case["operation"], case["expected"]
    takers = {worker["origin"] for worker in case["workers"] if may_take(worker, operation)}
    placed = expected["assigned"] in takers if takers else expected["assigned"] is None
    return placed and any(reserved(worker, operation) for worker in case["workers"]) == expected["reserved"]


failures = [case["name"] for case in fixture["cases"] if not holds(case)]
print(json.dumps({"cases": len(fixture["cases"]), "failures": failures}, ensure_ascii=False))
raise SystemExit(1 if failures else 0)
