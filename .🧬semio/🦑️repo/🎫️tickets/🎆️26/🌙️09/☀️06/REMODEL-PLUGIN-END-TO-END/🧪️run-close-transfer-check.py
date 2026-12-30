from pathlib import Path
import json, sqlite3, sys
root = Path(__file__).resolve().parent
path = Path.cwd() / "✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧵️reconstruction-session/🏃️run-job/🦀️.rs"
source = path.read_text()
fixture = json.loads((root / "🧫️run-close-transfer.json").read_text())
start = source.index("            let remnant = RunRemnant")
end = source.index("\n        })?;", start)
part = source[start:end]
db = sqlite3.connect(":memory:")
for owner in fixture["owners"]:
    assert db.execute("select ? in (select value from json_each(?))", (owner, json.dumps(fixture["owners"]))).fetchone()[0]
    assert f"{owner}:" in part, f"{owner} is not moved into the controlled owner"
    assert f"self.{owner} = remnant.{owner}" in part, f"{owner} is not restored on refusal"
print("all selected owners appear in the actual transfer and refusal branch")
