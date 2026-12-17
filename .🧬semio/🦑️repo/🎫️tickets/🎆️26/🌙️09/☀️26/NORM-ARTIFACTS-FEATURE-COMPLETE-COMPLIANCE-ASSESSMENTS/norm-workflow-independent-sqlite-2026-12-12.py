"""🧪️ Cross-check the window and grant fixtures with SQLite."""
from pathlib import Path
import json
import runpy
import sqlite3

root = Path(__file__).resolve().parent
gate = Path("🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🧪️tests")
db = sqlite3.connect(":memory:")
matrix = """
WITH RECURSIVE
  families AS (
    SELECT key pos, value->>'$.id' id, value->>'$.count' count
    FROM json_each(:case,'$.families') WHERE value->>'$.count' > 0
  ),
  combinations(pos,n,count,id) AS (
    SELECT pos,0,count,id FROM families
    UNION ALL SELECT pos,n+1,count,id FROM combinations WHERE n+1<count
  ),
  actions AS (
    SELECT key pos,value->>'$.id' id,value FROM json_each(:case,'$.actions')
  ),
  factors AS (
    SELECT a.pos,a.id,k.key kind_pos,k.value kind,a.value
    FROM actions a JOIN json_each(a.value,'$.kinds') k
  ),
  rows(phase,pos,subpos,step,id) AS (
    SELECT 0,pos,-1,0,'matrix.'||id FROM families
    UNION ALL SELECT 0,pos,n,0,'matrix.'||id||'.'||n FROM combinations
    UNION ALL SELECT 0,0,-1,0,'matrix.empty' WHERE NOT EXISTS (SELECT 1 FROM families)
    UNION ALL SELECT 1,pos,-1,0,'matrix.factors.'||id FROM actions
    UNION ALL SELECT 1,pos,kind_pos,0,'matrix.factor.'||id||'.'||kind FROM factors
    UNION ALL SELECT 1,pos,kind_pos,1,'matrix.factor.'||id||'.'||kind||IIF(
      EXISTS (SELECT 1 FROM json_each(f.value,'$.overrides') o WHERE o.value=f.kind),'.remove','.override')
      FROM factors f WHERE :case->>'$.editing'=1
  )
SELECT id FROM rows ORDER BY phase,pos,subpos,step
"""
account = """
WITH grants AS (
  SELECT key position, value->>'$.id' id, value->>'$.operation' operation,
    value->>'$.bootAtMs' boot, value->>'$.pid' pid, value->>'$.startMs' start,
    json_type(value,'$.foreign') foreign_type, json_type(value,'$.lentSinceMs') lent_type
  FROM json_each(:grants)
)
SELECT synthetic.id FROM grants synthetic
WHERE synthetic.operation<>'unadmitted-run' OR synthetic.foreign_type IS NOT NULL
OR NOT EXISTS (
  SELECT 1 FROM grants explicit
  WHERE explicit.operation<>'unadmitted-run'
    AND explicit.foreign_type IS NULL AND explicit.lent_type IS NULL
    AND typeof(explicit.boot)='integer' AND explicit.boot>=0
    AND typeof(explicit.pid)='integer' AND explicit.pid>0
    AND typeof(explicit.start)='integer' AND explicit.start>0
    AND typeof(synthetic.boot)='integer' AND explicit.boot=synthetic.boot
    AND typeof(synthetic.pid)='integer' AND explicit.pid=synthetic.pid
    AND typeof(synthetic.start)='integer' AND explicit.start=synthetic.start
)
ORDER BY position
"""
matrix_cases = json.loads((root / "en1990-matrix-window-cases.json").read_bytes())
account_cases = json.loads((gate / "accounted-grants.json").read_bytes())
expected = runpy.run_path(str(root / "en1990-matrix-window-oracle.py"))["expected"]
charged = runpy.run_path(str(gate / "accounted-grants.py"))["charged"]
for case in matrix_cases:
    assert [r[0] for r in db.execute(matrix, {"case": json.dumps(case)})] == expected(case)
for case in account_cases:
    assert [r[0] for r in db.execute(account, {"grants": json.dumps(case["grants"])})] == charged(case["grants"]) == case["expected"], case["id"]
print(f"SQLite {sqlite3.sqlite_version}: {len(matrix_cases)} matrix case(s), {len(account_cases)} grant accounting cases match")
