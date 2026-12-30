"""🧮 Independently derive fixture ledger using SQLite byte ordering and SHA-256."""
import hashlib, json, pathlib, sqlite3
v=json.loads(pathlib.Path(__file__).with_name("bim-candidate-ledger.vectors.json").read_text())
db=sqlite3.connect(":memory:")
db.execute("create table rows(path text primary key, kind text, digest text, executable integer, target text)")
h=lambda text: hashlib.sha256(text.encode()).hexdigest()
for row in v["baseline"]:
 db.execute("insert into rows values(?,?,?,?,?)",(row["path"],row["kind"],h(row["content"]) if row["kind"]=="file" else None,int(row.get("executable",False)),row.get("target")))
for row in v["changes"]:
 old=db.execute("select digest,executable from rows where path=?",(row["path"],)).fetchone()
 assert (old[0] if old else None)==(h(row["base"]) if row["base"] is not None else None)
 if row["op"]=="delete": db.execute("delete from rows where path=?",(row["path"],))
 else: db.execute("insert or replace into rows values(?,?,?,?,?)",(row["path"],"file",h(row["after"]),old[1] if old else 0,None))
lines=[]; roots=set()
for path,kind,digest,executable,target in db.execute("select path,kind,digest,executable,target from rows order by cast(path as blob)"):
 roots.add(path.split("/")[0]); lines.append("l\t"+path+"\t"+target+"\n" if kind=="link" else "f\t"+path+"\t"+digest+"\t"+("x" if executable else "-")+"\n")
assert hashlib.sha256("".join(lines).encode()).hexdigest()==v["digest"]
assert sorted(roots,key=lambda value:value.encode())==v["entries"]
print("SQLite candidate ledger vector passed")
