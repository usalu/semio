"""🧲️ Brings files that live names and lacks: asks the machine that sent the importer, then the two that sent last beside the file, one after the other, and all others only for what none of the three has (by checksum), follows the missing relative imports of what it finds (and the crates and sources a found Cargo.toml names), takes a path only when all machines asked hold the same bytes, and writes stages of new files with code-stages.py (its checks: ignored, once live, keys, holds, tool files go to `asks`). A taken file that names a file live HAS, but in another text than its owner, is not staged alone: when no journal knows the owner's text (an edit not sent yet), the file is held back and said so with the companion (30 December: a new file read a key its unsent JSON neighbour had and live's did not). Lands nothing.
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
def newest(paths):
    """🧭️ The two machines that sent something last beside these files, by the last 6 MB of every machine's newest journal."""
    import glob
    near={os.path.dirname(os.path.dirname(p))+"/" for p in paths};last={}
    for d in glob.glob("/Users/Shared/semio-store/v1/origins/g1-m*"):
        o=os.path.basename(d);F=[f for f in glob.glob(d+"/segments/*.jsonl") if "/._" not in f]
        if o=="g1-"+sys.argv[1] or o in CLOSED or not F:continue
        f=max(F,key=os.path.getmtime)
        with open(f,"rb") as h:h.seek(max(0,os.path.getsize(f)-6_000_000));data=h.read().decode("utf8","replace")
        for l in data.split("\n"):
            k=l.find('"path":"');p=l[k+8:]
            if k>=0 and any(p.startswith(n) for n in near):q=l.find('"hlc":"');last[o]=max(last.get(o,""),l[q+7:q+20])
    return sorted(last,key=lambda o:last[o],reverse=True)[:2]
machine,todo=sys.argv[1],[os.path.normpath(p) for p in sys.argv[2:] if not p.startswith("--")];taken={};silent={};asked=set();refused={};owner_of={}
while todo:
    todo=[p for p in dict.fromkeys(todo) if p not in asked and not os.path.lexists(ROOT+p)];asked|=set(todo)
    if not todo:break
    left=set(todo)-set(allowed(todo));refused.update({p:"ignored or secret, not asked" for p in left});todo=[p for p in todo if p not in left]
    if not todo:break
    have=collections.defaultdict(lambda:collections.defaultdict(list));bytes_={}
    def hear(m,wanted):
        _,rows,error=base["ask"](m,wanted) if m not in CLOSED or closed_may() else (m,{},"not asked: hourly limit for closed machines")
        if error:silent[m]=error[:80]
        for p,row in rows.items():
            if row.get("sha256") and "base64" in row:
                raw=base64.b64decode(row["base64"])
                if hashlib.sha256(raw).hexdigest()==row["sha256"]:have[p][row["sha256"]].append((m,time.strftime("%d-%H:%M",time.localtime(row["mtimeMs"]/1000))));bytes_[row["sha256"]]=raw
    first=[x for x in dict.fromkeys(["g1-"+machine,*newest(todo)]) if x in base["MACHINES"]][:3]
    for m in first:hear(m,todo)
    for m in base["MACHINES"]:
        rest=[p for p in todo if not have.get(p)]
        if not rest:break
        if m not in first:hear(m,rest)
    following=[]
    for p in todo:
        versions=have.get(p,{})
        if len(versions)!=1:refused[p]="nobody" if not versions else {s[:8]:o for s,o in versions.items()};continue
        sha,owners=next(iter(versions.items()))
        if all(m in CLOSED for m,_ in owners):refused[p]=f"only on {owners}, not fetched from there";continue
        taken[p]=bytes_[sha];owner_of[p]=next(m for m,_ in owners if m not in CLOSED);print("take",sha[:8],owners,p[-110:])
        try:text=bytes_[sha].decode()
        except UnicodeDecodeError:continue
        if re.search(r"\.(ts|tsx|mts|mjs|js|rs)$|(^|/)Cargo\.toml$",p):following+=[q for q in base["half"]["names"](p,text) if not os.path.exists(ROOT+q) and q not in taken]
    todo=following
def companions():
    near=collections.defaultdict(set)
    for p,raw in taken.items():
        try:text=raw.decode()
        except UnicodeDecodeError:continue
        if re.search(r"\.(ts|tsx|mts|mjs|js|rs)$",p):
            for q in base["half"]["names"](p,text):
                if q not in taken and os.path.isfile(ROOT+q) and q in set(allowed([q])):near[owner_of[p]].add((q,p))
    other={}
    for m,pairs in near.items():
        _,rows,error=base["ask"](m,sorted({q for q,_ in pairs}))
        for q,p in pairs:
            row=rows.get(q) or {};sha=row.get("sha256")
            if error and not sha:other.setdefault(p,[]).append((q,"not compared: "+error[:60]))
            elif sha and sha!=hashlib.sha256(open(ROOT+q,"rb").read()).hexdigest() and not known(q,sha):other.setdefault(p,[]).append((q,f"{m} has {sha[:8]}, never sent"))
    return other
def known(path,sha):
    import glob,subprocess
    out=subprocess.run(["grep","-hF",sha,*(f for f in glob.glob("/Users/Shared/semio-store/v1/origins/*/segments/*.jsonl") if "/._" not in f)],capture_output=True,env={**os.environ,"LC_ALL":"C"}).stdout
    return any(json.loads(l).get("path")==path for l in out.splitlines())
held=companions()
while True:
    more={p for p,raw in taken.items() if p not in held and re.search(r"\.(ts|tsx|mts|mjs|js|rs)$",p) and any(q in held for q in base["half"]["names"](p,raw.decode("utf8","replace")))}
    if not more:break
    held.update({p:[("","names a held file")] for p in more})
for p,why in held.items():refused[p]="NEEDS ITS COMPANION: "+"; ".join(f"{q[-90:]} ({w})" for q,w in why);taken.pop(p)
print("no answer",silent);[print("NOT TAKEN",v,p) for p,v in refused.items()]
if taken and "--dry" not in sys.argv:
    ns={};exec(open(os.path.expanduser("~/.local/share/semio/code-stages.py")).read(),ns);out,no=ns["code_stages"](machine,taken,f"New files that live names and lacked, from g1-{machine}"+(f"; not compared with {', '.join(sorted(silent))}" if silent else ""))
    print("STAGES",out);[print("LEFT OUT",w,p[-110:]) for p,w in no.items()]
