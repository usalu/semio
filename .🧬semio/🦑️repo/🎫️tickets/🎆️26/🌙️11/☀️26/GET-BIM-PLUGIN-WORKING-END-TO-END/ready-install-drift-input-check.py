import json
import pathlib
import sqlite3

digest="sha256:2db64407fbda497a85b864dc0c56721b49960d68a3d83f153e2126ac96992076"
ledger=pathlib.Path("/Users/ueli/.lv/o/3f08/s/voids.jsonl")
schema=pathlib.Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🧬️schema/🔣️.json")
receipt=pathlib.Path("/Users/ueli/.lv/o/3f08/s/repo-2.receipt.json")
rows=[json.loads(line) for line in ledger.read_text().splitlines() if digest in line]
assert len(rows)==1 and rows[0]["changed"]==29 and rows[0]["used"]==185399
row=rows[0];cut=json.loads(receipt.read_text());assert cut["digest"]==digest and cut["mode"]=="digest"
roots=json.loads(schema.read_text())["definitions"]["NativeSourceInputs"]["const"]["roots"]
db=sqlite3.connect(":memory:");db.execute("create table roots(path text)");db.executemany("insert into roots values(?)",[(root,) for root in roots])
for path in row["first"]:
    inside=db.execute("select exists(select 1 from roots where ?=path or substr(?,1,length(path)+1)=path||'/')",(path,path)).fetchone()[0]
    assert not inside,path
    print(path)
assert len(row["first"])==3
print("SQLite source-root check: 3 retained examples outside readiness native-source roots; 26 paths not retained")
