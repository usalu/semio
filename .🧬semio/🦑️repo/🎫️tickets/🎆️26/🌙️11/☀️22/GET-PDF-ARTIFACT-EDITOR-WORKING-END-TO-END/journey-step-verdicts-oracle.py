"""🧾️ Cross-check the portable journey evidence cases."""
import json
from pathlib import Path

cases = json.loads(Path(__file__).with_name("journey-step-verdicts.json").read_text())["cases"]
for case in cases:
    outcomes = [[step, passed] for step in ("first", "second") for passed in case[step] or [False]]
    assert outcomes == case["wanted"], case["id"]
    assert int(not all(passed for _, passed in outcomes)) == case["exit"], case["id"]
print(len(cases), "independent Python journey evidence cases passed")
