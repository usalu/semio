import json
import sqlite3
import re
from pathlib import Path

fixture = json.loads(Path("🧰️framework/🔨️modules/🖱️ui/🧪️tests/🧫️fixtures/🌳️tree-domain-pick/🔣️.json").read_text())
db = sqlite3.connect(":memory:")
row = db.execute("""select json_extract(binding.value, "$.action.scope"), json_extract(binding.value, "$.action.name"), json_extract(binding.value, "$.args.domainId"), json_extract(item.value, "$.key"), json_extract(item.value, "$.component.granularity") from json_each(?1, "$.document.nodes") root, json_each(root.value, "$.bindings") binding, json_each(?1, "$.document.nodes") item where json_extract(root.value, "$.component.type") = "tree" and json_extract(root.value, "$.component.interactionDomain") = json_extract(binding.value, "$.args.domainId") and json_extract(binding.value, "$.trigger") = "activate" and json_extract(item.value, "$.component.type") = "treeItem" """ , (json.dumps(fixture),)).fetchone()
expected = fixture["expected"]
assert row == tuple(expected[k] for k in ("controller", "action", "domainId", "id", "granularity")), row
base = Path("✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor")
app = (base / "🖥️app/🦀️.rs").read_text()
helper = (base / "🧰️scene-helpers/🦀️.rs").read_text()
owner = re.search(r'controller\s*:\s*"([^"]+)"', app).group(1)
scope = re.search(r'RASTER_PLAY_CONTROLLER_ID: &str = "([^"]+)"', helper).group(1)
assert row[0] == scope == owner
print("SQLite packet selection and mounted app scope oracle passed")
