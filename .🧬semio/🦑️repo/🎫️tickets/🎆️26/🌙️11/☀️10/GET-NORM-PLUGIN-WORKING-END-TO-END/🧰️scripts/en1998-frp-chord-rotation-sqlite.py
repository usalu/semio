"""🧵️ Independently verify the FRP chord-rotation design cases in SQLite."""
from pathlib import Path
import json
import sqlite3

root=Path("✏️s/🔌️plugins/📕️norm/🗿️artifacts/🫨️en1998/🏅️standards/🔖️1/🪆️subsets/✳️any")
cases=json.loads((root/'🧪️tests/🧫️fixtures/frp-chord-rotation.json').read_text())
keys=('basis','effective_basis','source','rotation_source','material','width','height','radius','thickness','modulus','strength','concrete','baseline','demand','gamma','outside')
query="""
WITH input AS (
 SELECT ? AS basis, ? AS effective_basis, trim(?) AS source, trim(?) AS rotation_source, ? AS material,
        ? AS width, ? AS height, ? AS radius, ? AS thickness, ? AS elastic, ? AS strength, ? AS concrete,
        ? AS baseline, ? AS demand, ? AS factor, ? AS outside_use
), shape AS (
 SELECT *, 1.0-(pow(width-2.0*radius,2)+pow(height-2.0*radius,2))/(3.0*width*height) AS alpha,
        2.0*thickness/width AS rho, min(strength,elastic*CASE WHEN material='glass' THEN 0.02 ELSE 0.015 END) AS cap,
        coalesce(basis='continuous' AND effective_basis='confirmed' AND source<>'' AND rotation_source<>''
        AND material IN ('carbon','glass','aramid') AND min(width,height,radius,thickness,elastic,strength,concrete,baseline,factor)>0
        AND 2.0*radius<=min(width,height) AND demand>=0 AND outside_use>=0,0) AS valid
 FROM input
), predicted AS (
 SELECT *, baseline*exp(ln(25)*alpha*rho*max(cap/2.0,cap-(0.7*rho*cap*cap/concrete))/concrete) AS capacity
 FROM shape
)
SELECT CASE WHEN basis='outside' THEN json_array('NotApplicable')
            WHEN NOT valid OR alpha<=0 THEN json_array('UnverifiedBasis')
            WHEN factor<1.3 THEN json_array('Fail','UnverifiedBasis')
            WHEN outside_use>1.0 THEN json_array('Pass','Fail','UnverifiedBasis')
            ELSE json_array('Pass','Pass',CASE WHEN demand<=capacity THEN 'Pass' ELSE 'Fail' END) END
FROM predicted
"""
with sqlite3.connect(':memory:') as db:
    for row in cases:
        actual,=db.execute(query,[row[key] for key in keys]).fetchone()
        assert json.loads(actual)==row['expected'],(row['name'],actual,row['expected'])
print(f'{len(cases)} independent SQLite FRP rotation cases passed')
