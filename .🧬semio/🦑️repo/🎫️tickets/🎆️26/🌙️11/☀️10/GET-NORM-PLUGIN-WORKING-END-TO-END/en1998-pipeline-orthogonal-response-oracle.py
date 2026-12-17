from pathlib import Path
import json
import sqlite3

cases = json.loads(Path('✏️s/🔌️plugins/📕️norm/🗿️artifacts/🫨️en1998/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/pipe-orthogonal-response.json').read_text())
keys = ('label', 'method', 'reference', 'quantity', 'x', 'y', 'status', 'combined')
db = sqlite3.connect(":memory:")
db.executescript('''
CREATE TABLE cases (label, method, reference, quantity, x REAL, y REAL, expected_status, expected REAL);
CREATE VIEW calculated AS
SELECT *,
  CASE WHEN trim(reference) = '' OR x IS NULL OR y IS NULL THEN NULL
       WHEN method = 'srss' AND x = 0 AND y = 0 THEN 0
       WHEN method = 'srss' THEN max(abs(x), abs(y)) * sqrt(
         (x / max(abs(x), abs(y))) * (x / max(abs(x), abs(y))) +
         (y / max(abs(x), abs(y))) * (y / max(abs(x), abs(y))))
       WHEN method = 'hundred-thirty' THEN max(abs(x), abs(y)) + min(abs(x), abs(y))*3/10 END AS envelope
FROM cases;
CREATE VIEW observed AS
SELECT label,
  CASE WHEN method = 'outside' THEN 'not-applicable'
       WHEN envelope IS NOT NULL THEN 'info'
       ELSE 'unverified' END AS status,
  envelope
FROM calculated;
''')
db.executemany("INSERT INTO cases VALUES (?,?,?,?,?,?,?,?)", [tuple(case[key] for key in keys) for case in cases])
invalid = db.execute('''
SELECT observed.label FROM observed JOIN cases USING(label)
WHERE status <> expected_status OR (envelope IS NULL) <> (expected IS NULL)
   OR abs(envelope - expected) > 1e-12 * max(abs(expected), 1.0)
''').fetchall()
assert not invalid, invalid
print(f"Independent SQLite evidence: {len(cases)} orthogonal response cases passed.")
