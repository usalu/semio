import json, sqlite3
from pathlib import Path
p = Path(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END/guarded-picker-registry.fixture.json")
c = sqlite3.connect(":memory:")
c.executescript("create table tools(id text, host integer); create table decl(tool text, request integer, completion text);")
for case in json.loads(p.read_text()):
 c.execute("delete from tools"); c.execute("delete from decl")
 c.executemany("insert into tools values (?,?)", [(v, int(v in case['host'])) for v in case['tools']])
 c.executemany("insert into decl values (?,?,?)", case['decls'])
 invalid=c.execute("select exists(select 1 from decl d left join tools t on t.id=d.tool where t.id is null or t.host != 1 or trim(d.completion) = '') or exists(select 1 from decl group by tool having count(*) > 1)").fetchone()[0]
 assert (not invalid) == case['ok'], case['name']
print("SQLite independently validated", len(json.loads(p.read_text())), "cases")
