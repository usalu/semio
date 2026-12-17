import math,sqlite3
from pathlib import Path
w=Path("✏️s/🔌️plugins/📕️norm"); s=next(w.glob("🗿️artifacts/*din4108/**/✳️any"))
f=s/"🧪️tests/🧫️fixtures/💧reserve/model-single-wet-plane.tsv"
samples=[
 ("wet-wall-pass","wall",10.0,2.5,"yes","wall","Pass"),
 ("wet-wall-negative","wall",1.0,10.0,"yes","wall","Fail"),
 ("wet-wall-small-surplus","wall",600.0,150.0,"yes","wall","Fail"),
 ("wet-wall-no-site","wall",10.0,2.5,"no","wall","UnverifiedBasis"),
 ("wet-roof-pass","roof",10.0,2.5,"yes","dark","Pass"),
 ("wet-roof-no-exposure","roof",10.0,2.5,"yes","unknown","UnverifiedBasis"),
]
sql="""WITH terms(si,so,pressure,evap_pressure,minimum) AS (VALUES(?,?,?,?,?)),
 flux AS (SELECT ((1168-pressure)/si-(pressure-321)/so)*0.0015552 AS condensed,
   (evap_pressure-1200)*(1.0/si+1.0/so)*0.0015552 AS evaporation, minimum FROM terms)
 SELECT condensed, evaporation-condensed, CASE WHEN evaporation>=condensed+minimum THEN 'Pass' ELSE 'Fail' END FROM flux"""
temperature=-5.0+25.0*(0.5+0.04)/(0.25+5.0+0.5+0.04)
saturation=610.5*math.exp(21.875*temperature/(265.5+temperature))
rows=[]
with sqlite3.connect(":memory:") as db:
 for name,panel,mu_i,mu_o,site,exposure,status in samples:
  sdi=0.1*mu_i; sdo=0.1*mu_o
  assert (1168*sdo+321*sdi)/(sdi+sdo)>saturation
  condensed,reserve,verdict=db.execute(sql,(sdi,sdo,saturation,2000.0 if exposure=="dark" else 1700.0,0.250 if panel=="roof" else 0.100)).fetchone()
  assert condensed>0.0 and (verdict == status or status=="UnverifiedBasis"),name
  print(name,round(condensed,8),round(reserve,8),status)
  rows.append("\t".join((name,panel,str(mu_i),str(mu_o),site,exposure,status,"-" if status=="UnverifiedBasis" else repr(reserve))))
expected="id\tpanel\tinterior_mu\texterior_mu\tsite\texposure\tstatus\treserve_kg_m2\n"+"\n".join(rows)+"\n"
if f.is_file():
 assert f.read_text()==expected, f
else:
 with f.open("x") as out: out.write(expected)
