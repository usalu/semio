import glob,json,os
paths=open("/private/tmp/claude-501/s/799546509126/scratchpad/contracts.txt").read().split("\n")
ev={p:{} for p in paths}
for f in glob.glob("/Users/Shared/semio-store/v1/origins/*/segments/*.jsonl"):
    for l in open(f,encoding="utf8",errors="replace"):
        if '"put"' not in l: continue
        for p in paths:
            if p in l:
                try:e=json.loads(l)
                except: continue
                if e.get("path")==p and e["sha256"] not in ev[p]: ev[p][e["sha256"]]=e["hlc"]
out={}
for p in paths:
    vs=sorted(ev[p].items(),key=lambda kv:kv[1])[-6:]
    cur=None
    out[p]=[sha for sha,_ in vs]
    print(p[-50:],[ (s[:8],h.split("-")[0][-6:]) for s,h in vs])
json.dump(out,open("/private/tmp/claude-501/s/799546509126/scratchpad/versions.json","w"),ensure_ascii=False)
