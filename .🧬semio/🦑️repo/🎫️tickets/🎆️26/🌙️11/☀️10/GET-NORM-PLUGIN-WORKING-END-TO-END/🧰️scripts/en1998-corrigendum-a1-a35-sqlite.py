"""🧮️ Verify the A.1 span bound and the A.35 stress correction independently in SQLite."""
from pathlib import Path
import csv
import json
from math import isclose
import sqlite3

r=Path("✏️s/🔌️plugins/📕️norm/🗿️artifacts/🫨️en1998/🏅️standards/🔖️1/🪆️subsets/✳️any")
p=r/'🧬️schema/📐️formulas/🧱️retrofit/frp-effective.tsv'
rows=list(csv.reader(p.read_text().splitlines(),delimiter='\t'))[1:]
span=json.loads((r/'🧪️tests/🧫️fixtures/en1998-a1-shear-span-cap.json').read_text())
q="""
WITH i AS (SELECT ? AS material, ? AS b, ? AS h, ? AS radius, ? AS thickness, ? AS modulus, ? AS strength, ? AS concrete),
 geometry AS (SELECT *, 1.0 - (pow(b-2*radius,2) + pow(h-2*radius,2))/(3*b*h) AS alpha,
              2.0*thickness/b AS rho, min(strength,modulus*CASE WHEN material='glass' THEN 0.02 ELSE 0.015 END) AS cap
              FROM i WHERE material IN ('carbon','glass','aramid') AND min(b,h,radius,thickness,modulus,strength,concrete)>0
              AND 2.0*radius <= min(b,h)),
 response AS (SELECT *, max(cap / 2.0, cap - (0.7 * rho * cap * cap / concrete)) AS stress FROM geometry WHERE alpha > 0)
 SELECT alpha,rho,stress,alpha*rho*stress/concrete FROM response
"""
with sqlite3.connect(':memory:') as db:
    for row in rows:
        answer=db.execute(q,[row[1],*map(float,row[2:9])]).fetchone()
        if answer is None:
            assert row[9:]==['NA']*4,row[0]
        else:
            assert all(isclose(a,float(b),abs_tol=1e-12) for a,b in zip(answer,row[9:])),row[0]
    for row in span:
        ratio,=db.execute('SELECT CASE WHEN ? > 9.0 THEN 9.0 ELSE ? END', (row['ratio'],row['ratio'])).fetchone()
        assert ratio==row['effective'],row
print(f'{len(rows)} corrected FRP cases and {len(span)} A.1 span cases agree with SQLite')
