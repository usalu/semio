"""🚦 Check which service requirements and member identities each launch delivers."""
from itertools import zip_longest
from pathlib import Path
import json
import sqlite3

dashboard = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard")
fixture = dashboard / "🧪️tests/🧫️fixtures/🔎️launcher/service-readiness.json"
terminal = dashboard / "🖥️terminal/📡️sessions/🦀️.rs"
request = terminal.read_text().split("    pub fn start(", 1)[1].split("    /// 🖨️", 1)[0]
assert "SpawnGroup::from_host_launch" in request and "let message = group.message();" in request
assert "if self.online() && !self.link.restoring && self.link.pending.is_empty()" in request
filters_projected_live_services = "group.requires.retain(" in request
fixture_text = fixture.read_text()
vectors = json.loads(fixture_text)
sql = """
WITH launches AS (
 SELECT json_extract(value, '$.name') AS name,
  json_extract(value, '$.status') AS projection,
  CASE WHEN json_extract(value, '$.online') AND NOT json_extract(value, '$.restoring')
   THEN 'sent' ELSE 'queued' END AS channel
 FROM json_each(?1, '$.cases')
)
SELECT name, channel,
 CASE WHEN ?2 AND projection IN ('pending', 'running', 'stopping') THEN json_array()
  ELSE json_array(json_extract(?1, '$.service')) END,
 json_array(json_extract(?1, '$.launch'))
FROM launches
"""
with sqlite3.connect(":memory:") as db:
    observed = [(name, channel, json.loads(required), json.loads(members))
                for name, channel, required, members in db.execute(sql, (fixture_text, filters_projected_live_services))]
expected = [(case["name"], case["expected"], [vectors["service"]], [vectors["launch"]]) for case in vectors["cases"]]
assert observed == expected, [actual for actual, wanted in zip_longest(observed, expected) if actual != wanted]
print(f"SQLite reproduced all {len(expected)} service requirement wire cases.")
