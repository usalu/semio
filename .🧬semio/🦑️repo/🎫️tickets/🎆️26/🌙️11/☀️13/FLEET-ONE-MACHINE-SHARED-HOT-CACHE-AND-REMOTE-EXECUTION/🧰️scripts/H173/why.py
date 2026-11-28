import sys,re,collections
sys.path.insert(0,__file__.rsplit("/",1)[0])
from restarts import *
role=sys.argv[1];pat=sys.argv[2]
me=f"{SC}/🟦️.ts";ent=[me,f"{SC}/{ROLES[role]}/🟦️.ts"];par={e:None for e in ent};stack=list(ent)
while stack:
    p=stack.pop(0)
    st,dy=edges(p)
    for sp in st:
        q=res(p,sp)
        if q and q not in par:par[q]=p;stack.append(q)
for p in par:
    if re.search(pat,p):
        chain=[];x=p
        while x:chain.append(x.split("/📚️library/")[-1].replace(LIB,""));x=par[x]
        print(" <- ".join(c[-60:] for c in chain[:8]));break
