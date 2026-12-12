from pathlib import Path
import json,sqlite3
vectors=json.loads((Path(__file__).parent/"ifc-bcf-retirement-slot-vectors.json").read_text())
db=sqlite3.connect(":memory:")
for v in vectors:
 r=db.execute("select case when :source=1 and :active=0 and :grant=1 and :supported=1 then 0 else :source end, case when :active=1 and :terminal=1 and :grant=1 then 0 when :source=1 and :active=0 and :grant=1 and :supported=1 then 1 else :active end, case when :source=0 and :active=0 then 1 else 0 end",v).fetchone()
 assert r==(v['next_source'],v['next_active'],v['done']),v['name']
print(len(vectors),'SQLite ownership vectors pass')
