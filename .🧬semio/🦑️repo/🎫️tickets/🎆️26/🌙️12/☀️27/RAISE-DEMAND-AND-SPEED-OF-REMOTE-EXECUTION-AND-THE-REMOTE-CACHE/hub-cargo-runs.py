"""🧮️ Counts the Cargo runs this machine started in the last 24 h from the run records (`.cache/f/runs/*/run.json`): form, verb, exit code, minutes, and for `fleet run` the last lines that name why it failed. A stage or gate run can appear twice, as wrapper and as inner run; the forms are therefore listed apart and never summed."""
import json,os,time,calendar,collections,re,sys
root=".cache/f/runs";now=time.time();c=collections.defaultdict(list);fleet=[]
for e in os.scandir(root):
    m=re.match(r"(\d{8})T(\d{6})",e.name)
    if not m or now-calendar.timegm(time.strptime(m[1]+m[2],"%Y%m%d%H%M%S"))>86400: continue
    try:d=json.load(open(os.path.join(e.path,"run.json")))
    except Exception: continue
    s=str(d.get("command"))
    f=re.match(r"repo (?:--\S+ )*fleet run .*?\bcargo (check|build|carried)\b(.*)",s)
    if f: form=("fleet run",f[1]+(" "+(re.search(r"--action=(\w+)",s) or ["",""])[1] if f[1]=="carried" else ""))
    elif re.match(r"repo (?:--\S+ )*stage cargo ",s): form=("stage cargo",(re.search(r" -- (?:\+\S+ )?(\w+)",s) or ["","?"])[1])
    elif re.match(r"repo (?:--\S+ )*cargo ",s): form=("overlay cargo" if re.search(r"st-agent|/\.l/|snapshot",s) else "repo cargo",(re.search(r" -- (?:\+\S+ )?(\w+)",s) or re.search(r"cargo (check|build)",s) or ["","?"])[1])
    else: continue
    c[form].append(d)
    if form[0]=="fleet run": fleet.append((e.name,s,d,e.path))
for k in sorted(c):
    r=c[k];print(k,"n",len(r),"exit",dict(collections.Counter(str(x.get("exitCode")) for x in r)),"minutes",round(sum((x.get("durationMs") or 0) for x in r)/6e4),"longest",round(max((x.get("durationMs") or 0) for x in r)/6e4,1))
why=collections.Counter()
for name,s,d,p in fleet:
    if d.get("exitCode")==0: continue
    try:t=open(os.path.join(p,"output.log"),errors="ignore").read()[-6000:]
    except Exception: t=" ".join(map(str,d.get("result") or []))
    k="?"
    for w,pat in (("upload timeout","upload"),("cache 503","HTTP 503|answered 503"),("not ready","not ready|not-ready|not serving|not-serving"),("no headroom","headroom|not enough free memory|MB are free"),("no cut","no-cut|consistent cut|replica cut"),("observation timeout","exceeded 8000|observation"),("compile error","error\\[E|could not compile"),("queue","No other machine|queue")):
        if re.search(pat,t): k=w;break
    why[k]+=1
print("fleet run failures by first matching text",why.most_common())
if "-v" in sys.argv:
    for name,s,d,p in sorted(fleet): print(name[:15],d.get("exitCode"),round((d.get("durationMs") or 0)/6e4,1),s[:170])
