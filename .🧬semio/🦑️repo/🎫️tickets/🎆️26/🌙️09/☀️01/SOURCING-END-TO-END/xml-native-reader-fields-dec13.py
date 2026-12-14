from pathlib import Path
import json, re, sqlite3

root = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📰️xml/🏅️standards/🔖️1.0/🪆️subsets/🧱️base/🚪️io/🪶️sqlite/📸️snapshot/🛬️native")
fixture = json.loads(Path(__file__).with_suffix(".json").read_text())
source = (root / "🦀️.rs").read_text()
fields = (root / "🪆️fields/🦀️.rs").read_text()
declared = set(re.findall(r"(?<![\w:])(\w+)\s*:(?!:)", re.search(r"struct Reader<[^>]+>\s*\{([^}]+)\}", source).group(1)))
used = set(re.findall(r"(?<![\w:])(\w+)\s*:(?!:)", re.search(r"Reader\s*\{([^}]+)\}", fields).group(1)))
db = sqlite3.connect(":memory:")
db.execute("create table fields(name text primary key)")
db.executemany("insert into fields values (?)", [(name,) for name in fixture["fields"]])
assert declared == used == set(fixture["fields"])
assert all(db.execute("select 1 from fields where name=?", (name,)).fetchone() for name in used)
assert "self.control.advance(next - self.position)?" in source
assert "*state.position=reader.position;*state.rows=reader.rows;result" in fields
print("Reader fields and paid cursor agree")
