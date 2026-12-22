"""Generate worksheet regression and prediction fixtures using NumPy's SVD solver."""
import json
from pathlib import Path
import sys
import numpy as np

def array(x):
    return "{" + ";".join(",".join(str(item) for item in row) for row in x) + "}"

def regress(values, samples, intercept=True, exponential=False, stats=False):
    y=np.array(values,dtype=float).reshape(-1)
    if exponential:y=np.log(y)
    x=np.array(samples,dtype=float)
    if intercept:x=np.column_stack([x,np.ones(len(y))])
    beta,_,rank,_=np.linalg.lstsq(x,y,rcond=None)
    residual=y-x@beta
    ss_resid=float(residual@residual)
    ss_total=float(np.sum((y-y.mean())**2)) if intercept else float(y@y)
    ss_model=ss_total-ss_resid
    degrees=int(len(y)-rank)
    if intercept:
        coefficients=np.concatenate((beta[:-1][::-1],beta[-1:]))
    else:
        coefficients=np.concatenate((beta[::-1],[0.0]))
    out=[(np.exp(coefficients) if exponential else coefficients).tolist()]
    if stats:
        error_variance=ss_resid/degrees
        errors=np.sqrt(np.diag(np.linalg.pinv(x.T@x))*error_variance)
        out.append(np.concatenate((errors[:-1][::-1],errors[-1:])).tolist())
        out.extend([[ss_model/ss_total, error_variance**0.5], [ss_model/(rank-1)/error_variance,degrees], [ss_model,ss_resid]])
        for i in range(2,len(out)):out[i]+= ["#N/A"] * (x.shape[1]-2)
    return out,beta

rows=[]
def add(formula,result):
    rows.append(dict(formula=formula,result=result))
xs=[[1],[2],[3],[4]]
ys=[[3],[5],[7],[9]]
for name in ("LINEST","LOGEST"):
    for const in (True,False):
        expected,_=regress(ys,xs,const,name=="LOGEST")
        add(f"{name}({array(ys)},{array(xs)},{str(const).upper()})",expected)

expected,_=regress([[3,5,7,9]],xs)
add("LINEST({3,5,7,9})",expected)
add("LINEST({3,5;7,9},{1,2;3,4})",expected)

xs=[[1,4],[2,1],[3,3],[4,2],[5,7],[6,5]]
ys=[[5],[5],[10],[11],[21],[20]]
expected,beta=regress(ys,xs,stats=True)
add(f"LINEST({array(ys)},{array(xs)},TRUE,TRUE)",expected)
add(f"LINEST({array(list(zip(*ys)))},{array(list(zip(*xs)))})",[expected[0]])
points=[[7,1],[8,2]]
predicted=np.column_stack([points,np.ones(len(points))])@beta
add(f"TREND({array(ys)},{array(xs)},{array(points)})",[[float(value)] for value in predicted])
add(f"TREND({array(list(zip(*ys)))},{array(list(zip(*xs)))},{array(list(zip(*points)))})",[predicted.tolist()])
add("TREND({3,5;7,9},{1,2;3,4},{5,6;7,8})",[[11,13],[15,17]])
add("GROWTH({3;6;12},{1;2;3},{4;5})",[[24],[48]])
add("GROWTH({3;6;12},,{4;5})",[[24],[48]])
add("LINEST({3;5;7;9},{1,2;2,4;3,6;4,8})",[[-0.0,2.0,1.0]])
add("GROWTH({-3;6;12})","#NUM!")
add("TREND({1;2;3},{1;2})","#REF!")
Path(sys.argv[1]).write_text(json.dumps(rows,indent=2)+"\n")
print(f"Wrote {len(rows)} regression fixture cases")
