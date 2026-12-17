#!/usr/bin/env python3
"""🔢 Independently compare the canonical decimal-u64 schema with integer arithmetic."""
import json
from pathlib import Path
import random
import re

root = Path(__file__).resolve().parents[7]
schema = root / "🧰️framework/🔨️modules/🎠️kernel/🧬️schema/🔣️pure-command/🔣️.json"
pattern = re.compile(json.loads(schema.read_text(encoding="utf-8"))["$defs"]["DecimalU64"]["pattern"])
rng = random.Random(42)
samples = [str(x) for x in [0, 1, 2**64 - 1, 2**64, 10**20 - 1] + [rng.randrange(10**20) for _ in range(10000)]] + ["00", "+1", "-1", ""]
for text in samples:
    canonical = text.isascii() and text.isdigit() and (text == "0" or text[0] != "0") and int(text) <= 2**64 - 1
    assert bool(pattern.fullmatch(text)) == canonical, text
print(f"u64 schema boundary oracle: {len(samples)} cases passed")
