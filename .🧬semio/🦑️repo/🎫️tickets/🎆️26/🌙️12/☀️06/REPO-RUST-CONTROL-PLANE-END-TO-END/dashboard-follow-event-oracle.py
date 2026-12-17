from pathlib import Path
import json
import sqlite3

fixture = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🧪️tests/🧫️fixtures/📜️logs/follow-events.json")
cases = json.loads(fixture.read_text(encoding="utf-8"))
sql = """
WITH batches AS (
 SELECT b.key AS pos, json_extract(b.value,'$.ms') AS stamp, b.value AS data FROM json_each(:batches) b
), frames AS (
 SELECT pos, f.key AS ordinal, f.value AS kind FROM batches, json_each(data,'$.events') f
), observations AS (
 SELECT pos, stamp,
 (SELECT kind FROM frames f WHERE f.pos<=b.pos AND kind IN ('running','exited') ORDER BY f.pos DESC, ordinal DESC LIMIT 1) AS state,
 EXISTS(SELECT 1 FROM frames f WHERE f.pos<=b.pos AND kind='replay') AS replayed,
 EXISTS(SELECT 1 FROM frames f WHERE f.pos=b.pos AND kind='removed') AS retired,
 EXISTS(SELECT 1 FROM frames f WHERE f.pos=b.pos AND kind GLOB 'out:*') AS output
 FROM batches b
), marks AS (
 SELECT *,
 CASE WHEN retired THEN CASE WHEN replayed AND state='exited' THEN 'ended' ELSE 'not_found' END
 WHEN NOT :follow AND replayed THEN CASE state WHEN 'running' THEN 'alive' WHEN 'exited' THEN 'ended' END
 WHEN replayed AND state='exited' AND stamp - (
   SELECT MIN(candidate.stamp) FROM observations candidate
   WHERE candidate.pos<=o.pos AND candidate.pos>=COALESCE((
     SELECT MAX(prior.pos + CASE WHEN prior.replayed AND prior.state='exited' THEN 0 ELSE 1 END)
     FROM observations prior
     WHERE prior.pos<=o.pos AND (prior.output OR NOT prior.replayed OR prior.state IS NOT 'exited')
   ),0)
 )>=250 THEN 'ended' END AS outcome
 FROM observations o
)
SELECT outcome, COALESCE((
 SELECT group_concat(text,'') FROM (
  SELECT substr(kind,5) AS text FROM frames WHERE frames.pos<=marks.pos AND kind GLOB 'out:*' ORDER BY frames.pos, ordinal
 )
),''), pos+1
FROM marks WHERE outcome IS NOT NULL ORDER BY pos LIMIT 1
"""
with sqlite3.connect(":memory:") as db:
    for case in cases:
        got = ("cancelled","",0) if case.get("cancelled") else db.execute(sql, {
            "batches":json.dumps(case["batches"]),
            "follow":case["follow"],
        }).fetchone()
        assert got is not None and list(got) == case["expected"], (case["case"], got, case["expected"])
print(f"SQLite verified {len(cases)} independent log-monitor traces.")
