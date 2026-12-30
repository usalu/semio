import json
from pathlib import Path
import sqlite3

fixture=json.loads(Path(__file__).with_name("native-gate-evidence-cases.json").read_bytes())
query="""
WITH request(gate, same, probe, reply) AS (VALUES (?, ?, ?, ?)),
facts AS (
  SELECT *,
    gate = 'qualified' AND (probe OR same) AS cached,
    reply = 'qualified' OR (probe AND reply = 'wrong-source') AS accepted
  FROM request
)
SELECT CASE WHEN cached THEN CASE WHEN probe THEN 'allowed' ELSE 'current' END
       WHEN NOT accepted THEN 'refused'
       WHEN probe THEN 'allowed' WHEN same THEN 'current' ELSE 'staged' END,
       CASE WHEN cached OR accepted THEN 'qualified' WHEN probe THEN 'failed'
       WHEN gate = 'absent' THEN 'absent' ELSE gate END,
       NOT cached
FROM facts
"""
with sqlite3.connect(":memory:") as db:
    for case in fixture:
        args=(case.get("gate","absent"),case["same"],case.get("probe",False),case["reply"])
        actual=db.execute(query,args).fetchone()
        assert actual==(case["action"],case["resultGate"],case["called"]), (case, actual)
print(len(fixture),"independent SQLite gate decisions passed")
