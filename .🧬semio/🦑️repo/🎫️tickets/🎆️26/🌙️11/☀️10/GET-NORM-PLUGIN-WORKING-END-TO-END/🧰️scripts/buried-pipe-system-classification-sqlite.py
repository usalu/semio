"""🛣️ Compare the buried pipeline system classification with independent SQLite rules."""
import json
from pathlib import Path
import sqlite3
import sys

query = """
WITH inputs AS (
    SELECT ? AS scope, trim(?) AS source, ? AS influence, ? AS consequences,
        ? AS grouping, trim(?) AS grouping_source, trim(?) AS reliability_source
), routes AS (
    SELECT *, CASE WHEN scope = 'outside' THEN 'outside'
                   WHEN scope <> 'buried' OR source = '' THEN 'unconfirmed'
                   WHEN influence = 'dependent' OR consequences = 'broader' THEN 'network'
                   WHEN influence = 'independent' AND consequences = 'line-only' THEN 'single'
                   ELSE 'unconfirmed' END AS route
    FROM inputs
)
SELECT route,
       CASE route WHEN 'outside' THEN 'NotApplicable' WHEN 'unconfirmed' THEN 'UnverifiedBasis' ELSE 'Info' END,
       CASE WHEN route = 'network' THEN
            CASE WHEN grouping IN ('regional','function','combined','whole') AND grouping_source <> ''
                 THEN 'Info' ELSE 'UnverifiedBasis' END END,
       CASE WHEN route = 'network' THEN
            CASE WHEN reliability_source <> '' THEN 'Info' ELSE 'UnverifiedBasis' END END
FROM routes
"""
cases = json.loads(Path(sys.argv[1]).read_text())
with sqlite3.connect(":memory:") as database:
    for case in cases:
        fields = ("scope", "reference", "influence", "consequences", "division", "division_source", "reliability")
        observed = database.execute(query, [case[field] for field in fields]).fetchone()
        assert observed == (case["key"], case["status"], case["division_status"], case["reliability_status"]), (case["name"], observed)
print(f"{len(cases)} independent SQLite buried pipeline classification cases passed")
