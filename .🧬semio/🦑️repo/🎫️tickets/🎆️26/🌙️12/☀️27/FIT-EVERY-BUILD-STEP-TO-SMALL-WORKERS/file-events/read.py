import re,collections,sys
w={};g={};odd=[];flags=collections.Counter();ids=[]
for l in open(sys.argv[1],errors="replace"):
    m=re.match(r"([\d.]+) wrote (\S+)$",l)
    if m: w[m[2]]=float(m[1]);continue
    t,f,i,p=l.rstrip("\n").split(" ",3);flags[f]+=1;n=p.rsplit("/",1)[-1];ids.append(int(i))
    if n in w or re.fullmatch(r"[a-z]*f\d+",n): g.setdefault(n,float(t))
    else: odd.append((f,p[-60:]))
print("written",len(w),"| reported",len(g),"| never",len([k for k in w if k not in g]),[k for k in w if k not in g][:12]);print("flags",dict(flags),"| other rows",len(odd),odd[:4]);late=sorted(g[k]-w[k] for k in g if k in w);print("seconds: median %.2f, 90 %% %.2f, latest %.2f"%(late[len(late)//2],late[int(len(late)*.9)],late[-1]) if late else "nothing")
