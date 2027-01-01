#!/usr/bin/env python3
"""👀️ last-look.py <stage> <first 12 or more of its sum> --author=<machine> [--known=<machine>:<12 of sum or missing>,...] [--must=<machines that have to answer with live's text>] [--quiet=<machines that must have sent nothing for three days>]: right before a GO, is everything as it was judged?

Checks the sum of the stage, its bases against live, that the author still holds exactly the stage's texts, and that no other machine holds a text that is neither live's, the stage's nor a known one. Reads only. Exit 0: unchanged. 1: something differs. 2: the author did not answer."""
import base64,concurrent.futures as C,hashlib,json,os,subprocess,sys,time
H=os.path.expanduser("~/.local/share/semio/");L="/Users/ueli/Documents/semio/";os.chdir(L);h=lambda b:hashlib.sha256(b).hexdigest();rd=lambda p:open(p,"rb").read()
A=[a for a in sys.argv[1:] if not a.startswith("--")];O=dict(a[2:].split("=",1) for a in sys.argv[1:] if a.startswith("--") and "=" in a)
if len(A)!=2 or "author" not in O:print(__doc__);sys.exit(2)
S=H+A[0]+"/";d=json.load(open(S+"stage.json",encoding="utf8"));P=sorted(d["bases"]);bad=[];known={tuple(k.split(":")) for k in O.get("known","").split(",") if k}
F=os.path.dirname(os.path.dirname(os.path.abspath(__file__)))+"/FAST-LANDINGS-AND-TESTS/stage-sum.py";s=subprocess.run([sys.executable,"-I",F,A[0]],capture_output=True,text=True).stdout.split()
if not s or len(A[1])<12 or not s[0].startswith(A[1]):bad.append("the sum of the stage is another: "+(s[0][:12] if s else "none"))
live={p:h(rd(p)) if os.path.isfile(p) else None for p in P};new={p:h(rd(S+"tree/"+p)) if os.path.isfile(S+"tree/"+p) else None for p in P}
bad+=["live is no longer the base: "+p[-60:] for p in P if live[p]!=d["bases"][p]]
def ask(m):
    try:
        r=subprocess.run(["repo","fleet","mesh","call",m,"read","--json","--language=en","--input="+json.dumps({"paths":P},ensure_ascii=False)],capture_output=True,text=True,timeout=60).stdout;x=json.loads(r[r.index("{"):])["result"]
        g={f["path"]:h(base64.b64decode(f["base64"])) if f.get("base64") is not None else str(f.get("error")) for f in x.get("files") or x.get("rows")};return m,g if set(g)==set(P) else None
    except Exception:return m,None
silent=[];same=[]
with C.ThreadPoolExecutor(4) as e:
    for m,g in e.map(ask,["g1-m%02d"%i for i in range(1,23)]):
        if g is None:silent.append(m);continue
        if all(g[p]==(live[p] or "missing") for p in P):same.append(m)
        for p in P:
            if m==O["author"]:
                if g[p]!=new[p]:bad.append(f"{m}, the author, now has another text: {g[p][:12]} {p[-60:]}")
            elif g[p] not in(live[p],new[p]) and not(live[p] is None and g[p]=="missing") and (m,g[p][:12]) not in known:bad.append(f"{m} holds an unjudged text: {g[p][:12]} {p[-60:]}")
print(time.strftime("%d.%m %T"),"no answer from:",", ".join(silent) or "nobody")
bad+=[m+(" gave no answer, but has to" if m in silent else " does not hold live's text in every file") for m in O.get("must","").split(",") if m and m not in same]
for m in filter(None,O.get("quiet","").split(",")):
    try:t=os.path.getmtime("/Users/Shared/semio-store/v1/origins/"+m+"/head.json");print(m,"last sent",time.strftime("%d.%m %T",time.localtime(t)));bad+=[m+" has sent again"] if time.time()-t<3*86400 else []
    except OSError:bad.append(m+": last sending not readable")
print("answered with live's text in every file:",", ".join(same))
for b in bad:print("DIFFERS:",b)
if O["author"] in silent:print("the author did not answer: nothing can be said");sys.exit(2)
print("UNCHANGED" if not bad else "NOT UNCHANGED");sys.exit(1 if bad else 0)
