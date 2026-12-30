import json
from pathlib import Path

cases = json.loads(Path(__file__).with_name("release-handoff-readiness-cases.json").read_text())
for case in cases:
    first = {"pass": True, "capture": "c" * 64, "evidence": "d" * 64}
    second = first.copy()
    if case["change"] == "capture":
        second["capture"] = "e" * 64
    elif case["change"] == "evidence":
        second["evidence"] = "e" * 64
    elif case["change"] == "failed":
        second["pass"] = False
    assert (first["pass"] and second["pass"] and first == second) == case["accepted"], case["name"]
print(f"{len(cases)} independent readiness vectors passed")
