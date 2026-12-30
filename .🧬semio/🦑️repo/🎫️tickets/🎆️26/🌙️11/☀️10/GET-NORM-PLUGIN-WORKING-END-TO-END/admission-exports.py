import json, pathlib, re, sqlite3
r = pathlib.Path.cwd()
t = pathlib.Path(__file__).parent
cases = json.loads((t / "admission-exports.json").read_text())
p = r / "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/🛂️admission/🔁️reinstall/🦀️.rs"
s = p.read_text()
db = sqlite3.connect(":memory:")
db.execute("create table observed(name text, visibility text)")
db.executemany("insert into observed values (?,?)", re.findall(r"(?m)^pub(\(crate\))? fn (heal|publish_argv|guard)\b", s))
observed = {name: scope for scope, name in db.execute("select name, visibility from observed")}
assert {name: observed.get(name) for name in cases["functions"]} == {name: "" for name in cases["functions"]}, observed
print("Three cross-crate admission exports are public")
