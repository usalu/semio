from pathlib import Path
import json,sqlite3
root=Path("🧰️framework/🔨️modules/🎒️pack/🌱️value/🛬️decode/🫴️receiving")
fixture=json.loads((root/"📖️source/🧪️tests/🔣️.json").read_text())
db=sqlite3.connect(":memory:")
for row in fixture["cases"]:
 data=bytes(row["bytes"]); start,end=row["range"]; expected=bytes(row["expected"])
 assert 0<=start<=end<=len(data)
 assert db.execute("select substr(?, ?, ?)",(data,start+1,end-start)).fetchone()[0]==expected
 for i in range(len(data)+1):
  actual=data[i] if start<=i<end else None
  oracle=db.execute("select case when ? >= ? and ? < ? then substr(hex(?),2*?+1,2) else null end",(i,start,i,end,data,i)).fetchone()[0]
  if actual is None: assert oracle is None
  else: assert oracle==f"{actual:02X}"
  if start<=i<end:
   length=min(end-i,2-i%2)
   assert db.execute("select substr(?, ?, ?)",(data,i+1,length)).fetchone()[0]==data[i:i+length]
print(f"{len(fixture['cases'])} absolute range and paged-prefix fixture cases agree with SQLite")
