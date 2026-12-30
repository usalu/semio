import pathlib,json,sqlite3
b=pathlib.Path("✏️s/🔌️plugins/📕️norm/📇️registry/🧬️contract/🖥️app-surface")
s=(b/"⌨️command-args-and-dispatch/🦀️.rs").read_text()
rows=json.loads((b/"evaluation-args.json").read_text())
assert "pub fn as_str(&self)" in s or "pub const fn as_str(&self)" in s
db=sqlite3.connect(":memory:")
db.execute("create table vocabulary(token text primary key)")
db.executemany("insert into vocabulary values(?)",[(x,) for x in ("manual","edit","commit","remedy")])
for row in rows:
 if row["result"] is not None:
  token=row["result"]["reason"]
  assert db.execute("select count(*) from vocabulary where token=?",(token,)).fetchone()[0]==1
  assert "Self::"+token.title()+" => "+chr(34)+token+chr(34) in s
print("evaluation reason vocabulary passed")
