import json, sqlite3, sys
from pathlib import Path
import jsonschema
root=Path(sys.argv[1])
rows=json.loads((root/'interaction-hosted.json').read_text())
jsonschema.validate(rows,json.loads((root/'interaction-hosted.schema.json').read_text()))
db=sqlite3.connect(':memory:')
for row in rows:
    expected=db.execute("select case when ? = 'none' then 1 else 0 end",(row['change'],)).fetchone()[0]
    assert bool(expected)==row['accepted'],row['name']
print(f"{len(rows)} hosted cases passed")
