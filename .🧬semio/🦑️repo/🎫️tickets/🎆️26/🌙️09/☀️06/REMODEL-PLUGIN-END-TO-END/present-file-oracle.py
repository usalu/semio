import json,sqlite3
from pathlib import Path
p=Path("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🧱️storage-limit/present-file.json")
rows=json.loads(p.read_text());db=sqlite3.connect(":memory:")
for row in rows:
 out=db.execute("select case when ? is null and ? then 'refuse' when ? is null then 'stored' when cast(substr(?,instr(?,'#')+1) as integer)>=65536 then 'refuse' else 'live' end",(row['live'],row['required'],row['live'],row['live'],row['live'])).fetchone()[0]
 assert out==row['expect'],(row,out)
print("SQLite independently confirms five live/stored/refusal outcomes")
