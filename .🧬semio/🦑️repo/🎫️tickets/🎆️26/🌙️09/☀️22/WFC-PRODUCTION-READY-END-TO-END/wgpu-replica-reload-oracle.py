"""🧭️ Checks the authored reload deferral fixture through SQLite reachability."""
import json
from pathlib import Path
import sqlite3
import sys

query = """
with recursive edges(owner, dependency) as (
  select json_extract(node.value, '$[0]'), dep.value
  from json_each(?,'$.edges') node, json_each(node.value,'$[1]') dep
),
selected(id) as (select value from json_each(?,'$.selected')),
blocked(id) as (select value from json_each(?,'$.blocked')),
nodes(id) as (
  select id from selected union select id from blocked
  union select owner from edges union select dependency from edges
),
reach(owner, dependency) as (
  select id, id from nodes
  union select reach.owner, edges.dependency from reach join edges on edges.owner = reach.dependency
),
neighbors(a, b) as (
  select owner, dependency from reach where owner in selected and dependency in selected
  union select dependency, owner from reach where owner in selected and dependency in selected
),
deferred(id) as (
  select dependency from reach where owner in blocked and dependency in selected
  union select b from deferred join neighbors on a = id
)
select id, id in deferred from selected order by id
"""
cases = json.loads(Path(sys.argv[1]).read_text())
with sqlite3.connect(":memory:") as db:
    for case in cases:
        document = json.dumps(case)
        rows = db.execute(query, (document,) * 3).fetchall()
        assert [node for node, deferred in rows if not deferred] == case["safe"], case["name"]
        assert [node for node, deferred in rows if deferred] == case["deferred"], case["name"]
print(f"{len(cases)} reload partitions agree with SQLite")
