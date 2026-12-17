"""🎯️ Compare the proposed guarded removal law to independent SQLite."""
from pathlib import Path
import json,sqlite3
cases=json.loads(Path(__file__).with_name("iso-selection-remove-contract.json").read_text())
for case in cases:
 base=case["base"];index=case["index"];ident=case["expectedId"]
 accepted=bool(ident) and base.count(ident)==1 and index<len(base) and base[index]==ident
 expected=base[:index]+base[index+1:] if accepted else base[:]
 assert accepted==case["accepted"] and expected==case["after"],case
 db=sqlite3.connect(":memory:");db.execute("create table rows (position integer primary key, id text not null)");db.executemany("insert into rows values (?,?)",enumerate(base))
 if ident and db.execute("select count(*) from rows where id=?",(ident,)).fetchone()[0]==1:
  db.execute("delete from rows where position=? and id=?",(index,ident))
 result=[x[0] for x in db.execute("select id from rows order by position")]
 assert result==expected,(case,result)
print(f"{len(cases)} proposed guarded removal cases agree with SQLite")
