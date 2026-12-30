"""🔬 Independently checks the retained decimal geometry vectors."""
from decimal import Decimal, localcontext
import json, pathlib
vectors=json.loads((pathlib.Path(__file__).parent/'ifc-structural-decimal-seam-cases.json').read_text())
with localcontext() as context:
 context.prec=200
 for case in vectors['cases']:
  (ax,ay),(bx,by),(cx,cy)=[[Decimal(v) for v in point] for point in case['points']]
  det=(bx-ax)*(cy-ay)-(by-ay)*(cx-ax)
  assert (det==0)==case['collinear'],case['id']
  print(case['id'],str(det))
