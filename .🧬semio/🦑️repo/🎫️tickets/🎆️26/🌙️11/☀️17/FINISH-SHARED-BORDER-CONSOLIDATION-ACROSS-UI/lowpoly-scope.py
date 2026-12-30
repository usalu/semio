from pathlib import Path
import json,sqlite3
root=Path('✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly')
fixture=next(root.rglob('uv-before-fill.json'))
rows=json.loads(fixture.read_text())
db=sqlite3.connect(':memory:')
db.execute('CREATE TABLE cases (document TEXT NOT NULL)')
db.executemany('INSERT INTO cases VALUES (?)',[(json.dumps(row),) for row in rows])
results=db.execute("""WITH chosen AS (
 SELECT document, CASE WHEN json_type(document,'$.windows.' || json_extract(document,'$.window')) IS NOT NULL
 THEN json_extract(document,'$.windows.' || json_extract(document,'$.window')) ELSE json_extract(document,'$.utility') END AS utility,
 json_extract(document,'$.tool') AS tool FROM cases
) SELECT coalesce(nullif(utility,''),nullif(tool,''),''),
 (nullif(utility,'') IS NULL AND tool IN ('brush','eraser','fill','eyedropper')),
 (nullif(utility,'') IS NULL AND tool='fill') FROM chosen""").fetchall()
for row,(control,owns,fill) in zip(rows,results,strict=True):
 assert control==row['control'],row
 assert bool(owns)==row['ownsPaint'],row
 assert bool(fill)==row['opensFill'],row
print(f'SQLite independently validated {len(rows)} window ownership cases')
