from pathlib import Path
import json
root=Path(__file__).resolve().parents[7]
fixture=json.loads(Path(__file__).with_name("funded-cursor-contract.json").read_text())
assert {row["id"] for row in fixture["cases"]}=={"zero-work","zero-depth","ready","cancelled"}
p=root/"🧰️framework/🔨️modules/🗣️dsl/🧬️schema/🫳️borrowed/🧵️cursor/record.rs"
s=p.read_text();start=s.index("pub fn advance(");end=s.index("\n    pub fn close(",start);body=s[start:end]
assert "projection_requires_funding" in body and "projection_view_funded" in body, "cursor does not route funded source through original effect"
print("funded cursor routing present")
