import json
import math
import pathlib
import sqlite3

root = pathlib.Path.cwd()
editor = root / "✏️s/🔌️plugins/🪺️nest/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor"
cases = json.loads((editor / "🧪️tests/🧫️fixtures/subset-default-volume.json").read_text())
db = sqlite3.connect(":memory:")
for case in cases:
    values = (case["dimensions"] + [0, 0, 0])[:3]
    result = db.execute("SELECT CASE WHEN ? IS NOT NULL THEN ? WHEN ? = 0 THEN 1 WHEN ? IN ('box','part') THEN ? * ? * ? WHEN ? = 'cylinder' THEN pi() * ? * ? * ? ELSE 1 END", (case.get("existing"), case.get("existing"), case["quantity"], case["kind"], *values, case["kind"], values[0], values[0], values[1])).fetchone()[0]
    assert math.isclose(result, case["expected"], rel_tol=1e-14), case
source = (editor / "🧭️dispatch/🦀️.rs").read_text()
assert "rules.target_volume = Some(subset_default_volume(document))" in source
assert "changed_rules(document, document.rules.clone(), field, value)" in source
schema = editor.parent / "🧬️schema"
for path in ["🔺️diff/🔣️.json", "🧬️mutations/📐️change-rules/🧬️schema/🔣️.json", "🧬️mutations/🔣️.json"]:
    definitions = json.loads((schema / path).read_text())["definitions"]
    variants = definitions["Rules3dEdit"]["oneOf"]
    assert sum(row.get("properties", {}).get("kind", {}).get("const") == "objectiveWithTarget" for row in variants) == 1
print(f"SQLite independently confirmed {len(cases)} subset target vectors; production Rust was not compiled.")
