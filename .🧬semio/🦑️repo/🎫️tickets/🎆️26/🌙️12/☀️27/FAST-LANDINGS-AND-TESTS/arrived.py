#!/usr/bin/env python3
"""🛬️ arrived.py <minutes> <stage>[,<stage>...] <end of a path>... [-- <machine>...]: which machines have the named files with a text of one of the stages. Asks one machine after the other, every 60 s, one that has all is not asked again; ends with ALL HAVE THEM, exit 0, or exit 1 when the time is up. Reads only."""
import hashlib,json,os,subprocess,sys,time
sys.path.insert(0,os.path.dirname(os.path.abspath(__file__)));import macs
S=os.path.expanduser("~/.local/share/semio/");L=os.path.expanduser("~/Documents/semio/");a=sys.argv[1:];k=a.index("--") if "--" in a else len(a);left=a[k+1:] or ["g1-"+m for m in macs.asked()];want={};last={}
for s in a[1].split(","):
    for p in json.load(open(S+s+"/stage.json",encoding="utf8"))["bases"]:
        if any(p.endswith(e) for e in a[2:k]):want.setdefault(p,set()).add(hashlib.sha256(open(S+s+"/tree/"+p,"rb").read()).hexdigest())
print("files:",*[p[-70:] for p in want],sep="\n  ",flush=True);end=time.time()+60*float(a[0])
while want and time.time()<end:
    for m in list(left):
        try:r=subprocess.run(["repo","fleet","mesh","call",m,"read","--input=-","--json","--language=en"],input=json.dumps({"paths":sorted(want)},ensure_ascii=False).encode(),capture_output=True,timeout=60,cwd=L).stdout.decode();n=sum(x.get("sha256") in want[x["path"]] for x in json.JSONDecoder().raw_decode(r[r.find("{"):])[0]["result"]["rows"])
        except (OSError,ValueError,KeyError,TypeError,subprocess.SubprocessError):n=None
        if n==len(want):left.remove(m);print(time.strftime("%T"),m,"HAS ALL",flush=True)
        elif last.get(m,-1)!=n:last[m]=n;print(time.strftime("%T"),m,"no answer" if n is None else f"{n} of {len(want)}",flush=True)
    if not left:print(time.strftime("%T"),"ALL HAVE THEM",flush=True);sys.exit(0)
    time.sleep(60)
print("time is up, missing:",*left,flush=True);sys.exit(1)
