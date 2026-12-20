"""🐍️ Verify the capacity summary corpus with SQLite JSON1."""

import json
import sqlite3
from pathlib import Path


QUERY = """
WITH input(body) AS (VALUES (?)),
facts AS (
  SELECT body,
         body ->> '$.now' - body ->> '$.source.host.atMs' AS age
  FROM input
)
SELECT json_object(
  'version', 1,
  'sampleAtMs', body ->> '$.source.host.atMs',
  'sampleAgeMs', max(age, 0),
  'sampleFresh', json(CASE WHEN age BETWEEN 0 AND (body ->> '$.maximumAge')
                           THEN 'true' ELSE 'false' END),
  'counters', body ->> '$.source.host.counters',
  'cores', body ->> '$.source.host.cores',
  'load', body ->> '$.source.host.load',
  'pressure', body ->> '$.source.host.pressure',
  'totalMegabytes', body ->> '$.source.host.totalMegabytes',
  'availableMegabytes', body ->> '$.source.host.availableMegabytes',
  'floorMegabytes', body ->> '$.source.evaluation.floorMegabytes',
  'headroomMegabytes', body ->> '$.source.evaluation.headroomMegabytes',
  'runningGrants', json_array_length(body, '$.source.grants'),
  'waitingRequests', json_array_length(body, '$.source.waiters'),
  'disk', CASE WHEN json_type(body, '$.disk') = 'object' THEN json_object(
    'atMs', body ->> '$.disk.atMs',
    'enabled', json(body -> '$.disk.enabled'),
    'level', body ->> '$.disk.level',
    'freeBytes', body ->> '$.disk.volume.freeBytes'
  ) END,
  'warden', CASE WHEN json_type(body, '$.warden') = 'object' THEN json_object(
    'atMs', body ->> '$.warden.atMs',
    'level', body ->> '$.warden.level',
    'mode', body ->> '$.warden.mode'
  ) END
) FROM facts
"""

if __name__ == "__main__":
    cases = json.loads(Path(__file__).with_name("🔣️.json").read_text(encoding="utf-8"))
    with sqlite3.connect(":memory:") as database:
        for case in cases:
            row, = database.execute(QUERY, (json.dumps(case),)).fetchone()
            assert json.loads(row) == case["expected"], case["name"]
            assert len(row.encode("utf-8")) < 1024, case["name"]
    print(f"SQLite verified {len(cases)} capacity summary cases")
