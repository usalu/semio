from pathlib import Path
import json, re, sqlite3
here = Path(__file__).resolve().parent
root = here.parents[6]
source = root / "🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/👟️kick/🟦️.ts"
case = json.loads((here / "image-kick-import.json").read_text())
text = source.read_text()
match = next(m for m in re.finditer(r"import\s*\{([^}]+)\}\s*from\s*[\"\x27]([^\"\x27]+)", text) if case["symbols"][0] in m.group(1))
assert match
actual = (source.parent / match.group(2)).resolve()
expected = (source.parent / case["relativeOwner"]).resolve()
assert sqlite3.connect(":memory:").execute("select ? = ?", (str(actual),str(expected))).fetchone()[0]
owner = actual.read_text()
assert all(symbol in match.group(1) and re.search(r"export (?:function|type) "+symbol+r"\b",owner) for symbol in case["symbols"])
print("image reclaim owner fixture passed")
