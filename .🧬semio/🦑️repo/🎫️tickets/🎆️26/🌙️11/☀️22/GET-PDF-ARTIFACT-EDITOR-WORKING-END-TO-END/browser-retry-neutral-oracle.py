"""🔎 Check advisory split group vectors independently using SQLite."""
import json, pathlib, sqlite3
cases=json.loads(pathlib.Path(__file__).with_name('browser-retry-neutral.json').read_text())
with sqlite3.connect(':memory:') as db:
 for case in cases:
  rows=case['rows']
  ok,=db.execute("""
   with rows as (select value r from json_each(?)), groups as (select json_extract(r,'$.group') g from rows)
   select (select count(*) from rows)=2
    and (select count(*) from groups where g='boot')=1 and (select count(*) from groups where g='save')=1
    and not exists (select 1 from rows where json_extract(r,'$.site')!='s' or json_extract(r,'$.capture')!='c'
      or json_extract(r,'$.job')!=json_extract(r,'$.group')||'-job' or json_extract(r,'$.exit')!=0
      or json_type(r,'$.evidence')!='true' or json_type(r,'$.hash')!='true'
      or json_extract(r,'$.source') glob '*[^a-z0-9-]*' or substr(json_extract(r,'$.source'),1,1) not glob '[a-z]')
  """,(json.dumps(rows),)).fetchone()
  assert bool(ok)==case['pass'],case['name']
print(f'{len(cases)} independent SQLite advisory cases passed')
