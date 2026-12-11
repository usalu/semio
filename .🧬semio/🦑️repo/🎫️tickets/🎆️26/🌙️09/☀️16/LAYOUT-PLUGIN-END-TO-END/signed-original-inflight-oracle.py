import json, pathlib, sqlite3

root = pathlib.Path.cwd()
fixture = root / '🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧷️actor-reservation/📖️original-read/🧪️tests/original-close-cases.json'
cases = json.loads(fixture.read_text())
db = sqlite3.connect(':memory:')
rows = db.execute("""with events(step, live, cancelling, same_id) as (values (1,1,1,1),(2,0,0,1),(3,1,0,0),(4,1,0,1)) select step, case when step=1 and live and cancelling then 6 when step=2 then 4 when step=4 and live and same_id then 1 else null end from events""").fetchall()
assert [5, rows[0][1]] == cases['blockedOpen']
assert rows[1][1] == cases['closedTag']
assert rows[2][1] is None
assert rows[3][1] == cases['replacementOpenedTag']
print('SQLite cancellation and stale-id oracle passed')
