from pathlib import Path
import json, re, sqlite3
here = Path(__file__).resolve().parent
root = here.parents[6]
shard = root / "🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🟦️.ts"
case = json.loads((here / "component-usage-import.json").read_text())
source = shard.read_text()
match = re.search(r"import\s*\{\s*" + case["symbol"] + r"\s*\}\s*from\s*[\"\x27]([^\"\x27]+)", source)
assert match
owner = (shard.parent / match.group(1)).resolve()
expected = (shard.parent / case["relativeOwner"]).resolve()
db = sqlite3.connect(":memory:")
assert db.execute("select ? = ?", (str(owner), str(expected))).fetchone()[0]
assert owner.is_file() and ("export async function " + case["symbol"]) in owner.read_text()
print("image usage owner fixture passed")
