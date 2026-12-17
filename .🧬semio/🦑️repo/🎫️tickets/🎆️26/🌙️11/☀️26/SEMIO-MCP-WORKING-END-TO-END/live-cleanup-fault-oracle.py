import json, sqlite3
from pathlib import Path
root = Path(__file__).resolve().parents[7]
fixture = root / '🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🏃️runtime/📦️instances/🔁️cleanup-turns/fault-reading-cases.json'
rows = json.loads(fixture.read_text())
db = sqlite3.connect(':memory:')
for row in rows:
    observed = db.execute("select case when ? then 'prior outcome faulted: ' || coalesce(nullif(substr(?,1,256), ''), 'detail unavailable') || case when length(?) > 256 then '…' else '' end else 'awaiting-input: custody' end", (row['faulted'],row['detail'],row['detail'])).fetchone()[0]
    assert observed == row['expected'], row['id']
print(f'SQLite: {len(rows)} prior-fault reading cases passed')
