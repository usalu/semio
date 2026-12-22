"""Generate finite-population worksheet cases with SciPy's hypergeometric distribution."""
import json
from fractions import Fraction
from math import comb
from pathlib import Path
import sys
from scipy.stats import hypergeom

rows=[]
for N,K,n,counts in ((20,8,4,[0,1,3,4]),(100,50,59,[9,15,30,49]),(1000,30,20,[0,1,5,20]),(10000,3000,350,[0,11,45,105,300]),(100000,50000,1024,[200,300,512,600])):
    for x in counts:
        rows.append(dict(formula=f"HYPGEOM.DIST({x},{n},{K},{N},FALSE)",result=float(hypergeom.pmf(x,N,K,n))))
        rows.append(dict(formula=f"HYPGEOM.DIST({x},{n},{K},{N},TRUE)",result=float(hypergeom.cdf(x,N,K,n))))
N,K,n,x=2**52,2**51-1,12,5
expected=Fraction(comb(K,x)*comb(N-K,n-x),comb(N,n))
rows.append(dict(formula=f"HYPGEOMDIST({x},{n},{K},2^52)",result=float(expected)))
rows.append(dict(formula="HYPGEOMDIST(1.9,4.2,8.7,20.5)",result=float(hypergeom.pmf(1,20,8,4))))
for case in ("HYPGEOM.DIST(-1,4,8,20,FALSE)","HYPGEOM.DIST(4,4,2,20,TRUE)","HYPGEOM.DIST(1,10,9,10,FALSE)","HYPGEOM.DIST(0,0,8,20,FALSE)","HYPGEOM.DIST(0,3,0,20,TRUE)"):
    rows.append(dict(formula=case,result="#NUM!"))
Path(sys.argv[1]).write_text(json.dumps(rows,indent=2)+"\n")
print(f"Wrote {len(rows)} hypergeometric fixture cases")
