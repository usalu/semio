"""🔌 Project reconnect authority cases through SQLite and check the original merge witness."""
from pathlib import Path
import sqlite3
import sys

dashboard = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard")
fixture = dashboard / "🖥️terminal/🧪️tests/🔬️unit/🖼️window-focus-and-sessions/reconnect-session-authority.json"
reducer = dashboard / "🖥️terminal/📡️sessions/🦀️.rs"
server = dashboard / "🌀️daemon/🧠️supervisor/🦀️.rs"

attach = server.read_text().split("    fn attach(", 1)[1].split("    fn subscribe(", 1)[0]
assert "let infos = self.sessions.infos();" in attach and "client.list(infos);" in attach
assert "if info.status.live() || resume.is_none_or" in attach
source = reducer.read_text()
assert "session.status.live() && without_graph_reuse(&session.command).same_task(&task)" in source
if "--original" in sys.argv:
    page = source.split("Message::Control(ServerMsg::Sessions { sessions, more }) => {", 1)[1].split("Message::Control(ServerMsg::ReplayStart", 1)[0]
    assert "for session in sessions" in page and "self.sessions.insert(" in page
    assert "missing" not in page and "SessionStatus::Interrupted" not in page

sql = """
WITH vectors AS (SELECT value AS row FROM json_each(?1, '$.cases')),
states AS (
 SELECT json_extract(row,'$.name') AS name,
  json_extract(row,'$.status') AS initial,
  json_extract(row,'$.delivery') AS delivery,
  coalesce(json_extract(row,'$.authoritative'),1) AS authoritative,
  coalesce(json_extract(row,'$.interrupted'),0) AS disconnected,
  (SELECT json_extract(value,'$.observed') FROM json_each(row,'$.pages')
   WHERE json_type(value,'$.observed') IS NOT NULL ORDER BY key DESC LIMIT 1) AS observed,
  json_extract(row,'$.pages[#-1].more') = 0 AS final,
  json_extract(row,'$.expected') AS expected
 FROM vectors
)
SELECT name, coalesce(observed,initial) AS original,
 coalesce(observed,
 CASE WHEN authoritative=1 AND final=1 AND disconnected=0 AND delivery='observed'
  AND initial IN ('pending','running','stopping') THEN 'interrupted' ELSE initial END) AS proposed, expected
FROM states
"""
with sqlite3.connect(":memory:") as db:
    rows = db.execute(sql, (fixture.read_text(),)).fetchall()
assert all(proposed == expected for _, _, proposed, expected in rows), rows
assert [name for name, old, proposed, _ in rows if old != proposed] == [
    "confirmed task forgotten while disconnected", "daemon-observed pending task absent", "stopping task absent",
]
print(f"SQLite reproduced all {len(rows)} reconnect outcomes and identified three orphaned live states in the old merge.")
