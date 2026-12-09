"""🚫 Independent model of the admission of a request that exceeds what the host can give out: the reduced start replaces the minimum as soon as everything the host could give out is below it, and the request is admitted with what is free when that covers the reduced start. Prints the expected decisions; `--check` compares them with the fixture."""
import json
import sys
from pathlib import Path

fixture = json.loads((Path(__file__).resolve().parent / "🧫️fixtures" / "🔣️.json").read_text(encoding="utf-8"))


def decide(case):
    room = case["roomMegabytes"]
    request = fixture["request"]
    need = request["fixedMegabytes"] + request["minimumJobs"] * request["perJobMegabytes"]
    minimum = case.get("minimumMegabytes", need)
    least = case.get("floorMegabytes", minimum) if room < minimum else minimum
    if need <= room:
        return {"verdict": "admit", "reason": "fits", "reservedMegabytes": need}
    if "minimumMegabytes" in case and room >= least:
        return {"verdict": "admit", "reason": "shrunk", "reservedMegabytes": min(need, room)}
    return {"verdict": "wait", "reason": "memory"}


results = [decide(case) for case in fixture["cases"]]
if "--check" in sys.argv:
    wrong = [case["name"] for case, got in zip(fixture["cases"], results) if case["expected"] != got]
    print("consistent" if not wrong else "differs: " + ", ".join(wrong))
    sys.exit(1 if wrong else 0)
print(json.dumps(results, indent=2))
