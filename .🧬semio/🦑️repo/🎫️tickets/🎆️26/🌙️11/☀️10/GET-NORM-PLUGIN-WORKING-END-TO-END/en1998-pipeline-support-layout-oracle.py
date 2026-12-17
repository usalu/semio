from pathlib import Path
import json
import sqlite3

cases = json.loads(Path('✏️s/🔌️plugins/📕️norm/🗿️artifacts/🫨️en1998/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/pipe-support-layout-limits.json').read_text())
keys = ('label', 'scope', 'reference', 'strainAuthority', 'strainReference', 'strainDemand', 'strainLimit', 'equipmentScope', 'equipmentAuthority', 'equipmentReference', 'forceDemandN', 'forceLimitN', 'momentDemandNm', 'momentLimitNm', 'strainStatus', 'forceStatus', 'momentStatus')
db = sqlite3.connect(":memory:")
db.executescript('''
CREATE TABLE cases (label, scope, reference, strain_authority, strain_reference, strain_demand REAL, strain_limit REAL,
 equipment_scope, equipment_authority, equipment_reference, force_demand REAL, force_limit REAL, moment_demand REAL, moment_limit REAL,
 strain_expected, force_expected, moment_expected);
CREATE VIEW observed AS
WITH ownership AS (
  SELECT *, scope = 'above-ground' AND trim(reference) <> '' AS valid,
    strain_authority IN ('owner','manufacturer') AND trim(strain_reference) <> '' AS strain_valid,
    equipment_authority IN ('owner','manufacturer') AND trim(equipment_reference) <> '' AS equipment_valid
  FROM cases
)
SELECT label,
  CASE WHEN scope = 'outside' THEN 'not-applicable'
       WHEN valid AND strain_valid AND strain_demand >= 0 AND strain_limit >= 0 THEN CASE WHEN strain_demand <= strain_limit THEN 'pass' ELSE 'fail' END
       ELSE 'unverified' END AS strain_status,
  CASE WHEN scope = 'outside' OR (valid AND equipment_scope IN ('none','moment')) THEN 'not-applicable'
       WHEN valid AND equipment_valid AND equipment_scope IN ('force','both') AND force_demand >= 0 AND force_limit >= 0
       THEN CASE WHEN force_demand <= force_limit THEN 'pass' ELSE 'fail' END
       ELSE 'unverified' END AS force_status,
  CASE WHEN scope = 'outside' OR (valid AND equipment_scope IN ('none','force')) THEN 'not-applicable'
       WHEN valid AND equipment_valid AND equipment_scope IN ('moment','both') AND moment_demand >= 0 AND moment_limit >= 0
       THEN CASE WHEN moment_demand <= moment_limit THEN 'pass' ELSE 'fail' END
       ELSE 'unverified' END AS moment_status
FROM ownership;
''')
db.executemany("INSERT INTO cases VALUES (?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?)", [tuple(case[key] for key in keys) for case in cases])
invalid = db.execute('''
SELECT observed.label FROM observed JOIN cases USING(label)
WHERE strain_status <> strain_expected OR force_status <> force_expected OR moment_status <> moment_expected
''').fetchall()
assert not invalid, invalid
print(f"Independent SQLite evidence: {len(cases)} support layout acceptance cases passed.")
