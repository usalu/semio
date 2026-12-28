"""🏛️ Independent oracle of the coordinator yield: when the busy hub leaves an action to the other machines."""
import json
import pathlib

fixture = json.loads((pathlib.Path(__file__).parent / "🔣️.json").read_text(encoding="utf-8"))
policy = fixture["policy"]


def coordinator(worker):
    return worker["origin"].endswith(policy["coordinatorOriginSuffix"])


def strained(worker, peak):
    busy = worker["load"] is not None and worker["load"] * 1000 >= worker["cores"] * policy["coordinatorBusyCeilingPermille"]
    return busy or worker["freeMegabytes"] - peak < policy["coordinatorKeptMegabytes"]


def can_ever_take(worker, operation):
    return (
        not coordinator(worker)
        and not worker["draining"]
        and worker["origin"] != operation["requester"]
        and set(operation["requires"]) <= set(worker["properties"])
        and worker["memoryMegabytes"] > operation["peakMegabytes"]
    )


def spared(case):
    operation = case["operation"]
    return any(
        coordinator(hub) and strained(hub, operation["peakMegabytes"]) and any(can_ever_take(other, operation) for other in case["workers"])
        for hub in case["workers"]
    )


failures = [case["name"] for case in fixture["cases"] if spared(case) != case["expected"]["spared"]]
print(json.dumps({"cases": len(fixture["cases"]), "failures": failures}, ensure_ascii=False))
raise SystemExit(1 if failures else 0)
