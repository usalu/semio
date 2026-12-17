from pathlib import Path
import json
import math
import sqlite3
import sys

query = '''
SELECT CASE WHEN trim(:source) = '' THEN 'unverified'
            WHEN :basis = 'bending' THEN 'analysis-required'
            WHEN :basis = 'membrane' AND :radius > 0 AND :separation > 0 AND :separation < 2 * :radius
                 AND :thickness > 0 AND :modulus > 0 AND :poisson > -1 AND :poisson < 0.5 AND :pressure >= 0
            THEN 'estimate' ELSE 'unverified' END,
       pow((2.0 / 3.0) * :modulus / (1.0 - :poisson * :poisson) * :thickness * pow(:pressure, 2)
           * pow(:radius, 2) * pow(1.0 - (1.0 - :separation / (2.0 * :radius)), 2), 1.0 / 3.0) / :thickness
'''
p = Path(sys.argv[1])
rows = json.loads(p.read_text())
with sqlite3.connect(':memory:') as db:
    for row in rows:
        status, stress = db.execute(query, row).fetchone()
        assert status == row['status'], (row['name'], status)
        if status != 'estimate':
            continue
        if '--record-values' in sys.argv:
            row['stress_pa'] = stress
        else:
            assert math.isclose(stress, row['stress_pa'], rel_tol=1e-10), (row['name'], stress)
assert math.isclose(rows[0]['stress_pa'], rows[1]['stress_pa'], rel_tol=1e-12)
assert math.isclose(rows[2]['stress_pa'] * rows[3]['stress_pa'], rows[0]['stress_pa'] ** 2, rel_tol=1e-12)
if '--record-values' in sys.argv:
    p.write_text(json.dumps(rows, indent=2) + '\n')
print(f'SQLite confirmed {len(rows)} Annex A.9.4 cases and the radius and scaling properties')
