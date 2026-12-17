"""🧪 Compare the guarded Draw WGPU request cases with SQLite predicates."""
from pathlib import Path
import json, sqlite3

cases=json.loads((Path(__file__).parent/'guarded-wgpu-cases-dec13.json').read_text())
with sqlite3.connect(':memory:') as db:
    rows=db.execute('''SELECT json_extract(value,'$.expected'),
     (json_extract(value,'$.guarded') AND json_extract(value,'$.variant')='draw'
      AND json_extract(value,'$.renderer') IN ('react','wgpu'))
     FROM json_each(?)''',(json.dumps(cases),)).fetchall()
    assert len(rows)==len(cases) and all(expected==actual for expected,actual in rows)
    print(f'SQLite {sqlite3.sqlite_version}: {len(rows)} guarded route cases agree')
