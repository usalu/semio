"""Validate whole-array mutation wire shapes against its authored schema."""
import json
from pathlib import Path
from jsonschema import Draft7Validator
from referencing import Registry, Resource

root = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🧬️mutations")
leaf = root / "🧮️array-format-custody"
schema = json.loads((leaf / "🧬️schema/🔣️.json").read_text())
address = json.loads((root / "🧭️cell-vacancy-address/🔣️.json").read_text())
cases = json.loads((leaf / "🧪️tests/🧫️fixtures/event-cases.json").read_text())
registry = Registry().with_resource(address["$id"], Resource.from_contents(address))
validator = Draft7Validator(schema, registry=registry)
for case in cases:
    assert validator.is_valid(case["value"]) == case["valid"], case["id"]
print(f"{len(cases)} whole-array mutation schema cases passed")
