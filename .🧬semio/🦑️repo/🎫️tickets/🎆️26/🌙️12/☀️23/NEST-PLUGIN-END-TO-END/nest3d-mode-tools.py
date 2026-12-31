from pathlib import Path
import json, re, sqlite3
base = Path("✏️s/🔌️plugins/🪺️nest/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor")
fixture = json.loads(Path(__file__).with_name("nest3d-mode-tools.json").read_text())
mode = (base / "🎭️modes/✏️edit/🦀️.rs").read_text()
assembly = (base / "🚀️editor-assembly/🦀️.rs").read_text()
constants = {}
for name in ("nest", "transform", "measure"):
    source = (base / ("🎭️modes/✏️edit/🛠️tools/" + {"nest":"🪺️nest", "transform":"✋️transform", "measure":"📏️measure"}[name] + "/🦀️.rs")).read_text()
    for key, value in re.findall(r'pub const (\w+): &str = "([^"]+)";', source): constants[name + "::" + key] = value
refs = re.search(r"tools:\s*\[([^]]+)\]", mode).group(1).split(",")
actual = [constants[x.strip()] for x in refs if x.strip()]
registered = re.findall(r"\.tool\(tools::(nest|transform|measure)::(definition|fill_definition)\(", assembly)
names = [constants[name + ("::FILL_TOOL_ID" if method == "fill_definition" else "::TOOL_ID")] for name, method in registered]
db = sqlite3.connect(":memory:")
db.execute("create table wanted(id text primary key)")
db.execute("create table registered(id text primary key)")
db.execute("create table mode(id text primary key)")
db.executemany("insert into wanted values (?)", [(x,) for x in fixture["tools"]])
db.executemany("insert into registered values (?)", [(x,) for x in names])
db.executemany("insert into mode values (?)", [(x,) for x in actual])
for left,right in (("wanted","registered"),("registered","mode"),("mode","registered")):
    missing = db.execute(f"select id from {left} except select id from {right}").fetchall()
    assert not missing, (left,right,missing)
print("3D editor tool roster and mode agree with fixture (SQLite)")
