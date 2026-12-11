from pathlib import Path
import csv
import sqlite3

f = Path("✏️s/🔌️plugins/📕️norm/🗿️artifacts/🫨️en1998/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📐️formulas/🧱️retrofit/frp-splice.tsv")
rows = list(csv.DictReader(f.open(), delimiter="\t"))
db = sqlite3.connect(":memory:")
for r in rows:
    x = [float(r[k]) for k in ("diameter","area","strength","perimeter","count","bar_diameter","cover","length","existing","modulus")]
    result = db.execute("with v(d,a,fy,p,n,b,c,l,existing,modulus) as (values(?,?,?,?,?,?,?,?,?,?)), q as (select *, a*fy/((p/(2*n)+2*(b+c))*l) pressure from v) select pressure,d*(pressure-existing)/(2*modulus*.001) from q where d>0 and a>0 and fy>0 and p>0 and n>0 and n=cast(n as integer) and b>0 and c>=0 and l>0 and existing>=0 and modulus>0 and pressure>existing",x).fetchone()
    if r["pressure"] == "NA": assert result is None, r
    else: assert result is not None and abs(result[0]-float(r["pressure"])) < 1e-10 and abs(result[1]-float(r["thickness"])) < 1e-10, (r,result)
print(f"SQLite checked {len(rows)} FRP splice scenarios")
