#!/usr/bin/env python3
"""🧮 Independently evaluate the guest incarnation fixture with Python integers."""
import json
from pathlib import Path

root = Path(__file__).resolve().parents[7]
fixture = root / "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🪆️children/🧪️tests/incarnation.json"
maximum = (1 << 64) - 1
for case in json.loads(fixture.read_text(encoding="utf-8"))["cases"]:
    value = int(case["start"])
    for step in case["steps"]:
        if step in ("commit", "reset-commit") and value < maximum:
            value += 1
        elif step not in ("commit", "reset-commit", "edit", "refuse", "reset-refused", "settlement-fault"):
            raise ValueError(f"unknown step: {step}")
    assert str(value) == case["expected"], case["name"]
print("incarnation cases passed")
