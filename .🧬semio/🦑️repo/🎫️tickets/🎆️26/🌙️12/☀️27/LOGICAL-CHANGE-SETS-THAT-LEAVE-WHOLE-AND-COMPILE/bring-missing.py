"""🧲️ Brings files that live names and lacks: asks every reachable machine for them by checksum, follows the missing relative imports of what it finds, takes a path only when all machines that have it hold the same bytes, and writes stages of new files with code-stages.py (its checks: ignored, once live, keys, holds, tool files go to `asks`). Lands nothing.
Usage: python3 -I bring-missing.py <m21: names the stage> <path>…  (paths relative to the repository; more than one form of a path is not guessed)"""
import base64,collections,concurrent.futures,hashlib,json,os,re,sys,time
os.environ.update(GIT_CONFIG_COUNT="1",GIT_CONFIG_KEY_0="core.fsmonitor",GIT_CONFIG_VALUE_0="false")
HERE=os.path.dirname(os.path.abspath(__file__));source=open(HERE+"/missing-now.py",encoding="utf8").read().rsplit("\nmain()",1)[0]
base={"__name__":"m","__file__":HERE+"/missing-now.py"};exec(compile(source,"missing-now.py","exec"),base);ROOT=base["ROOT"]
CLOSED=("g1-m01","g1-m14");USED=HERE+"/🗑️generated/closed-reads.txt"
def allowed(paths):
    import subprocess
    out=subprocess.run(["git","-c","core.fsmonitor=false","check-ignore","--no-index","-z","--stdin"],cwd=ROOT,input="\0".join(paths).encode(),capture_output=True,env={**os.environ,"GIT_OPTIONAL_LOCKS":"0"})
    ignored=set(out.stdout.decode().split("\0")) if out.returncode in(0,1) else set(paths)
    return [p for p in paths if p not in ignored and not re.search(r"(^|/)(\.|secrets?/|\.env)|\.(pem|key|p12|pfx)$",p)]
import threading
GATE=threading.Lock()
def closed_may():
  with GATE:
      times=[float(x) for x in open(USED).read().split()] if os.path.isfile(USED) else [];recent=[x for x in times if x>time.time()-3600]
      if len(recent)>=12:return False
      open(USED,"w").write(" ".join(map(str,recent+[time.time()])));return True
machine,todo=sys.argv[1],[os.path.normpath(p) for p in sys.argv[2:] if not p.startswith("--")];taken={};silent={};asked=set();refused={}
while todo:
    todo=[p for p in dict.fromkeys(todo) if p not in asked and not os.path.lexists(ROOT+p)];asked|=set(todo)
    if not todo:break
    left=set(todo)-set(allowed(todo));refused.update({p:"ignored or secret, not asked" for p in left});todo=[p for p in todo if p not in left]
    if not todo:break
    have=collections.defaultdict(lambda:collections.defaultdict(list));bytes_={}
    with concurrent.futures.ThreadPoolExecutor(5) as pool:
        for m,rows,error in pool.map(lambda m:base["ask"](m,todo) if m not in CLOSED or closed_may() else (m,{},"not asked: hourly limit for closed machines"),base["MACHINES"]):
            if error:silent[m]=error[:80]
            for p,row in rows.items():
                if row.get("sha256") and "base64" in row:
                    raw=base64.b64decode(row["base64"])
                    if hashlib.sha256(raw).hexdigest()==row["sha256"]:have[p][row["sha256"]].append((m,time.strftime("%d-%H:%M",time.localtime(row["mtimeMs"]/1000))));bytes_[row["sha256"]]=raw
    following=[]
    for p in todo:
        versions=have.get(p,{})
        if len(versions)!=1:refused[p]="nobody" if not versions else {s[:8]:o for s,o in versions.items()};continue
        sha,owners=next(iter(versions.items()))
        if all(m in CLOSED for m,_ in owners):refused[p]=f"only on {owners}, not fetched from there";continue
        taken[p]=bytes_[sha];print("take",sha[:8],owners,p[-110:])
        try:text=bytes_[sha].decode()
        except UnicodeDecodeError:continue
        if re.search(r"\.(ts|tsx|mts|mjs|js|rs)$",p):following+=[q for q in base["half"]["names"](p,text) if not os.path.exists(ROOT+q) and q not in taken]
    todo=following
print("no answer",silent);[print("NOT TAKEN",v,p) for p,v in refused.items()]
if taken and "--dry" not in sys.argv:
    ns={};exec(open(os.path.expanduser("~/.local/share/semio/code-stages.py")).read(),ns);out,no=ns["code_stages"](machine,taken,f"New files that live names and lacked, from g1-{machine}"+(f"; not compared with {', '.join(sorted(silent))}" if silent else ""))
    print("STAGES",out);[print("LEFT OUT",w,p[-110:]) for p,w in no.items()]
