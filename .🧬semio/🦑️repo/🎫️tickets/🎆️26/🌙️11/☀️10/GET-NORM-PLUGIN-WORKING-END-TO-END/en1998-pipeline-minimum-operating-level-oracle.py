from pathlib import Path
import json
import sqlite3

cases = json.loads(Path('✏️s/🔌️plugins/📕️norm/🗿️artifacts/🫨️en1998/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/pipe-minimum-operating-level.json').read_text())
keys = ('label', 'scope', 'reference', 'operatingBasis', 'deformationM', 'yieldM', 'buckling', 'equipment', 'supply', 'deformationStatus', 'bucklingStatus', 'equipmentStatus', 'supplyStatus')
db = sqlite3.connect(":memory:")
db.executescript('''
CREATE TABLE cases (label, scope, reference, operating_basis, deformation REAL, yield REAL, buckling, equipment, supply, d_expected, b_expected, e_expected, s_expected);
CREATE VIEW observed AS
WITH basis AS (
  SELECT *, scope = 'above-ground' AND operating_basis = 'confirmed' AND trim(reference) <> '' AS valid
  FROM cases
)
SELECT label,
  CASE WHEN scope = 'outside' THEN 'not-applicable'
       WHEN valid AND yield > 0 AND deformation >= 0 THEN CASE WHEN 2*deformation <= 3*yield THEN 'pass' ELSE 'fail' END
       ELSE 'unverified' END AS d_status,
  CASE WHEN scope = 'outside' THEN 'not-applicable'
       WHEN valid AND buckling = 'no-risk' THEN 'pass' WHEN valid AND buckling = 'risk' THEN 'fail'
       ELSE 'unverified' END AS b_status,
  CASE WHEN scope = 'outside' OR (valid AND equipment = 'no-equipment') THEN 'not-applicable'
       WHEN valid AND equipment = 'within' THEN 'pass' WHEN valid AND equipment = 'outside-range' THEN 'fail'
       ELSE 'unverified' END AS e_status,
  CASE WHEN scope = 'outside' THEN 'not-applicable'
       WHEN valid AND supply = 'retained' THEN 'pass' WHEN valid AND supply = 'lost' THEN 'fail'
       ELSE 'unverified' END AS s_status
FROM basis;
''')
db.executemany("INSERT INTO cases VALUES (?,?,?,?,?,?,?,?,?,?,?,?,?)", [tuple(case[key] for key in keys) for case in cases])
invalid = db.execute('''
SELECT observed.label FROM observed JOIN cases USING(label)
WHERE d_status <> d_expected OR b_status <> b_expected OR e_status <> e_expected OR s_status <> s_expected
''').fetchall()
assert not invalid, invalid
print(f"Independent SQLite evidence: {len(cases)} minimum operating level cases passed.")
