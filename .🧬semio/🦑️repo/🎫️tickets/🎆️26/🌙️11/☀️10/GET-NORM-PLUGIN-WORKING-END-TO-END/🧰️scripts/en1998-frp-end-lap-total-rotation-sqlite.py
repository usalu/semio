"""🪢️ Independently compute wrapped straight end-lap capacities in SQLite."""
from pathlib import Path
import json
from math import isclose
import sqlite3

root=Path("✏️s/🔌️plugins/📕️norm/🗿️artifacts/🫨️en1998/🏅️standards/🔖️1/🪆️subsets/✳️any")
cases=json.loads((root/'🧪️tests/🧫️fixtures/frp-end-lap-total-rotation.json').read_text())
keys=('basis','lap_basis','source','reference','lap','wrap','bar','steel_yield','concrete','confinement','bars','yield_rotation','plastic_rotation','demand')
query="""
WITH input AS (
 SELECT ? AS basis, ? AS lap_basis, trim(?) AS source, trim(?) AS reference,
        ? AS lap, ? AS jacket, ? AS bar, ? AS steel, ? AS concrete, ? AS confinement, ? AS bars,
        ? AS yield_rotation, ? AS plastic_rotation, ? AS demand
), prepared AS (
 SELECT *, CASE WHEN basis='documented' AND lap_basis='confirmed' AND source<>'' AND reference<>''
        AND min(lap,bar,steel,concrete,yield_rotation)>0 AND jacket>=1.25*lap AND confinement>=0
        AND bars>=4 AND bars=cast(bars AS INTEGER) AND plastic_rotation>=0 AND demand>=0
        THEN yield_rotation + plastic_rotation * min(1.0, lap * sqrt(concrete) *
            (1.05 + 58.0 * confinement / bars) / (bar * steel)) END AS capacity
 FROM input
)
SELECT capacity, CASE WHEN basis='outside' THEN 'NotApplicable'
         WHEN capacity IS NULL THEN 'UnverifiedBasis'
         WHEN demand<=capacity THEN 'Pass' ELSE 'Fail' END FROM prepared
"""
with sqlite3.connect(':memory:') as db:
    for row in cases:
        capacity,status=db.execute(query,[row[key] for key in keys]).fetchone()
        assert status==row['status'],(row['name'],status,row['status'])
        expected=row['capacity']
        assert capacity is None if expected is None else isclose(capacity,expected,abs_tol=1e-12),row
print(f'{len(cases)} independent SQLite FRP end-lap rotation capacities and decisions passed')
