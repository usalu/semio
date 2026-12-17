from pathlib import Path
import json
import sqlite3

cases = json.loads(Path('✏️s/🔌️plugins/📕️norm/🗿️artifacts/🫨️en1998/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/pipe-system-classification.json').read_text())
keys = ('label', 'scope', 'reference', 'influence', 'consequences', 'redundancy', 'redundancyReference', 'status', 'classification')
db = sqlite3.connect(":memory:")
db.executescript('''
CREATE TABLE cases (label, scope, reference, influence, consequences, redundancy, evidence, expected_status, expected_class);
CREATE VIEW classified AS
WITH support AS (
  SELECT *, scope = 'above-ground' AND length(trim(reference)) > 0 AS valid,
    influence = 'independent' AND consequences = 'line-only' AS single,
    redundancy = 'demonstrated' AND length(trim(evidence)) > 0 AS network
  FROM cases
)
SELECT label,
  CASE WHEN scope = 'outside' THEN 'outside'
       WHEN NOT valid THEN 'unconfirmed'
       WHEN single AND network THEN 'conflicting'
       WHEN single THEN 'single'
       WHEN network THEN 'network'
       WHEN influence = 'dependent' OR consequences = 'broader' THEN 'network-review'
       ELSE 'unconfirmed' END AS actual_class
FROM support;
CREATE VIEW observed AS
SELECT label, actual_class,
  CASE WHEN actual_class = 'outside' THEN 'not-applicable'
       WHEN actual_class IN ('single', 'network') THEN 'info'
       ELSE 'unverified' END AS actual_status
FROM classified;
''')
db.executemany("INSERT INTO cases VALUES (?,?,?,?,?,?,?,?,?)", [tuple(case[key] for key in keys) for case in cases])
invalid = db.execute('''
SELECT observed.label FROM observed JOIN cases USING(label)
WHERE actual_status <> expected_status OR actual_class <> expected_class
''').fetchall()
assert not invalid, invalid
print(f"Independent SQLite evidence: {len(cases)} pipeline classification cases passed.")
