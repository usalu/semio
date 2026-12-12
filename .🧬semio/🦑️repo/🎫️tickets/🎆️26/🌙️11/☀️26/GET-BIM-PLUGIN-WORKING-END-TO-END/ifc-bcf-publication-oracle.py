from pathlib import Path
import json,sqlite3
p=Path(__file__).parent;contract=json.loads((p/"ifc-bcf-publication-contract.json").read_text());vectors=json.loads((p/"ifc-bcf-publication-vectors.json").read_text());db=sqlite3.connect(":memory:")
db.execute("create table phase (n integer primary key, name text unique)");db.executemany("insert into phase values (?, ?)",enumerate(contract["phases"]))
for row in vectors["cases"]:
    selected=db.execute("select name from phase where n < coalesce((select min(n) from phase where name in (?,?)),(select count(*) from phase)) order by n",(row["cancelBefore"],row["failureAt"])).fetchall()
    done=[r[0] for r in selected];assert done==row["completed"],row["id"];assert ("publish" in done)==row["published"],row["id"]
print("SQLite independently verified 14 cancellation/failure boundaries and complete publication")
