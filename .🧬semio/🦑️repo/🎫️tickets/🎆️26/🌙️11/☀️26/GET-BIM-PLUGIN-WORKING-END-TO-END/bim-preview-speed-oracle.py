"""🧮 Check neutral preview vectors through an independent SQLite decision table."""
import json
import sqlite3
from pathlib import Path

rows=json.loads(Path(__file__).with_name('bim-preview-speed-vectors.json').read_text())['cases']
db=sqlite3.connect(':memory:')
for row in rows:
    actions=row['actions']; item=actions.get('wallPreview.plan'); count=item.get('count') if isinstance(item,dict) else None; unseen=item.get('withoutVisibleChange') if isinstance(item,dict) else None
    result=db.execute("""select case when ? = 'empty' then 'not-applicable' when ? not in ('house','office') or typeof(?) != 'integer' or typeof(?) != 'integer' or ? < 0 or ? < 0 or ? + ? = 0 then 'instrumentation-unavailable' when ? = 0 then 'no-visible-preview' else 'pass' end""",(row['model'],row['model'],count,unseen,count,unseen,count,unseen,count)).fetchone()[0]
    assert result==row['expected'],row['name']
print(f'{len(rows)} preview vectors agree with SQLite')
