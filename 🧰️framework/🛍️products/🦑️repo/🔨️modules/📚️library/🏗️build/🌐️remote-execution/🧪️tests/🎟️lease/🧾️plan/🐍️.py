"""🧾️ Independent model of the plan a lent job hands on: the job gets the whole booking as its share and no fixed block beside it. Prints per case the plan the job has to hand on and what the native Cargo session makes of it."""
import json
from pathlib import Path

cases = json.loads((Path(__file__).parent / "🔣️.json").read_text(encoding="utf-8"))["cases"]
found = {}
for case in cases:
    fixed, share, jobs = 0, case["megabytes"], 1
    memory = jobs * share
    assert fixed + memory == case["megabytes"], "the plan must name the whole booking"
    found[case["id"]] = {"jobs": jobs, "memoryMegabytes": memory, "fixedMegabytes": fixed, "reservedMegabytes": fixed + memory, "broker": memory > 0}
print(json.dumps(found))
