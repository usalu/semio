import json, pathlib, sqlite3
rows=json.loads(pathlib.Path(__file__).with_name("drain-ports-cases-dec13.json").read_text())["cases"]
db=sqlite3.connect(":memory:")
db.execute("create table priority (partition text primary key, position integer)")
db.executemany("insert into priority values (?,?)", [(name,i) for i,name in enumerate(("graph","rust","products","dependencies"))])
for row in rows:
 db.execute("drop table if exists image")
 db.execute("create table image (partition text,born integer,ms integer)")
 db.executemany("insert into image values (?,?,?)", [(x["partition"],x["born"],x["drainMilliseconds"]) for x in row["images"]])
 actual=[x[0] for x in db.execute("select i.partition from image i join priority p on i.partition=p.partition where i.born=1 and i.ms>0 order by p.position")]
 assert actual==row["expected"], (row["name"],actual)
print(f"SQLite drain oracle: {len(rows)} cases passed")
