import sys
src,out=sys.argv[1:3];m=dict(a.split("=") for a in sys.argv[3:])
r=[]
for l in open(src).read().splitlines():
    x=l.split()
    if x and x[0] in m:x[1]=m[x[0]]
    r.append(" ".join(x))
open(out,"w").write("\n".join(r)+"\n")
