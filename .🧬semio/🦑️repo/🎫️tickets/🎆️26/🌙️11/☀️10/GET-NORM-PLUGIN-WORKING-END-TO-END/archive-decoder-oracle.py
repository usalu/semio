import json,pathlib,sqlite3
rows=json.loads(pathlib.Path(__file__).with_name("archive-decoder-vectors.json").read_text())
db=sqlite3.connect(":memory:")
for row in rows:
 action,changed=db.execute("select iif(?1=?2, char(97,100,118,97,110,99,101), char(119,97,105,116)), iif(?1=?2,1,0)",(row["bound"],row["turn"])).fetchone()
 assert (action,changed)==(row["action"],row["changed"]),row["id"]
print("archive decoder custody vectors passed")
