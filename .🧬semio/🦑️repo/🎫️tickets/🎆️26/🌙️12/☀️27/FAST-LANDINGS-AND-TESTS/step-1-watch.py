#!/usr/bin/env python3
"""📮️ step-1-watch.py [minutes] [machine...]: asks g1-m15 and m18, or the machines named, one after the other, every five minutes at most, which files of step 1 they have, in the first or the second version (the same programs); a machine that has all is not asked again. One line per change; ends with ALL HAVE THEM, exit 0, or when the time is up, exit 1. Reads the machines, changes nothing there."""
import json,os,subprocess,sys,time
T=os.path.dirname(os.path.abspath(__file__));L=os.path.expanduser("~/Documents/semio/");want={}
for n in("step-1-files-to-publish-again.txt","step-1-files-second-version.txt"):
    for l in open(T+"/"+n,encoding="utf8"):
        s,_,p=l.rstrip("\n").partition("  ")
        if p and not p.endswith(".md"):want.setdefault(p,set()).add(s)
def has(m):
    try:r=subprocess.run(["repo","fleet","mesh","call",m,"read","--input=-","--json","--language=en"],input=json.dumps({"paths":sorted(want)},ensure_ascii=False).encode(),capture_output=True,timeout=120,cwd=L).stdout.decode();d=json.JSONDecoder().raw_decode(r[r.find("{"):])[0]
    except (OSError,ValueError,subprocess.SubprocessError):return None
    rows=(d.get("result") or {}).get("rows");return None if not rows else sum(x.get("sha256") in want.get(x["path"],()) for x in rows)
left=sys.argv[2:] or ["g1-m15","g1-m18"];last={};end=time.time()+60*float(sys.argv[1] if len(sys.argv)>1 else 60)
while time.time()<end:
    for m in list(left):
        n=has(m)
        if n!=last.get(m,-1):print(time.strftime("%T"),m,"no answer" if n is None else f"{n} of {len(want)}",flush=True);last[m]=n
        if n==len(want):left.remove(m)
    if not left:print(time.strftime("%T"),"ALL HAVE THEM",flush=True);sys.exit(0)
    time.sleep(300)
print("time is up",flush=True);sys.exit(1)
