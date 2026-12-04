from pathlib import Path
import json,sqlite3
path=Path('✏️s/🔌️plugins/🀄️wfc/🧪️tests/🧫️preview-revisions/🔣️.json')
fixture=json.loads(path.read_text(encoding='utf-8'))
db=sqlite3.connect(':memory:')
query='select ?1 is not null and length(?2)=32 and ?2=?1'
for row in fixture['cases']:
 current=bytes(row['currentRevision']) if row['currentRevision'] is not None else None
 source=bytes(row['sourceRevision'])
 actual=bool(db.execute(query,(current,source)).fetchone()[0])
 assert actual==row['visible'],row['id']
 print(row['id'],actual)
print(len(fixture['cases']),'revision cases verified by SQLite')
