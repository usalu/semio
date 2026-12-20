"""Check neutral admitted compiler tree aggregation vectors with SQLite."""
from pathlib import Path
import json
import sqlite3

source = Path(__file__).with_name("dec20-native-compiler-tree-vectors.json")
cases = json.loads(source.read_text())
sql = """
WITH
attempts AS (
  SELECT value FROM json_each(:attempts)
),
summary AS (
  SELECT
    max(CASE WHEN :peer AND NOT :unsupported AND :child
       AND json_type(attempts.value, '$.bytes') = 'array'
       AND NOT EXISTS (SELECT 1 FROM json_each(attempts.value, '$.bytes') WHERE type = 'null')
       THEN (SELECT sum(atom) FROM json_each(attempts.value, '$.bytes')) END) AS peak,
    sum(CASE WHEN :peer AND NOT :unsupported AND :child
       AND json_type(attempts.value, '$.bytes') = 'array'
       AND NOT EXISTS (SELECT 1 FROM json_each(attempts.value, '$.bytes') WHERE type = 'null')
       THEN 1 ELSE 0 END) AS samples,
    count(*) AS attempts,
    max(json_extract(value, '$.gap')) AS gap,
    max(CASE json_extract(value, '$.quality') WHEN 'guard' THEN 2 WHEN 'normal' THEN 1 ELSE 0 END) AS quality
  FROM attempts
)
SELECT peak, samples,
  CASE WHEN :peer AND NOT :unsupported THEN attempts - samples ELSE 0 END AS missed,
  CASE WHEN samples = 0 THEN 'unavailable'
       WHEN samples < attempts OR gap THEN 'partial' ELSE 'observed' END AS coverage,
  CASE WHEN :peer AND quality = 2 THEN 'pressure-observed'
       WHEN :peer AND quality = 1 THEN 'normal-observed' ELSE 'unavailable' END AS pressure
FROM summary
"""
with sqlite3.connect(":memory:") as database:
    for case in cases:
        args = {
            "peer": case["peer"], "unsupported": case["unsupported"], "child": case["childMatches"],
            "attempts": json.dumps(case["attempts"]),
        }
        got = database.execute(sql, args).fetchone()
        expected = tuple(case[key] for key in ("peak", "samples", "missed", "coverage", "pressure"))
        assert got == expected, (case["name"], got, expected)
        print(case["name"], got)
