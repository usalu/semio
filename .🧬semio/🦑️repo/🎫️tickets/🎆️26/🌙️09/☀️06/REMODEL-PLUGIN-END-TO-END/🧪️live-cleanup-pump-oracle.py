"""🔮️ Closed-form oracle of the `livePump` rows, independent of the Rust gate: turns with the pump limit and without it (the unbounded loop). Usage (repo root): python3 <this file>."""
import json, math, pathlib, sys

fixture = pathlib.Path("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🔄️turn/⏱️quiet-slice-turn/🔣️.json")
law = json.loads(fixture.read_text(encoding="utf-8"))["livePump"]
failed = 0
for row in law["rows"]:
    slice_us = max(8_000, row["turnRemainingUs"] // 16)
    sliced = max(1, math.ceil(slice_us / row["unitUs"])) if row["funded"] else 1
    bounded = law["limit"] if row["urgent"] else min(law["limit"], sliced)
    unbounded = max(law["limit"], sliced) if row["urgent"] else sliced
    turns = math.ceil(row["pumps"] / bounded)
    failed += turns != row["turns"]
    print(f'{"ok  " if turns == row["turns"] else "FAIL"} turns={turns} without-limit={math.ceil(row["pumps"] / unbounded)} {row["name"]}')
sys.exit(1 if failed else 0)
