from pathlib import Path
import math
import sqlite3
r=next(Path("✏️s/🔌️plugins/📕️norm/🗿️artifacts").glob("*din16798"))
d=next(r.rglob("🔎️part-17-inspection"))/"🧾️report"
f=d/"sfp-operating-point.tsv"
rows=[
 ("cen-example-operating-point","8.05","18000","14400","yes","yes","yes","yes","1610"),
 ("extract-governs","1","1800","3600","yes","yes","yes","yes","1000"),
 ("one-way-supply","0.25","900","0","yes","yes","yes","yes","1000"),
 ("one-way-extract","0.25","0","900","yes","yes","yes","yes","1000"),
 ("no-flow","1","0","0","yes","yes","yes","yes","unverified"),
 ("zero-power","0","1800","3600","yes","yes","yes","yes","unverified"),
 ("negative-airflow","1","-1","3600","yes","yes","yes","yes","unverified"),
 ("missing-extract","1","1800","","yes","yes","yes","yes","unverified"),
 ("missing-power-reference","1","1800","3600","no","yes","yes","yes","unverified"),
 ("missing-supply-reference","1","1800","3600","yes","no","yes","yes","unverified"),
 ("missing-extract-reference","1","1800","3600","yes","yes","no","yes","unverified"),
 ("unrelated-operating-points","1","1800","3600","yes","yes","yes","no","unverified"),
 ("infinite-power","inf","1800","3600","yes","yes","yes","yes","unverified"),
 ("non-finite-flow","1","NaN","3600","yes","yes","yes","yes","unverified"),
]
db=sqlite3.connect(":memory:")
out="case\ttotal-power-kw\tsupply-m3-h\textract-m3-h\tpower-reference\tsupply-reference\textract-reference\tshared-point\tsfp-w-m3-s\n"
for name,*r,expected in rows:
 vals=[float(v) if v and math.isfinite(float(v)) else None for v in r[:3]]
 if all(v=="yes" for v in r[3:]):
  actual=db.execute("""WITH x(p,s,e) AS (SELECT ?, ?, ?) SELECT CASE WHEN p>0 AND s>=0 AND e>=0 AND max(s,e)>0 THEN (p*1000.0)/(max(s,e)/3600.0) END FROM x""",vals).fetchone()[0]
 else: actual=None
 assert (actual is None and expected=="unverified") or abs(actual-float(expected))<1e-10
 out+="\t".join((name,*r,expected))+"\n"
if f.exists(): assert f.read_text()==out
else:
 with f.open("x") as o:o.write(out)
print(len(rows),"independent inspection operating point cases")
