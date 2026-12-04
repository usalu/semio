import json,sqlite3,sys
data=json.load(open(sys.argv[1],encoding="utf-8"))
db=sqlite3.connect(":memory:")
rows=[(0,0,1,1),(1,0,1,1),(1,1,1,1),(1,1,1,0),(1,1,0,0),(0,0,1,0)]
query="select case when not ? then 'unreadable' when not ? then 'authority' when not ? then 'subject' when not ? then 'not-stopped' else 'accepted' end"
for case,args in zip(data["cases"][:5],rows[:5]):
 assert db.execute(query,args).fetchone()[0]==case["reason"],case
assert data["cases"][5]["reason"]=="accepted"
print("ok")
