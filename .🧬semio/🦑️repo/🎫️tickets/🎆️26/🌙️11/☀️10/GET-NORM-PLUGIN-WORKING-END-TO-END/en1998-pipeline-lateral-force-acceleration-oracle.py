from pathlib import Path
import json
import sqlite3

cases = json.loads(Path('✏️s/🔌️plugins/📕️norm/🗿️artifacts/🫨️en1998/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/pipe-lateral-force-acceleration.json').read_text())
keys = ('label', 'scope', 'reference', 'method', 'peak', 'justified', 'justification', 'status', 'acceleration')
db = sqlite3.connect(":memory:")
db.executescript('''
CREATE TABLE cases (label, scope, reference, method, peak REAL, justified REAL, rationale, expected_status, expected REAL);
CREATE VIEW calculated AS
SELECT *,
  CASE WHEN scope = 'lateral' AND trim(reference) <> '' AND method = 'support-spectrum' AND peak >= 0 THEN peak * 3 / 2
       WHEN scope = 'lateral' AND trim(reference) <> '' AND method = 'project-justified' AND trim(rationale) <> '' AND justified >= 0 THEN justified END AS acceleration
FROM cases;
CREATE VIEW observed AS
SELECT label,
  CASE WHEN scope = 'outside' THEN 'not-applicable'
       WHEN acceleration IS NOT NULL THEN 'info'
       ELSE 'unverified' END AS status,
  acceleration
FROM calculated;
''')
db.executemany("INSERT INTO cases VALUES (?,?,?,?,?,?,?,?,?)", [tuple(case[key] for key in keys) for case in cases])
invalid = db.execute('''
SELECT observed.label FROM observed JOIN cases USING(label)
WHERE status <> expected_status OR (acceleration IS NULL) <> (expected IS NULL) OR abs(acceleration - expected) > 1e-12
''').fetchall()
assert not invalid, invalid
print(f"Independent SQLite evidence: {len(cases)} support acceleration cases passed.")
