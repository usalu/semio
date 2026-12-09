import json,sqlite3,sys
f=json.load(sys.stdin); db=sqlite3.connect(":memory:");db.execute("create table last_seen(category text primary key, at integer)");out=[]
for m in f["messages"]:
 t=m["text"]; cat="memory" if t.startswith("[actor] [TRACE] guest linear memory ") else "reactor" if t.startswith("[actor] [TRACE] reactor more-work streak") else "phase" if t.startswith("[actor] [TRACE] turn phase ") else None
 last=db.execute("select at from last_seen where category=?",(cat,)).fetchone() if cat else None;allow=cat is None or last is None or m["ms"]-last[0]>=1000
 if cat and allow:db.execute("insert or replace into last_seen values (?,?)",(cat,m["ms"]))
 out.append(allow)
json.dump(out,sys.stdout)
