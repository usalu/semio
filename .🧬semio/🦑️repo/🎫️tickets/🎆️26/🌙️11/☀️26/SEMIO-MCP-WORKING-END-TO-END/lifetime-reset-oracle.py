#!/usr/bin/env python3
"""🔐 Evaluate lifecycle tuple reuse from the neutral reset fixture."""
import json
from pathlib import Path

root = Path(__file__).resolve().parents[7]
path = root / "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🚪️lifetime/🧪️tests/🧫️fixtures/reset-fence.json"
fixture = json.loads(path.read_text(encoding="utf-8"))
for case in fixture["cases"]:
    first = (case["firstActivation"], fixture["instanceId"], 1)
    second = (case["secondActivation"], fixture["instanceId"], 1 if case["reset"] else 2)
    assert (first == second) == case["same"], case["name"]
print("lifetime reset cases passed")
