"""🖼️ Independently check neutral thumbnail release receipts in SQLite."""
from copy import deepcopy
import json
from pathlib import Path
import sqlite3

fixture = json.loads(Path(__file__).with_name("sealed-thumbnail-evidence.json").read_text(encoding="utf-8"))
query = """
WITH reports AS (
 SELECT CAST(key AS INTEGER) AS index_key, value AS row FROM json_each(?1)
),
expected AS (
 SELECT 0 AS page, 'red' AS color, 0.1 AS x0, 0.15 AS y0, 0.4 AS x1, 0.4 AS y1
 UNION ALL SELECT 1, 'blue', 0.6, 0.65, 0.9, 0.9
 UNION ALL SELECT 2, NULL, NULL, NULL, NULL, NULL
),
images AS (
 SELECT index_key, CAST(j.key AS INTEGER) AS page, j.value AS image
 FROM reports, json_each(row, '$.evidence.images') AS j WHERE index_key IN (0, 2)
)
SELECT (SELECT COUNT(*) FROM reports) = 4
 AND (SELECT COUNT(*) FROM reports WHERE json_extract(row,'$.pass') = 1) = 4
 AND (SELECT COUNT(*) FROM images) = 6
 AND NOT EXISTS (
   SELECT 1 FROM reports WHERE (
      index_key IN (0,2) AND (json_extract(row,'$.evidence.sha256') IS NOT ?2 OR json_extract(row,'$.evidence.phase') IS NOT 'complete')
   ) OR (
      index_key IN (1,3) AND json_array_length(row,'$.evidence.faults') IS NOT 0
   )
 )
 AND NOT EXISTS (
    SELECT 1 FROM images JOIN expected USING(page) WHERE
      json_extract(image,'$.position') IS NOT page+1
      OR json_extract(image,'$.label') NOT LIKE (CASE WHEN index_key=0 THEN 'Page ' ELSE 'Seite ' END) || (page+1) || ' / 3%'
      OR json_extract(image,'$.width') IS NOT 96 OR json_extract(image,'$.height') IS NOT 96
      OR json_extract(image,'$.color') IS NOT color
      OR json_extract(image,'$.interiorMismatch') IS NOT 0
      OR json_extract(image,'$.occupancy') IS NOT json_extract(image,'$.marked') / 9216.0
      OR (color IS NULL AND (json_extract(image,'$.marked') IS NOT 0 OR json_extract(image,'$.bounds') IS NOT NULL))
      OR (color IS NOT NULL AND COALESCE(
           abs(json_extract(image,'$.bounds[0]')-x0) <= 0.04 AND abs(json_extract(image,'$.bounds[1]')-y0) <= 0.04
           AND abs(json_extract(image,'$.bounds[2]')-x1) <= 0.04 AND abs(json_extract(image,'$.bounds[3]')-y1) <= 0.04
           AND abs(json_extract(image,'$.occupancy')-0.075) <= 0.025, 0)=0)
 )
"""
expected_sha = "08dc44121185c6f2e2aabdf9834e9bddee2db42d8996b6c62a9b7f025ba1d45a"
with sqlite3.connect(":memory:") as db:
    for name, path, value, expected in fixture["cases"]:
        report = deepcopy(fixture["reference"])
        if path:
            destination = report
            for key in path[:-1]:
                destination = destination[key]
            destination[path[-1]] = value
        decision = db.execute(query, (json.dumps(report), expected_sha)).fetchone()[0]
        assert bool(decision) == expected, name
print(f"{len(fixture['cases'])} thumbnail receipts passed an independent SQLite decision")
