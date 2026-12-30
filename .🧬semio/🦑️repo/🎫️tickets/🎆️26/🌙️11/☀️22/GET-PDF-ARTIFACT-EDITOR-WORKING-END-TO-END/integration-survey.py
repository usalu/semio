import json,hashlib,os,sys
T=os.path.dirname(os.path.abspath(__file__))
def h(p): return hashlib.sha256(open(p,'rb').read()).hexdigest() if os.path.exists(p) else None
seen={}
for s in "SIGNING OPTIMISE UI SAVE LARGE FRAMEWORK".split():
    d=f"{T}/STAGE-{s}"; m=json.load(open(d+"/stage.json"))
    files=sorted(os.path.relpath(os.path.join(r,f),d+"/tree") for r,_,fs in os.walk(d+"/tree") for f in fs)
    print("==",s,len(files),"tree",len(m["bases"]),"bases, deletes",m["deletes"])
    for f in files:
        b=m["bases"].get(f,"MISSING"); live=h(f); new=h(f"{d}/tree/{f}")
        state="ok" if live==b else ("already-landed" if live==new else "STALE")
        if state!="ok" or f in seen: print(f"  {state} overlap={seen.get(f,[])} {f.split('🧱️base/')[-1]}")
        seen.setdefault(f,[]).append(s)
    for f in m["bases"]:
        if f not in files: print("  base without tree",f)
