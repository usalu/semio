from pathlib import Path
import json
import sqlite3

cases = json.loads(Path('✏️s/🔌️plugins/📕️norm/🗿️artifacts/🫨️en1998/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/pipe-dynamic-model-review.json').read_text())
keys = ('label', 'scope', 'reference', 'factor', 'finding', 'reason', 'status')
db = sqlite3.connect(":memory:")
db.executescript('''
CREATE TABLE cases (label, scope, reference, factor, finding, reason, expected);
CREATE TABLE factors (name PRIMARY KEY, may_exclude);
INSERT INTO factors VALUES ('stiffness',0),('damping',0),('mass',0),('degrees-of-freedom',0),('foundation',1),
  ('fluid',1),('supports',1),('connections',1),('joints',1);
CREATE VIEW observed AS
SELECT label,
  CASE WHEN scope = 'outside' THEN 'not-applicable'
       WHEN scope <> 'above-ground' OR trim(reference) = '' THEN 'unverified'
       WHEN finding = 'included' THEN 'pass'
       WHEN finding = 'omitted' THEN 'fail'
       WHEN finding = 'not-needed' AND may_exclude AND trim(reason) <> '' THEN 'not-applicable'
       ELSE 'unverified' END AS actual
FROM cases LEFT JOIN factors ON factors.name = cases.factor;
''')
db.executemany("INSERT INTO cases VALUES (?,?,?,?,?,?,?)", [tuple(case[key] for key in keys) for case in cases])
invalid = db.execute("SELECT label FROM observed JOIN cases USING(label) WHERE actual <> expected").fetchall()
assert not invalid, invalid
print(f"Independent SQLite evidence: {len(cases)} dynamic model cases passed.")
