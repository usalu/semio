"""🕸️ Independently compute optional graph cut effects with SQLite recursion."""
import json
from pathlib import Path
import sqlite3
import sys

capture = json.loads(Path(sys.argv[1]).read_text())
graph = capture["graph"]
db = sqlite3.connect(":memory:")
db.execute("create table unit(id text primary key, package text)")
db.executemany("insert into unit values (?,?)", ((unit["id"], unit["packageName"]) for unit in graph["units"]))
db.execute("create table edge(parent text, child text)")
db.executemany("insert into edge values (?,?)", ((unit["id"], edge["unit"]) for unit in graph["units"] for edge in unit["dependencies"]))
db.execute("create table root(id text primary key)")
db.executemany("insert into root values (?)", ((name,) for name in graph["roots"]))
q = """
WITH RECURSIVE reach(id) AS (
  SELECT id FROM root
  UNION
  SELECT edge.child FROM reach JOIN edge ON edge.parent=reach.id
    JOIN unit AS origin ON origin.id=edge.parent JOIN unit AS dest ON dest.id=edge.child
  WHERE CASE ?
    WHEN 'root-framework' THEN NOT (edge.parent IN (SELECT id FROM root) AND dest.package='semio-framework')
    WHEN 'umbrella-mesh' THEN NOT (origin.package='semio-framework' AND dest.package='semio-framework-mesh-engine')
    WHEN 'mesh-edges' THEN dest.package<>'semio-framework-mesh-engine'
    ELSE true
  END
)
SELECT count(*),sum(unit.package='semio-framework-mesh-engine') FROM reach JOIN unit USING (id)
"""
expected = {"baseline": (890, 1), "root-framework": (890, 1), "umbrella-mesh": (888, 0), "mesh-edges": (888, 0)}
observed = {kind: db.execute(q, (kind,)).fetchone() for kind in expected}
assert observed == expected, observed
print(json.dumps(observed))
