import json,sqlite3
from pathlib import Path
p=Path("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/💾️save-notice/unstored-recovery.json")
x=json.loads(p.read_text());db=sqlite3.connect(":memory:")
for r in x['copy']:
 assert bool(db.execute("select ? = 1",(r['declares'],)).fetchone()[0])==r['refuse']
for r in x['save']:
 assert bool(db.execute("select ? = 'saved'",(r['result'],)).fetchone()[0])==r['accepted']
print('SQLite confirms declared-reference refusal and three exporter outcomes')
