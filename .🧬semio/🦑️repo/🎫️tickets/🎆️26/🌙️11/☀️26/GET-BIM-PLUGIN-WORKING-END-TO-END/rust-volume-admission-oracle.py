from pathlib import Path
import json,sqlite3
vectors=json.loads(Path(__file__).with_name("rust-volume-admission-vectors.json").read_text())
for case in vectors["cases"]:
 db=sqlite3.connect(":memory:",isolation_level=None);db.execute("create table claims (device integer primary key, id text unique not null)");db.execute("create table cancelled (id text primary key)")
 if case["initialOwner"]:db.execute("insert into claims values (?,?)",(7,case["initialOwner"]))
 requests={row["id"]:row for row in case["requests"]}
 for step in case["steps"]:
  db.execute("begin immediate");key=step["id"];op=step["op"]
  if op=="exit":db.execute("delete from claims where id=?",(key,));result="released"
  elif op=="cancel":db.execute("insert into cancelled values (?)",(key,));result="cancelled"
  else:
   row=requests[key];owner=db.execute("select id from claims where device=?",(row["device"],)).fetchone()
   if db.execute("select 1 from cancelled where id=?",(key,)).fetchone():result="cancelled"
   elif row["kind"]=="borrow":result="borrowed" if owner and owner[0]==row["parent"] else "parent"
   elif owner:result="occupied"
   elif case["free"] is None or case["free"]-case["floor"]<row["need"]:result="space"
   else:db.execute("insert into claims values (?,?)",(row["device"],key));result="admitted"
  assert result==step["expect"],(case["name"],step,result);db.commit()
 db.close()
print("SQLite atomic lifecycle oracle passed seven volume admission scenarios")
