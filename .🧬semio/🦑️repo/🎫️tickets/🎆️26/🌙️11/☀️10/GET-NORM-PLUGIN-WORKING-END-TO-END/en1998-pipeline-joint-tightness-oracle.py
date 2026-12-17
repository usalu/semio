from pathlib import Path
import json
import sqlite3

cases = json.loads(Path('✏️s/🔌️plugins/📕️norm/🗿️artifacts/🫨️en1998/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/pipe-joint-tightness.json').read_text())
keys = ('label', 'scope', 'joint', 'analysis', 'basis', 'axialM', 'rotationRad', 'qualification', 'finding', 'status')
db = sqlite3.connect(":memory:")
db.executescript('''
CREATE TABLE cases (label, scope, joint, analysis, basis, axial_m REAL, rotation_rad REAL, qualification, finding, expected);
CREATE VIEW qualified AS
SELECT label, finding FROM cases
WHERE scope = 'above-ground' AND basis = 'combined-minimum-operating-level'
      AND trim(joint) <> '' AND trim(analysis) <> '' AND trim(qualification) <> ''
      AND axial_m IS NOT NULL AND rotation_rad >= 0;
CREATE VIEW observed AS
SELECT cases.label,
  CASE WHEN scope = 'outside' THEN 'not-applicable'
       WHEN qualified.finding = 'retained' THEN 'pass'
       WHEN qualified.finding = 'damage' THEN 'fail'
       ELSE 'unverified' END AS actual
FROM cases LEFT JOIN qualified USING(label);
''')
db.executemany("INSERT INTO cases VALUES (?,?,?,?,?,?,?,?,?,?)", [tuple(case[key] for key in keys) for case in cases])
invalid = db.execute("SELECT label FROM observed JOIN cases USING(label) WHERE actual <> expected").fetchall()
assert not invalid, invalid
print(f"Independent SQLite evidence: {len(cases)} joint tightness cases passed.")
