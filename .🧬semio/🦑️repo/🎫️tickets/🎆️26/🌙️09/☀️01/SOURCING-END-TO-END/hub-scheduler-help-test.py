from pathlib import Path
import json, sqlite3
r=Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🗂️registry/🔣️.json")
f=json.loads((Path(__file__).parent/"hub-scheduler-help.json").read_text())
data=json.loads(r.read_text())
c=sqlite3.connect(":memory:")
c.execute("create table document (v text)")
c.execute("insert into document values (?)",(json.dumps(data),))
rows=c.execute("select value from document,json_tree(document.v) where json_tree.type=\"object\" and json_extract(value,\"$.id\")=\"dev\"").fetchall()
assert len(rows)==1
row=json.loads(rows[0][0])
assert f["synopsis"] in row["synopsis"]
for lang in ("en","de"): assert f[lang] in row["summary"][lang]
print("hub scheduler help: 3 checks passed")
