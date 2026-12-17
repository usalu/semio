"""Reproduce the neutral checkpoint schedule in SQLite."""

import json
from pathlib import Path
import sqlite3
import sys


fixture = json.loads(Path(sys.argv[1]).read_bytes())
policy = json.loads(Path(sys.argv[2]).read_bytes())["definitions"]["PressureCheckpointPolicy"]["const"]
with sqlite3.connect(":memory:") as connection:
    rows = connection.execute("""
        WITH RECURSIVE input AS (
            SELECT key + 1 AS step, value->>'offset' AS time,
                   value->>'level' AS level, value->>'trigger' AS trigger
            FROM json_each(:samples)
        ), transitions AS (
            SELECT *, LAG(level, 1, 'calm') OVER (ORDER BY step) AS prior,
                   LAG(trigger) OVER (ORDER BY step) AS prior_trigger
            FROM input
        ), events(step, last_written, record) AS (
            VALUES (0, -:interval, 0)
            UNION ALL
            SELECT sample.step,
                   MAX(events.last_written, sample.time *
                       CASE WHEN sample.level = 'calm' THEN sample.prior <> 'calm'
                            ELSE sample.level <> sample.prior OR sample.trigger IS NOT sample.prior_trigger
                                OR sample.time - events.last_written >= :interval END),
                   CASE WHEN sample.level = 'calm' THEN sample.prior <> 'calm'
                        ELSE sample.level <> sample.prior OR sample.trigger IS NOT sample.prior_trigger
                            OR sample.time - events.last_written >= :interval END
            FROM events JOIN transitions AS sample ON sample.step = events.step + 1
        )
        SELECT record FROM events WHERE step > 0 ORDER BY step
    """, {"samples": json.dumps(fixture["samples"]), "interval": policy["bucketMilliseconds"]}).fetchall()
    assert [flag for flag, in rows] == [sample["record"] for sample in fixture["samples"]]
    limits = connection.execute("SELECT max(0, ? - ?), max(0, ? - ?), ? * 3 * ?", (
        fixture["subjectCount"], policy["maximumRows"], fixture["grantCount"], policy["maximumRows"],
        policy["buckets"], policy["maximumBytes"],
    )).fetchone()
    assert limits == (fixture["expectedOmittedSubjects"], fixture["expectedOmittedGrants"], 258048)
print(f"SQLite verified {len(rows)} pressure schedule samples and the 258048-byte slot limit")
