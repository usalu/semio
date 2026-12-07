import sys
src,out=sys.argv[1:3];maps=[a.split("=") for a in sys.argv[3:]]
ren={}
dirs={}
for a,b in maps:
    nid,_,nd=b.partition(":");ren[a]=nid;dirs[a]=nd
res=[]
for l in open(src).read().splitlines():
    x=l.split()
    if not x:continue
    old=x[0]
    if old in ren:x[0]=ren[old];x[1]=dirs[old]
    if len(x)>2:x[2]=",".join(ren.get(a,a) for a in x[2].split(","))
    res.append(" ".join(x))
open(out,"w").write("\n".join(res)+"\n")
