"""🚚️ Takes framework files from g1-server that are newer there and unchanged here since 14:00, sha256 verified, old content kept; prints the files changed on both sides instead of touching them."""
import os,json,subprocess,time,base64,hashlib,re,sys,concurrent.futures as c
env=dict(os.environ,SEMIO_LANGUAGE="en"); K="/private/tmp/claude-501/s/246139639898/scratchpad/adopted-old/"; os.makedirs(K,exist_ok=True)
t0=time.mktime((2026,12,22,14,0,0,0,0,-1)); rows=[l.rstrip("\n").split(" ",4) for l in open(sys.argv[1],encoding="utf8")]
take,both=[],[]
for l in open(sys.argv[1],encoding="utf8"):
    m=re.match(r"(MISSING|NEWER THERE) (\d\d \d\d:\d\d) (.*)$",l)
    if not m or not m[3].startswith("🧰️framework") or re.search(r"🤖️generated|/🧑‍💻dev/(🔌️plugin|🧩️extension)-modules/|Cargo\.lock",m[3]): continue
    p=m[3]
    if m[1]=="MISSING": take.append(p)
    elif os.path.exists(p) and os.stat(p).st_mtime<t0: take.append(p)
    else: both.append(p)
print(len(take),"to take",len(both),"changed on both sides",flush=True)
def get(ps):
    out=[];rest=ps
    for _ in range(12):
        if not rest: break
        try:
            q=subprocess.run(["repo","fleet","mesh","call","g1-server","read","--input="+json.dumps({"paths":rest},ensure_ascii=False),"--json"],capture_output=True,text=True,env=env,timeout=120)
            r=json.JSONDecoder().raw_decode(q.stdout[q.stdout.index("{"):])[0]["result"]; out+=r["rows"]; rest=r.get("rest",[])
        except Exception: time.sleep(2)
    return out
n=0
with c.ThreadPoolExecutor(3) as x:
    for rs in x.map(get,[take[i:i+20] for i in range(0,len(take),20)]):
        for r in rs:
            p=r["path"]
            if "base64" not in r: print("refused",r.get("error"),p[-90:]); continue
            b=base64.b64decode(r["base64"]); assert hashlib.sha256(b).hexdigest()==r["sha256"]
            if os.path.exists(p):
                if os.stat(p).st_mtime>=t0: both.append(p); continue
                o=open(p,"rb").read(); open(K+hashlib.sha256(p.encode()).hexdigest()[:16],"wb").write(o)
            os.makedirs(os.path.dirname(p),exist_ok=True); q=p+".adopt"; open(q,"wb").write(b); os.replace(q,p); n+=1
print(n,"taken"); [print("BOTH",time.strftime("%H:%M",time.localtime(os.stat(p).st_mtime)),p) for p in sorted(both)]
