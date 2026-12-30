"""🔏️ Independent cache admission and scene-law fixture oracle."""
import json
from pathlib import Path

fixture = json.loads(Path(__file__).with_name("🔣️.json").read_text())
for case in fixture["retryCases"]:
    cached = False
    outcomes = []
    for valid in (False, False, True):
        if not cached:
            cached = valid
        outcomes.append("accept" if cached else "reject")
    assert outcomes == case["attempts"], case
assert len({row["fragment"] for row in fixture["retryCases"]}) == 2
assert {row["rule"] for row in fixture["globalCases"]} == {"unique-entity-ids", "layer-exists", "owner-subject-exists"}
assert {row["rule"] for row in fixture["finishCases"]} == {"matches-content", "at-least-2-points"}
assert {row["rule"] for row in fixture["contentCases"]} <= {row["rule"] for row in fixture["finishCases"]}
