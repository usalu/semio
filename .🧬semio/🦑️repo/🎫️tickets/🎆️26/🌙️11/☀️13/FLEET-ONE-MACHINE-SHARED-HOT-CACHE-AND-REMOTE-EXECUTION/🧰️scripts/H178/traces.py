import os,re,sys,json,collections
d=os.path.join(os.environ["TMPDIR"],"semio-footprint")
pat=re.compile(r"^(\S+) graph: (?:starved )?sample step ([^\s(:]+)(?: \([^)]*\))?: footprint (\d+) MB.*?resident (\d+) MB, managed (\d+) MB, external (\d+) MB, buffers (\d+) MB, (\d+) objects")
rows=[]
for n in os.listdir(d):
    if not n.endswith(".log"):continue
    steps=collections.OrderedDict();grant=None;first=last=None;peak=dict(f=0,m=0,e=0,o=0,r=0)
    for line in open(os.path.join(d,n),errors="ignore"):
        g=re.search(r"gate installed pid=\d+ grant=(\d+) MB",line)
        if g:grant=int(g.group(1))
        m=pat.match(line)
        if not m:continue
        t,s,f,r,mg,e,b,o=m.groups();f,r,mg,e,o=int(f),int(r),int(mg),int(e),int(o)
        first=first or t;last=t
        st=steps.setdefault(s,dict(f=0,m=0,e=0,o=0,n=0));st["n"]+=1
        for k,v in(("f",f),("m",mg),("e",e),("o",o)):st[k]=max(st[k],v);peak[k]=max(peak[k],v)
        peak["r"]=max(peak["r"],r)
    if steps:rows.append(dict(pid=n[:-4],grant=grant,first=first,last=last,peak=peak,steps={k:v for k,v in steps.items()}))
json.dump(rows,open(sys.argv[1],"w"))
print(len(rows),"traces with samples")
bystep=collections.defaultdict(lambda:dict(n=0,f=[],m=[],e=[]))
for r in rows:
    key=tuple(r["steps"].keys())[-1]
    b=bystep[key];b["n"]+=1;b["f"].append(r["peak"]["f"]);b["m"].append(r["peak"]["m"]);b["e"].append(r["peak"]["e"])
def q(v,p):v=sorted(v);return v[min(len(v)-1,int(p*len(v)))]
for k,b in sorted(bystep.items(),key=lambda x:-x[1]["n"])[:25]:
    print(f"{k:34} n={b['n']:4} footprint p50={q(b['f'],.5):6} p90={q(b['f'],.9):6} max={max(b['f']):6}  managed p90={q(b['m'],.9):6} external p90={q(b['e'],.9):6}")
