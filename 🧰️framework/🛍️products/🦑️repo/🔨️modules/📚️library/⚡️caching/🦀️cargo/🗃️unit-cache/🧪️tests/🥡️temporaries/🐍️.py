"""🥡 Independent SQLite oracle for distinct fixed-width attempt directories."""
import json
import sqlite3
import sys

value = json.load(sys.stdin)
db = sqlite3.connect(":memory:")
answer = db.execute("select json_array_length(?1)=2 and json_extract(?1,'$[0]')<>json_extract(?1,'$[1]') and not exists(select 1 from json_each(?1) where length(value)<>?2 or substr(value,1,length(?3))<>?3)", (json.dumps(value["names"]), value["width"], value["prefix"])).fetchone()[0]
print(json.dumps(bool(answer)))
