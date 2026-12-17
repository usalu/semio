from pathlib import Path
import json
import sqlite3

cases = json.loads(Path('✏️s/🔌️plugins/📕️norm/🗿️artifacts/🫨️en1998/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/buried-pipe-site-screening.json').read_text())
keys = ('label', 'scope', 'reference', 'ground', 'fault', 'liquefaction', 'landslide', 'lateral', 'other', 'target', 'modelReference', 'routeStatus', 'route', 'hazardStatus')
db = sqlite3.connect(":memory:")
db.executescript('''
CREATE TABLE cases (label, scope, reference, ground, fault, liquefaction, landslide, lateral, other, target, model_reference, expected_route_status, expected_route, expected_hazard_status);
CREATE VIEW screen AS
WITH entry AS (
 SELECT *, scope = 'buried' AND trim(reference) <> '' AS valid,
    CASE target WHEN 'fault' THEN fault WHEN 'liquefaction' THEN liquefaction WHEN 'landslide' THEN landslide WHEN 'lateral' THEN lateral ELSE other END AS hazard,
    ground = 'unstable-or-heterogeneous' OR 'possible' IN (fault,liquefaction,landslide,lateral,other) AS needs_site,
    ground = 'stable' AND fault='excluded' AND liquefaction='excluded' AND landslide='excluded' AND lateral='excluded' AND other='excluded' AS wave_valid
 FROM cases
)
SELECT label,
  CASE WHEN scope='outside' THEN 'outside' WHEN valid AND needs_site THEN 'site'
       WHEN valid AND wave_valid THEN 'wave' ELSE 'unconfirmed' END AS actual_route,
  CASE WHEN scope='outside' THEN 'not-applicable' WHEN valid AND (needs_site OR wave_valid) THEN 'info' ELSE 'unverified' END AS actual_route_status,
  CASE WHEN scope='outside' OR (valid AND hazard='excluded') THEN 'not-applicable'
       WHEN valid AND hazard='possible' AND trim(model_reference) <> '' THEN 'info' ELSE 'unverified' END AS actual_hazard_status
FROM entry;
''')
db.executemany("INSERT INTO cases VALUES (" + ",".join("?" for _ in keys) + ")", [tuple(case[key] for key in keys) for case in cases])
invalid = db.execute('''
SELECT screen.label FROM screen JOIN cases USING(label)
WHERE actual_route <> expected_route OR actual_route_status <> expected_route_status OR actual_hazard_status <> expected_hazard_status
''').fetchall()
assert not invalid, invalid
print(f"Independent SQLite evidence: {len(cases)} buried pipeline screening cases passed.")
