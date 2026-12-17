"""🧮️ Verifies clipboard reference shifts with openpyxl's independent translator."""
import json
from pathlib import Path
from openpyxl.formula.translate import Translator

workspace = next(path for path in Path(__file__).parents if (path / "🧰️framework").is_dir())
fixture = workspace / "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/📋️clipboard/🧪️tests/🧫️fixtures/formula-paste.json"
for case in json.loads(fixture.read_text())["native"]:
    assert Translator(case["formula"], origin=case["source"]).translate_formula(case["target"]) == case["translated"]
print("formula translation oracle passed")
