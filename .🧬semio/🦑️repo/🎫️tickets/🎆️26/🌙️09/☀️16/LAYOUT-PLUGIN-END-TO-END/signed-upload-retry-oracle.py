import json, pathlib, sqlite3
f = pathlib.Path('🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧷️actor-reservation/📤️original-upload/🧪️tests/retry-cases.json')
cases = json.loads(f.read_text())
db = sqlite3.connect(':memory:')
rows = db.execute("""with events(name, active, same_request, phase) as (values ('disconnect',1,1,'page'),('stale',1,0,'opening'),('open',1,1,'opening'),('page',1,1,'page'),('commit',1,1,'committing')) select name, case when name='disconnect' then 5 when not same_request then null when phase='opening' then 1 when phase='page' then 2 when phase='committing' then 3 end from events""").fetchall()
assert [rows[0][1], 2] == cases['failed']
assert rows[1][1] is None
assert [rows[i][1] for i in (2,3,4)] == [cases['opened'], cases['accepted'], cases['committed']]
assert cases['retryOffset'] == 0
print('SQLite retry ownership oracle passed')
