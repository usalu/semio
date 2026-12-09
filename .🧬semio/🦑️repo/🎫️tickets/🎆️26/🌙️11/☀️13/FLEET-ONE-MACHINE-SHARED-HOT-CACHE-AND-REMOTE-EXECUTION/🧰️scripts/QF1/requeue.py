import sys,os
q,i,d=sys.argv[1:4];deps=sys.argv[4] if len(sys.argv)>4 else None
L=open(q,encoding="utf8").read().split("\n");out=[]
for l in L:
    f=l.split()
    if f and f[0]==i:
        f[1]=d
        if deps is not None:f=f[:2]+([deps] if deps!="-" else [])
        l=" ".join(f)
    out.append(l)
open(q+".qf1","w",encoding="utf8").write("\n".join(out));os.replace(q+".qf1",q)
