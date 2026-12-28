import json, pathlib, sqlite3, tomllib
root = pathlib.Path.cwd()
f = json.loads((root / ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️23/GET-SHOOTING-WORKING-END-TO-END/🔣️native-owned-dependency.json").read_text())
manifest = root / f["manifest"]
data = tomllib.loads(manifest.read_text())
assert f["library"] + "::" in (root / f["source"]).read_text()
assert data["dependencies"][f["dependency"]]["path"] == f["path"]
owner = (manifest.parent / f["path"]).resolve()
target = tomllib.loads((owner / "Cargo.toml").read_text())
assert target["package"]["name"] == f["dependency"]
assert target["lib"]["name"] == f["library"]
db = sqlite3.connect(":memory:")
db.execute("create table edges (source text, target text)")
db.execute("insert into edges values (?, ?)", (data["package"]["name"], target["package"]["name"]))
for name in target["dependencies"]:
    db.execute("insert into edges values (?, ?)", (target["package"]["name"], name))
assert not db.execute("select 1 from edges where source = ? and target = ?", (target["package"]["name"], data["package"]["name"])).fetchone()
print("TOML owner, source symbol, direct edge and SQLite direct-cycle check passed")
