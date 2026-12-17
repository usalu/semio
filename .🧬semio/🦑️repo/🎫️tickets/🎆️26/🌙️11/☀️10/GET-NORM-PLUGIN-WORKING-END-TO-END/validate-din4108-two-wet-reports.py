from pathlib import Path
from math import isclose
import sqlite3
r=Path("✏️s/🔌️plugins/📕️norm")
fixture=next(r.rglob("model-single-wet-plane.tsv")).with_name("model-two-wet-reports.tsv")
db=sqlite3.connect(":memory:")
winter="""WITH s(a,b,c,r1,r2,r3) AS (SELECT ?,?,?,0.1/0.02,0.1/0.07,0.1/0.03), t AS (SELECT *,20-25*(0.25+r1)/(0.29+r1+r2+r3) AS ti,20-25*(0.25+r1+r2)/(0.29+r1+r2+r3) AS outer_temp FROM s), p AS (SELECT *,610.5*exp(17.269*ti/(237.3+ti)) AS pi,610.5*exp(17.269*outer_temp/(237.3+outer_temp)) AS po FROM t) SELECT 0.0015552*((1168-pi)/a-(pi-po)/b),0.0015552*((pi-po)/b-(po-321)/c) FROM p"""
rows=[
 ("wall-outer-first","wall",2,20,"yes","standard",8,1700,3.2149027559357),
 ("wall-inner-first","wall",5,20,"yes","standard",8,1700,.876927779),
 ("dark-roof-outer-first","roof",2,20,"yes","dark",8,2000,5.714332),
 ("wall-scope-missing","wall",5,20,"no","standard",8,1700,None),
 ("roof-exposure-missing","roof",2,20,"yes","missing",8,1700,None),
]
header="case\tpanel\tmu-inner\tmu-outer\tsite\texposure\tstatus\treserve-kg-m2\tmu-middle\n"
out=header
for name,panel,mi,mo,site,roof,mm,pressure,reference in rows:
 a,b,c=(n/10 for n in (mi,mm,mo)); m,n=db.execute(winter,(a,b,c)).fetchone()
 assert min(m,n)>0
 factor=2e-10*(pressure-1200); ri,ro=factor/a,factor/c; ti,to=m/ri,n/ro; duration=7776000
 assert ti!=to
 first=min(ti,to,duration)
 capacity=(ri+ro)*first
 if ti<min(to,duration): capacity+=(duration-ti)*factor*(1/(a+b)+1/c)
 if to<min(ti,duration): capacity+=(duration-to)*factor*(1/a+1/(b+c))
 reserve=capacity-m-n
 if reference is not None: assert isclose(reserve, reference,abs_tol=1e-6),(name,reserve,reference)
 expected="unverified" if reference is None else format(reserve,".15g")
 out+="\t".join(map(str,(name,panel,mi,mo,site,roof,"UnverifiedBasis" if reference is None else "Pass",expected,mm)))+"\n"
if fixture.exists(): assert fixture.read_text()==out
else:
 with fixture.open("x") as f: f.write(out)
print(out)
