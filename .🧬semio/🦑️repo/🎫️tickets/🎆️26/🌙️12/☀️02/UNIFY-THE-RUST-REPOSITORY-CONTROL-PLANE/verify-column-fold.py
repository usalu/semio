"""📈 Check overlap weighting and latest observation with SQLite."""
from pathlib import Path
import json, sqlite3
fixture, = Path.cwd().glob("🧰*/🛍*/🦑*/🔨*/🎛*dashboard/📊*fleet/🧪*tests/*unit/fold-columns.json")
db = sqlite3.connect(":memory:")
for case in json.loads(fixture.read_text()):
    actual = []
    for column in range(case["columns"]):
        start = case["to"]*column//case["columns"]
        end = max(start+1,case["to"]*(column+1)//case["columns"])
        row = db.execute("""
        WITH buckets AS (SELECT key AS ordinal, value->>0 AS t, max(1,value->>1) AS width, value->>2 AS v FROM json_each(?)),
        hits AS (SELECT *, min(t+width,?) - max(t,?) AS overlap FROM buckets WHERE t < ? AND t+width > ?)
        SELECT min(v),max(v),sum(v*overlap)*1.0/sum(overlap),(SELECT v FROM hits ORDER BY t DESC, ordinal DESC LIMIT 1) FROM hits
        """,(json.dumps(case["rows"]),end,start,end,start)).fetchone()
        if row[0] is not None: actual.append([start,end-start,*row])
    assert actual == case["points"], (case, actual)
print("All portable column vectors match SQLite")
