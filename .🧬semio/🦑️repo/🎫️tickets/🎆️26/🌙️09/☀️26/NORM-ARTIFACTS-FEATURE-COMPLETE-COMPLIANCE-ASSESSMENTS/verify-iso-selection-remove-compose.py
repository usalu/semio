"""🎯️ Check atomic insert/remove composition outcomes independently with SQLite."""
from pathlib import Path
import json,sqlite3
cases=json.loads(Path(__file__).with_name("iso-selection-remove-compose.json").read_text())
for case in cases:
 base=case["base"];a=case["firstInsert"];b=case["secondRemove"]
 rows=base[:];rows.insert(a["index"],a["id"])
 accepted=rows.count(b["expectedId"])==1 and b["index"]<len(rows) and rows[b["index"]]==b["expectedId"]
 outcome=(rows[:b["index"]]+rows[b["index"]+1:]) if accepted else base
 assert accepted==case["accepted"] and outcome==case["after"],case
 db=sqlite3.connect(":memory:");db.execute("create table r (i integer primary key,id text)");db.executemany("insert into r values (?,?)",enumerate(base));db.commit();db.execute("begin");db.execute("update r set i=-i-1 where i>=?",(a["index"],));db.execute("update r set i=-i where i<0");db.execute("insert into r values (?,?)",(a["index"],a["id"]))
 if db.execute("select count(*) from r where id=?",(b["expectedId"],)).fetchone()[0]==1:
  changed=db.execute("delete from r where i=? and id=?",(b["index"],b["expectedId"])).rowcount
 else:changed=0
 if changed==1:db.commit()
 else:db.rollback()
 assert (changed==1)==accepted,case
 result=[row[0] for row in db.execute("select id from r order by i")];assert result==outcome,(case,result)
print(f"{len(cases)} proposed atomic composition cases agree with SQLite")
