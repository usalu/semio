from pathlib import Path
import json
import sqlite3

cases = json.loads(Path("✏️s/🔌️plugins/📕️norm/🗿️artifacts/🫨️en1998/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/pipe-seismic-analysis.json").read_text())
db = sqlite3.connect(":memory:")
db.executescript('''
CREATE TABLE cases (label, scope, reference, length_m REAL, geology, topography, directions, variability, expected_directions, expected_variability);
CREATE VIEW basis AS
SELECT *,
  COALESCE(length_m > 600, 0) OR geology = 'present' OR topography = 'present' AS trigger,
  length_m > 0 AND length_m <= 600 AND geology = 'absent' AND topography = 'absent' AS excluded,
  scope = 'above-ground' AND length(trim(reference)) > 0 AS documented
FROM cases;
CREATE VIEW observed AS
SELECT label,
  CASE WHEN scope = 'outside' THEN 'not-applicable'
       WHEN documented AND directions = 'included' THEN 'pass'
       WHEN documented AND directions = 'omitted' THEN 'fail'
       ELSE 'unverified' END,
  CASE WHEN scope = 'outside' THEN 'not-applicable'
       WHEN documented AND excluded THEN 'not-applicable'
       WHEN documented AND trigger AND variability = 'included' THEN 'pass'
       WHEN documented AND trigger AND variability = 'omitted' THEN 'fail'
       ELSE 'unverified' END
FROM basis;
''')
keys = ("label", "scope", "reference", "lengthM", "geology", "topography", "directions", "variability", "directionStatus", "variabilityStatus")
db.executemany("INSERT INTO cases VALUES (?,?,?,?,?,?,?,?,?,?)", [tuple(case[key] for key in keys) for case in cases])
actual = db.execute("SELECT * FROM observed EXCEPT SELECT label, expected_directions, expected_variability FROM cases").fetchall()
assert not actual, actual
assert db.execute("SELECT COUNT(*) FROM observed").fetchone()[0] == len(cases)
print(f"Independent SQLite evidence: {len(cases)} cases passed.")
