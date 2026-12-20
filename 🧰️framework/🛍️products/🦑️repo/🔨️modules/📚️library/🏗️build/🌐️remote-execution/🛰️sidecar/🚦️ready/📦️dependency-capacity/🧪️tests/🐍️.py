"""Reproduce the neutral dependency capacity verdicts."""

import json
from pathlib import Path

fixtures = json.loads(Path(__file__).with_name("🔣️.json").read_bytes())
measured_after_failure = range(fixtures["failedAtMs"] + 1, fixtures["nowMs"] + 1)

for case in fixtures["cases"]:
    observation = case["observation"]
    fits = (
        observation is not None
        and observation["atMs"] in measured_after_failure
        and observation["maximumPhysicalBytes"] - observation["bytes"] >= 0
    )
    assert fits == case["fits"], case["name"]
    print(json.dumps({"name": case["name"], "fits": fits}))
