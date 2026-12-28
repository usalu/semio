"""Joins each refusal of rows.json with the worker's metrics of the same minute. Arguments: rows.json."""
import collections,importlib,json,re,statistics,sys,time
sys.dont_write_bytecode=True;sys.path.insert(0,__file__.rsplit("/",1)[0]);N=importlib.import_module("no-idle-rings")
MB=1048576
def state(w,ms):
    g=lambda m:N.at(w,ms,m)
    a,t,s,l,c,p=(g(m) for m in("host.memory.available","host.memory.total","host.swap.used","host.cpu.load","host.cpu.cores","host.memory.pressure"))
    if not(a and t): return None
    total=t[0]/MB;A=a[0]/MB;swap=(s[0]/MB if s else 0);floor=max(1536,min(4096,int(total*.15)))
    charge=min(total*.075,max(0,swap-total*.25)*.5);lane=min(2048,total*.0625)
    return dict(A=A,total=total,floor=floor,charge=charge,lane=lane,U=A-charge-floor-lane,load=(l[0]/c[0]) if l and c else None,pressure=p[1] if p else None,bucket=a[2])
rows=json.load(open(sys.argv[1]));mem=[];head=[];after=[]
for r in rows:
    if not r["pinned"]: continue
    for w,reason,body in r["reasons"]:
        s=state(w,r["end"]*1000)
        if reason=="before: memory":
            m=re.search(r"memory: (\d+) of (\d+) MB",body);x,y=map(int,m.groups());mem.append((w,r["end"],x,y,s))
        elif reason=="before: headroom": head.append((w,r["end"],s))
        elif reason in("after: memory","after: queue-order"): after.append((w,r["end"],reason,s))
md=lambda v:int(statistics.median(v)) if v else None
print("MEMORY refusals",len(mem),"with state",sum(1 for m in mem if m[4]))
ok=[m for m in mem if m[4]]
print(" need Y",collections.Counter(m[3] for m in mem),"X==0:",sum(m[2]==0 for m in mem))
print(" physical A-1024>=Y",sum(m[4]["A"]-1024>=m[3] for m in ok),"accepted w/o gap U>=Y",sum(m[4]["U"]>=m[3] for m in ok),"U+lane>=Y",sum(m[4]["U"]+m[4]["lane"]>=m[3] for m in ok))
print(" med A",md([m[4]["A"] for m in ok]),"med X",md([m[2] for m in ok]),"med U",md([m[4]["U"] for m in ok]),"med gap U-X",md([m[4]["U"]-m[2] for m in ok]),"med deficit",md([m[3]-m[2] for m in ok]))
W=collections.defaultdict(list)
for m in ok: W[m[0]].append(m)
for w in sorted(W): v=W[w];print("  ",w,"n",len(v),"A",md([m[4]["A"] for m in v]),"X",md([m[2] for m in v]),"U",md([m[4]["U"] for m in v]),"gap",md([max(0,m[4]["U"]-m[2]) for m in v]),"acc",sum(m[4]["U"]>=m[3] for m in v))
def cls(s):
    if s is None: return "no record"
    if s["load"] is not None and s["load"]>=1.5: return "load per core >= 1.5"
    if s["pressure"] and s["pressure"]>=2: return "pressure critical"
    if s["U"]<256: return "memory below floor+lane+256 even without reservations"
    if s["pressure"] and s["pressure"]>=1: return "pressure warn, U>=256"
    return "load<1.5, pressure normal, U>=256 (reservations or ledger queue)"
for name,L,get in(("HEADROOM",head,lambda x:x[2]),("AFTER-ACCEPT",after,lambda x:x[3])):
    print(name,len(L))
    for k,n in collections.Counter(cls(get(x)) for x in L).most_common(): print("   ",n,k)
    W=collections.defaultdict(list)
    for x in L: W[x[0]].append(get(x))
    for w in sorted(W):
        v=[s for s in W[w] if s];print("  ",w,"n",len(W[w]),"A",md([s["A"] for s in v]),"U",md([s["U"] for s in v]),"load/core %.1f"%statistics.median([s["load"] or 0 for s in v]) if v else "", dict(collections.Counter(cls(s).split()[0] for s in W[w])))
json.dump(dict(mem=mem,head=head,after=after),open(sys.argv[1].replace("rows","states"),"w"))
