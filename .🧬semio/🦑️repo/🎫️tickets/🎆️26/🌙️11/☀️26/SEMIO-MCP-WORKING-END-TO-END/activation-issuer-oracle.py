#!/usr/bin/env python3
"""🔢 Independently evaluate mounted activation issuance using Python integers."""
import json
from pathlib import Path

root = Path(__file__).resolve().parents[7]
fixture = root / "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🧊️renderer/📦️kernel-runtime/🏊️kernel-pool/activation-generation.json"
maximum = (1 << 64) - 1
for case in json.loads(fixture.read_text(encoding="utf-8"))["cases"]:
    last = int(case["last"])
    result = []
    for _ in case["expected"]:
        if last == maximum:
            result.append(None)
        else:
            last += 1
            result.append(str(last))
    assert result == case["expected"], case["name"]
print("activation issuer cases passed")
