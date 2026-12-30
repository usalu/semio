from pathlib import Path
import json, sys, tomllib
root = Path(sys.argv[1])
registry = root / "📦️packages/🦀️rust/📋️native"
members = tomllib.loads((root / "Cargo.toml").read_text())["workspace"]["members"]
rows = json.loads((registry / "🔣️.json").read_text())["packages"]
expected = {f"{member}/Cargo.toml": tomllib.loads((root / member / "Cargo.toml").read_text())["package"]["name"] for member in members}
actual = {row["manifest"]: row["name"] for row in rows if row["check"] and row["test"]}
test = json.loads((registry / "🧪️tests/🔣️.json").read_text())
assert len(rows) == len(actual) == len(expected) == test["expectedPackages"] == 51
assert actual == expected
assert set(test["requiredPackages"]).issubset(set(expected.values()))
print(f"Independent tomllib verified {len(expected)} check/test owners and the fixture")