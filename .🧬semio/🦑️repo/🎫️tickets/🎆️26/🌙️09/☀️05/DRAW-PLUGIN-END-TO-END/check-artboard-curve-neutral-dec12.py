"""📐 Independently cross-check explicit curve extents by SQLite sampling."""
import json, math, sqlite3
from pathlib import Path

data=json.loads(Path(__file__).with_name("artboard-curve-neutral-cases-dec12.json").read_text())
db=sqlite3.connect(":memory:")
roots=(1+math.sqrt(5))/4
analytic={"affine-cubic":[10+12*roots+12*roots**2-16*roots**3,29],"affine-quadratic":[19,26],"affine-svg-semicircle":[10+math.sqrt(17),23],"affine-polygon":[18,32]}
sql="""
WITH RECURSIVE n(i) AS (VALUES(0) UNION ALL SELECT i+1 FROM n WHERE i<100000),
 t(t) AS (SELECT i/100000.0 FROM n),
 xy(x,y) AS (
 SELECT CASE :kind
 WHEN 'cubic' THEN 3*(1-t)*(1-t)*t*json_extract(:seg,'$.ctrl1[0]')+3*(1-t)*t*t*json_extract(:seg,'$.ctrl2[0]')+t*t*t*json_extract(:seg,'$.to[0]')
 WHEN 'quad' THEN 2*(1-t)*t*json_extract(:seg,'$.ctrl[0]')+t*t*json_extract(:seg,'$.to[0]')
 WHEN 'arc' THEN json_extract(:seg,'$.rx')*cos(pi()*t) END,
 CASE :kind
 WHEN 'cubic' THEN 3*(1-t)*(1-t)*t*json_extract(:seg,'$.ctrl1[1]')+3*(1-t)*t*t*json_extract(:seg,'$.ctrl2[1]')+t*t*t*json_extract(:seg,'$.to[1]')
 WHEN 'quad' THEN 2*(1-t)*t*json_extract(:seg,'$.ctrl[1]')+t*t*json_extract(:seg,'$.to[1]')
 WHEN 'arc' THEN json_extract(:seg,'$.ry')*sin(pi()*t) END FROM t)
SELECT max(10+2*x+y),max(20+3*y) FROM xy
"""
assert set(data)=={"cases"} and len(data["cases"])==len(analytic)
for case in data["cases"]:
 name=case["name"]; layer=case["document"]["layers"][0]; expected=case["expected"]
 assert layer["transform"]=={"x":10,"y":20,"scaleX":2,"scaleY":3,"shear":1,"rotation":0}
 assert all(math.isclose(a,b,abs_tol=1e-12,rel_tol=0) for a,b in zip(expected,analytic.pop(name)))
 if layer["kind"]=="shape":
  assert layer["shapeKind"]=="polygon"
  sampled=db.execute("SELECT max(10+2*json_extract(value,'$[0]')+json_extract(value,'$[1]')),max(20+3*json_extract(value,'$[1]')) FROM json_each(?)",(json.dumps(layer["polygon"]["points"]),)).fetchone()
 else:
  start,seg=layer["segments"]; kind=seg["kind"]
  if kind=="arc":
   assert start["to"]==[2,0] and seg=={"kind":"arc","rx":2,"ry":1,"rotation":0,"largeArc":False,"sweep":True,"to":[-2,0]}
  else: assert start["to"]==[0,0]
  sampled=db.execute(sql,{"kind":kind,"seg":json.dumps(seg)}).fetchone()
 assert all(0<=a-b<1e-8 for a,b in zip(expected,sampled)), (name,expected,sampled)
 print(name, "expected",expected,"sqlite",sampled)
assert not analytic
print("verified four cases with closed-form expectations and independent SQLite sampling")
