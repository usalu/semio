"""📐️ Draws the figures of the mechanism from the results and logs of the carried jobs of one night, by reading only: what a stopped job stored, which units two machines both compiled for one source and why, how long a job takes from being taken to its first crate, and the peaks of units against their booking. Usage: python3 -I mechanism-figures.py"""
import collections,glob,json,os,re,statistics as s,time
R=os.path.expanduser("~/.local/share/semio/rce-logs/20261231/");res={}
for f in glob.glob(R+"queue-g1-m*.results.jsonl"):
    m=f.split("queue-")[1].split(".")[0]
    for l in open(f):
        if l.strip():
            d=json.loads(l)
            try:d["u"]=json.loads(d.get("units") or "{}")
            except ValueError:d["u"]={}
            res[(m,d["id"])]=d
stop=[(k,d) for k,d in res.items() if d.get("limited") and d["u"].get("build.units.compiled")]
print("(a) stopped jobs with compiled units:",len(stop),"| compiled",round(sum(d["u"]["build.units.compiled"] for _,d in stop)),"stored",round(sum(min(d["u"].get("build.units.stored",0),d["u"]["build.units.compiled"]) for _,d in stop)),"| seconds",sum(d.get("seconds") or 0 for _,d in stop))
for (m,i),d in sorted(stop,key=lambda x:-x[1]["u"]["build.units.compiled"])[:12]:print("   ",m,i,d.get("seconds"),"s compiled",round(d["u"]["build.units.compiled"]),"stored",round(d["u"].get("build.units.stored",0)),"refused",d["u"].get("cache.remote.refused"),str(d["limited"])[:60])
logs={}
for f in glob.glob(R+"queue-g1-m*@m*.out"):
    t=open(f,errors="replace").read();m=re.match(r".*queue-(g1-m\d+)-(.+)\.out$",f);logs[(m[1],m[2])]=t
src=collections.defaultdict(list)
for k,t in logs.items():
    d=re.findall(r"--source=([0-9a-f]{64})",t) or re.findall(r"sources? (?:is there )?([0-9a-f]{64})",t)
    miss=re.findall(r"\[units\] miss (\S+) (.*?)(?: / \[units\]|$)",t,re.M)
    if miss:src[k[1].split("@")[0]].append((k,miss))
print("(b) miss lines:",sum(len(m) for v in src.values() for _,m in v));why=collections.Counter()
for v in src.values():
    for _,m in v:
        for c,w in m:why[re.sub(r"nearest:\S+","nearest",re.sub(r"extern:\S+","extern",w))[:70]]+=1
for w,n in why.most_common(14):print("   ",n,w)
twice=collections.Counter()
for p,v in src.items():
    seen={}
    for k,m in sorted(v):
        for c,w in m:
            if c in seen and seen[c][0]!=k:twice[p]+=1
            seen.setdefault(c,(k,w))
print("    same piece, same crate missed on a later run:",dict(twice.most_common(10)))
rows=[]
for (m,i),d in res.items():
    u=d["u"];c=u.get("build.units.compiled",0);r=u.get("build.units.restored.fleet",0)+u.get("build.units.restored.local",0);t=d.get("seconds")
    if t and c+r>150:rows.append((m,i,t,c,r,u.get("build.units.restored.local",0)))
light=[x for x in rows if x[3]<=12]
print("    almost all from the cache (at most 12 compiled):",len(light),"jobs, units a second:",[f"{x[0][3:]} {x[1].split('@')[0][:24]} {round(x[4])} in {x[2]} s = {x[4]/x[2]:.1f}" for x in sorted(light,key=lambda x:-x[4]/x[2])][:14])
taken=[json.loads(x) for x in open(R+"pool-taken.jsonl")]
def sec(x):return time.mktime(time.strptime(x,"%Y-%m-%dT%H:%M:%S"))
wait=[];acc=[];first=[];send=[]
for y in taken:
    if y["state"] not in("done","back") or not y.get("job"):continue
    t=logs.get((y["by"],y["job"]));k=next((z["at"] for z in reversed(taken[:taken.index(y)]) if z["id"]==y["id"] and z["state"]=="taken" and z["by"]==y["by"]),None)
    if not t or not k:continue
    a=re.search(r"^(\S+) started,",t,re.M);b=re.search(r"^(\S+) job ",t,re.M)
    if a:wait.append(sec(a[1])-k)
    if a and b:acc.append(sec(b[1])-sec(a[1]))
    p=re.search(r"is preparing: capturing a consistent source snapshot \((\d+) of \1\)",t);q=re.search(r"^\[(?:(\d+) min )?(\d+) s\][^\n]*\n(?:(?!^\[)[^\n]*\n)*? +(?:Checking|Compiling|Downloaded|Updating)",t,re.M)
    if q:first.append(int(q[1] or 0)*60+int(q[2]))
pct=lambda l:f"{len(l)} jobs, median {s.median(l):.0f} s, a tenth over {sorted(l)[int(len(l)*.9)]:.0f} s" if l else "none"
print("(e) from taken to the command (sending, waiting for room):",pct(wait));print("    from the command to a job on the machine:",pct(acc));print("    from the command to the first crate:",pct(first))
for f in glob.glob(R+"queue-g1-m??.out"):
    a={}
    for l in open(f,errors="replace"):
        g=re.match(r"(\d\d):(\d\d):(\d\d) (\S+) (sending the source|source is there)",l)
        if g:
            x=int(g[1])*3600+int(g[2])*60+int(g[3])
            if g[5]=="sending the source":a[g[4]]=x
            elif g[4] in a:send.append((x-a.pop(g[4]))%86400)
print("    sending a source by its folder:",pct(send))
peak=collections.defaultdict(list);need=collections.defaultdict(set)
for t in logs.values():
    for c,k,mb in re.findall(r"unit (\S+?)@\S+?\|(\S+) peaked at (\d+) MB",t):peak[k.split("|")[-1]+" "+k.split("|")[0]].append(int(mb))
print("(c) peaks named above the budget:",{k:(len(v),min(v),round(s.median(v)),max(v)) for k,v in peak.items()})
guard=[d for d in res.values() if "memory" in str(d.get("limited"))];print("    jobs ended for memory:",len(guard),"with seconds",sum(d.get("seconds") or 0 for d in guard),"of",sum(d.get("seconds") or 0 for d in res.values()),"in",len(res),"jobs")
