from pathlib import Path
import json
import sqlite3

cases = json.loads(Path('✏️s/🔌️plugins/📕️norm/🗿️artifacts/🫨️en1998/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/pipe-support-differential-movement.json').read_text())
keys = ('label', 'support', 'ground', 'reference', 'method', 'relativeM', 'firstPeakM', 'secondPeakM', 'status', 'movementM')
db = sqlite3.connect(":memory:")
db.executescript('''
CREATE TABLE cases (label, support, ground, reference, method, relative_m REAL, first_peak_m REAL, second_peak_m REAL, status, expected_m REAL);
CREATE VIEW calculated AS
SELECT *,
  CASE WHEN trim(reference) = '' THEN NULL
       WHEN support = 'ground' AND ground = 'likely' AND method = 'ground-evaluation' AND relative_m >= 0 THEN relative_m
       WHEN support = 'structures' AND method = 'relative-response' AND relative_m >= 0 THEN relative_m
       WHEN support = 'structures' AND method = 'absolute-envelope' AND first_peak_m >= 0 AND second_peak_m >= 0 THEN first_peak_m + second_peak_m
  END AS movement
FROM cases;
CREATE VIEW observed AS
SELECT label,
  CASE WHEN support = 'outside' OR (support = 'ground' AND ground = 'unlikely' AND trim(reference) <> '') THEN 'not-applicable'
       WHEN movement IS NOT NULL THEN 'info'
       ELSE 'unverified' END AS actual_status,
  movement
FROM calculated;
''')
db.executemany("INSERT INTO cases VALUES (?,?,?,?,?,?,?,?,?,?)", [tuple(case[key] for key in keys) for case in cases])
invalid = db.execute('''
SELECT observed.label
FROM observed JOIN cases USING(label)
WHERE actual_status <> status OR (movement IS NULL) <> (expected_m IS NULL) OR abs(movement - expected_m) > 1e-12
''').fetchall()
assert not invalid, invalid
print(f"Independent SQLite evidence: {len(cases)} support movement cases passed.")
