import json, sqlite3
from pathlib import Path
r=Path(__file__).parent
for x in json.loads((r/"folder-noop.json").read_text()):
 db=sqlite3.connect(":memory:")
 result=db.execute("select case when ? != ? or ? != ? then \"rejected\" when ? = ? then \"unchanged\" else \"committed\" end",(x["held"],x["current"],x["issuer"],x["writer"],x["stored"],x["candidate"])).fetchone()[0]
 assert result==x["outcome"],(x["name"],result)
 db.close()
print("SQLite: duplicate and stale authority vectors pass")
