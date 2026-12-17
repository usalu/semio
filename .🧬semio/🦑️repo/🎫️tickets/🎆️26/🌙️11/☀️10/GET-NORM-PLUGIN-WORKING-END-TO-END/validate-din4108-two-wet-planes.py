from pathlib import Path
import sqlite3
r=Path("✏️s/🔌️plugins/📕️norm"); p=next(r.rglob("model-single-wet-plane.tsv")).with_name("model-two-wet-planes.tsv")
rows=[("annex-b-rounded",5.96,.26,4.76,.783,.089,1700),("inner-dries-first",6,1,4,.10,.55,1700),("both-remain",6,1,4,1.10,.55,1700),("simultaneous-drying",6,1,4,.20,.10,1700),("dark-roof-outer-first",6,.7,4,.5,.13,2000),("dark-roof-inner-first",6,1,4,.12,.43,2000)]
db=sqlite3.connect(":memory:")
query="""WITH args(sd,x,y,m,n,f) AS (SELECT ?,?,?,?,?,2e-10*(?-1200)), rates AS (SELECT *,f/x AS ri,f/(sd-y) AS ro,7776000.0 AS duration FROM args), times AS (SELECT *,m/ri AS ti,n/ro AS too FROM rates) SELECT CASE WHEN min(ti,too)>=duration THEN (ri+ro)*duration-m-n WHEN abs(ti-too)<=4*2.220446049250313e-16*max(ti,too,1) THEN NULL WHEN ti<too THEN (ri+ro)*ti+(duration-ti)*f*(1.0/y+1.0/(sd-y))-m-n ELSE (ri+ro)*too+(duration-too)*f*(1.0/x+1.0/(sd-x))-m-n END FROM times"""
header="case\ttotal-sd-m\tinner-sd-m\touter-sd-m\tinner-kg-m2\touter-kg-m2\tsummer-pa\treserve-kg-m2\n"
out=header
for name,*args in rows:
 expected=db.execute(query,args).fetchone()[0]
 if name=="annex-b-rounded": assert abs(expected-2.325)<0.001,expected
 out+="\t".join(map(str,(name,*args,"unverified" if expected is None else format(expected,".15g"))))+"\n"
if p.exists(): assert p.read_text()==out
else:
 with p.open("x") as f: f.write(out)
print(p);print(out)
