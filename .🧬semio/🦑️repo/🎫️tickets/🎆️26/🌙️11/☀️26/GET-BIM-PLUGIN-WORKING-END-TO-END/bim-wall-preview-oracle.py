"""🧮 Check authored preview segments using SQLite JSON operations."""
import json,sqlite3
from pathlib import Path
cases=json.loads(Path(__file__).with_name('bim-wall-preview-vectors.json').read_text())['cases'];db=sqlite3.connect(':memory:')
for row in cases:
 result=db.execute("""select exists(select 1 from json_each(?) j where json_extract(j.value,'$.kind')='segment' and json_array_length(j.value,'$.from')=3 and json_array_length(j.value,'$.to')=3 and not exists(select 1 from json_each(j.value,'$.from') a where a.type not in ('integer','real')) and not exists(select 1 from json_each(j.value,'$.to') a where a.type not in ('integer','real')) and (json_extract(j.value,'$.from[0]')!=json_extract(j.value,'$.to[0]') or json_extract(j.value,'$.from[1]')!=json_extract(j.value,'$.to[1]') or json_extract(j.value,'$.from[2]')!=json_extract(j.value,'$.to[2]')))""",(json.dumps(row['items']),)).fetchone()[0]
 assert bool(result)==row['valid'],row['name']
print(f"{len(cases)} preview vectors agree with SQLite")
