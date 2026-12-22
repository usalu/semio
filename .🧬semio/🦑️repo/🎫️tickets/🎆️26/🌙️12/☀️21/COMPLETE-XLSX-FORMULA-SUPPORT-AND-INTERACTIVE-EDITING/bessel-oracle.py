from pathlib import Path
import json
import random
import mpmath as mp
mp.mp.dps=60
from scipy.special import iv, jv, kv, yv, jn_zeros, yn_zeros
functions={"BESSELI":iv,"BESSELJ":jv,"BESSELK":kv,"BESSELY":yv}
cases=[]
for name, fn in functions.items():
 for order in [0,1,2,4,8]:
  for x in [.5,1,2.5,4,8]:
   cases.append({"formula":f"{name}({x},{order})","expected":float(fn(order,x)),"relativeTolerance":2e-12})
for name,fn in [("BESSELI",iv),("BESSELJ",jv)]:
 for order in [0,1,4,8]:
  for x in [0,.1,-.1,-2.5]: cases.append({"formula":f"{name}({x},{order})","expected":float(fn(order,x)),"relativeTolerance":2e-12})
cases.append({"formula":"BESSELJ(1,1.9)","expected":float(jv(1,1)),"relativeTolerance":2e-12})
errors=[{"formula":s,"expected":"#NUM!"} for s in ["BESSELJ(1,-1)","BESSELK(0,0)","BESSELY(0,0)","BESSELK(-1,2)","BESSELY(-1,1)"]]
unsupported=["BESSELJ(9,0)","BESSELI(1,9)","BESSELK(0.1,0)","BESSELY(0.1,0)","BESSELJ(2.404825557695773,0)"]
random.seed(9137)
stress=[]
for name, fn in functions.items():
 for _ in range(160):
  order=random.randrange(9); x=.5+7.5*random.random()
  stress.append({"formula":f"{name}({x!r},{order})","expected":float(fn(order,x)),"relativeTolerance":2e-12})
for name,fn in [("BESSELI",mp.besseli),("BESSELJ",mp.besselj),("BESSELK",mp.besselk),("BESSELY",mp.bessely)]:
 for x,order in [(.5,8),(2.5,4),(8,0)]:
  expected=float(fn(order,mp.mpf(x)))
  stress.append({"formula":f"{name}({x},{order})","expected":expected,"relativeTolerance":2e-12})
for name, roots, fn in [("BESSELJ",jn_zeros,mp.besselj),("BESSELY",yn_zeros,mp.bessely)]:
 for order in range(9):
  for root in roots(order,3):
   if root > 8: continue
   for offset in [-1e-8,-1e-6,0,1e-6,1e-8]:
    x=float(root+offset); expected=float(fn(order,mp.mpf(x)))
    stress.append({"formula":f"{name}({x!r},{order})","expected":expected,"relativeTolerance":2e-12})
p=next(Path("✏️s").rglob("🧫️fixtures/📊️distributions.json")).parent/"📊️bessel.json";data = {"cases":cases,"stress":stress,"errors":errors,"unsupported":unsupported}
lines = ["{"]
for index, (key, values) in enumerate(data.items()):
    lines.append("  " + json.dumps(key) + ": [")
    lines.extend("    " + json.dumps(value, separators=(",", ":")) + ("," if position + 1 < len(values) else "") for position, value in enumerate(values))
    lines.append("  ]" + ("," if index + 1 < len(data) else ""))
lines.append("}")
p.write_text("\n".join(lines) + "\n")
