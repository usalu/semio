"""Workers' state in one minute (metrics rings) and the scheduler's events around it. Arguments: HH:MM local."""
import collections,importlib,re,sys,time,calendar,json,os
sys.dont_write_bytecode=True;sys.path.insert(0,__file__.rsplit("/",1)[0]);N=importlib.import_module("no-idle-rings");S=importlib.import_module("no-idle-states") if False else None
MB=1048576
at=time.mktime(time.strptime(time.strftime("%Y-%m-%d ")+sys.argv[1],"%Y-%m-%d %H:%M"))
def state(w,ms):
    g=lambda m:N.at(w,ms,m)
    a,t,s,l,c,p=(g(m) for m in("host.memory.available","host.memory.total","host.swap.used","host.cpu.load","host.cpu.cores","host.memory.pressure"))
    if not(a and t): return None
    total=t[0]/MB;A=a[0]/MB;swap=(s[0]/MB if s else 0);floor=max(1536,min(4096,int(total*.15)))
    U=A-min(total*.075,max(0,swap-total*.25)*.5)-floor-min(2048,total*.0625)
    return A,U,(l[0]/c[0]) if l and c else 0,p[1] if p else 0
W={w:state(w,at*1000+30000) for w in["g1-server"]+["g1-m%02d"%n for n in range(1,23)]}
print("worker A U load/core pressure")
for w,s in W.items(): print(w,"no record" if s is None else (int(s[0]),int(s[1]),round(s[2],1),s[3]))
for peak in(1024,1536,4096,5295):
    for label,room in(("physical(A-1024)",lambda s:s[0]-1024),("ledger without reservations(U)",lambda s:s[1])):
        fit={w:int(max(0,room(s))//peak) for w,s in W.items() if s and s[2]<1.5 and s[3]<2 and w!="g1-server"}
        print(peak,label,"actions that fit:",sum(min(10,v) for v in fit.values()),"on workers:",sum(v>0 for v in fit.values()),"of",len(fit))
ev=[];
for f in("build-scheduler.log.1","build-scheduler.log"):
    for l in open("/Users/ueli/Documents/semio/.cache/f/sidecars/"+f,errors="replace"):
        try: t=calendar.timegm(time.strptime(l[:19],"%Y-%m-%dT%H:%M:%S"))
        except ValueError: continue
        if at-300<=t<at+360: ev.append((t,l.rstrip()))
H=collections.defaultdict(list);K=collections.Counter()
for t,l in ev:
    m=re.search(r" scheduler (\w[\w-]*): (?:([0-9a-f]{12}/\d+))?(.*)",l)
    if not m: continue
    K[m.group(1)]+=1
    if m.group(2): H[m.group(2)].append((t,m.group(1),m.group(3)))
print("events",dict(K),"distinct actions",len(H))
C=collections.Counter(re.match(r" by \S+: ([a-z-]+)",d).group(1) for v in H.values() for _,k,d in v if k=="refused" and re.match(r" by \S+: ([a-z-]+)",d))
print("worker refusals by cause",dict(C))
for t,l in ev:
    if "summary" in l and at-60<=t<at+120: print(l[:300])
