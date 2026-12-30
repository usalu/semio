import json, sqlite3
from pathlib import Path
spec = json.loads(Path(__file__).with_name("find-index-custody-vectors.json").read_text())
owners = spec["owners"]
assert owners["original"]["revision"][:16] == owners["tail"]["revision"][:16]
assert owners["original"]["revision"] != owners["tail"]["revision"]
db = sqlite3.connect(":memory:")
db.execute("create table retained(instance integer, document text, revision text, hit text, primary key(instance, document, revision))")
def key(owner):
    return owner["instance"], owner["document"], owner["revision"]
db.execute("insert into retained values(?,?,?,?)", (*key(owners["original"]), "ready-hit"))
for case in spec["cases"]:
    owner = owners.get(case["query"])
    hit = None if owner is None else db.execute("select hit from retained where instance=? and document=? and revision=?", key(owner)).fetchone()
    assert bool(hit) == case["hit"], case["id"]
    if owner is None:
        temporary = sqlite3.connect(":memory:")
        temporary.execute("create table preview(hit text)")
        temporary.execute("insert into preview values(?)", ("untrusted-preview",))
        temporary.close()
    if case.get("originalAfter"):
        assert db.execute("select hit from retained where instance=? and document=? and revision=?", key(owners["original"])).fetchone() == ("ready-hit",)
assert db.execute("select count(*) from retained").fetchone()[0] == 1
print("five independent SQLite custody cases passed")
