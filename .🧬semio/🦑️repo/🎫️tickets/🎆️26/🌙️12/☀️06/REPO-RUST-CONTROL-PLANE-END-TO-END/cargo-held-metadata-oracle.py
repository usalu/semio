import json
import sqlite3
import sys
from pathlib import Path


connection = sqlite3.connect(":memory:")
queries = """
WITH
    package(id, name, source, directory, kind, test) AS (
        VALUES ('app', 'app', NULL, 'held', :kind, :test),
               (:dependency_id, :dependency_name, :source, :dependency, 'lib', 1)
    ),
    workspace(id) AS (SELECT value FROM json_each(:workspace)),
    resolved(id) AS (SELECT value FROM json_each(:resolution)),
    selected AS (
        SELECT package.kind, package.test FROM package
        JOIN workspace USING (id) JOIN resolved USING (id)
        WHERE name = 'app' AND source IS NULL
    )
SELECT (SELECT count(*) = count(DISTINCT id) FROM package)
AND EXISTS (SELECT id FROM resolved)
AND NOT EXISTS (SELECT id FROM resolved EXCEPT SELECT id FROM package)
AND NOT EXISTS (
    SELECT 1 FROM package
    WHERE source IS NULL AND directory != 'held' AND directory NOT LIKE 'held/%'
)
AND (SELECT count(*) = 1 AND min(test) = 1
     AND min(kind) IN ('lib','rlib','dylib','cdylib','staticlib','proc-macro') FROM selected)
"""
rows = json.loads(Path(sys.argv[1]).read_text())
actual = []
for row in rows:
    parameters = dict(
        row,
        dependency_id=row.get("dependencyId", "dependency"),
        dependency_name=row.get("dependencyName", "dependency"),
        workspace=json.dumps(row.get("workspaceMembers", ["app"])),
        resolution=json.dumps(row.get("resolution", ["app", "dependency"])),
    )
    accepted = bool(connection.execute(queries, parameters).fetchone()[0])
    actual.append({"case": row["case"], "accepted": accepted})
assert actual == [{"case": row["case"], "accepted": row["accepted"]} for row in rows]
print(json.dumps(actual))
