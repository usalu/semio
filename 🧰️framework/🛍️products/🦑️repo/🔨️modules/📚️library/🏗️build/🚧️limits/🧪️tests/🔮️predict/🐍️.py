import json,math,sys
"""Independent recomputation of the compile-memory prediction: least squares by Gaussian elimination in exact fractions, the R-7 quantile, the history forecast and the split. Reads {kind, ...} cases from argv[1], prints one JSON array. numpy, when installed, must agree with the elimination (checked by the caller through `numpy`)."""
from fractions import Fraction
def r7(values,q):
    values=sorted(values);position=(len(values)-1)*q;lower=math.floor(position)
    return values[lower] if lower+1>=len(values) else values[lower]+(position-lower)*(values[lower+1]-values[lower])
def fit(points,q):
    rows=[[Fraction(1),Fraction(p["kloc"]).limit_denominator(10**9),Fraction(p["dependencies"])] for p in points]
    y=[Fraction(p["megabytes"]) for p in points]
    gram=[[sum(r[i]*r[j] for r in rows) for j in range(3)] for i in range(3)]
    moment=[sum(r[i]*v for r,v in zip(rows,y)) for i in range(3)]
    a=[g+[m] for g,m in zip(gram,moment)]
    for c in range(3):
        pivot=max(range(c,3),key=lambda r:abs(a[r][c]));a[c],a[pivot]=a[pivot],a[c]
        for r in range(3):
            if r!=c:
                f=a[r][c]/a[c][c];a[r]=[x-f*z for x,z in zip(a[r],a[c])]
    w=[a[i][3]/a[i][i] for i in range(3)]
    residuals=[float(v-(w[0]+w[1]*r[1]+w[2]*r[2])) for r,v in zip(rows,y)]
    result={"base":float(w[0]),"kloc":float(w[1]),"dependency":float(w[2]),"margin":math.ceil(max(0,r7(residuals,q)))}
    try:
        import numpy
        solution=numpy.linalg.lstsq(numpy.array([[float(x) for x in r] for r in rows]),numpy.array([float(v) for v in y]),rcond=None)[0]
        result["numpy"]=[float(v) for v in solution]
    except ImportError:
        pass
    return result
def predict(case):
    model=case["model"];history=sorted(case["history"],key=lambda r:r["atMs"])[-case["window"]:]
    if not history:
        return {"megabytes":math.ceil(model["baseMegabytes"]+model["megabytesPerKloc"]*case["lines"]/1000+model["megabytesPerDependency"]*case["dependencies"]+model["marginMegabytes"]),"source":"model"}
    recorded=math.ceil(case["headroom"]*r7([r["megabytes"] for r in history],case["quantile"]));newest=history[-1]
    grown=max(0,recorded-model["baseMegabytes"])*case["lines"]/newest["lines"]+min(recorded,model["baseMegabytes"]) if newest["lines"]>0 else recorded
    return {"megabytes":math.ceil(grown),"source":"history"}
def split(case):
    room=max(1,case["target"]-case["base"]);parts=max(2,math.ceil(max(0,case["megabytes"]-case["base"])/room))
    return {"parts":parts,"partLines":math.ceil(case["lines"]/parts)}
out=[]
for case in json.load(open(sys.argv[1])):
    out.append({"fit":lambda c:fit(c["points"],c["quantile"]),"predict":predict,"split":split}[case["kind"]](case))
print(json.dumps(out))
