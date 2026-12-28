import json,glob,time,os,sys,re
S="/Users/Shared/semio-store/v1";B="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/"
R="🌐️remote-execution/🚀️offload/"
want={B+R+"🛰️remote-operation/📐️policy/🟦️.ts":["createRemoteProgressV1"],B+"🔬️test-file/🟦️.ts":["incomplete=rows"],B+R+"🟦️.ts":["attemptMilliseconds","AbortSignal.timeout(attempt"],B+R+"🧪️tests/⏱️timeouts/🔣️.json":["cacheHealth"],B+R+"🧪️tests/⏱️timeouts/🟦️.ts":["observed fleet response"],B+"🌐️remote-cache/🛰️fleet/🪪️identity/🟦️.ts":["key listing failed:"],B+"🌐️remote-cache/🧭️peers/🧪️tests/🟦️.ts":["peer origin is admitted"],B+R+"🛰️remote-operation/⌨️command/🧪️tests/placement-budget.test.ts":["coalesce"],B+"🔬️test-file/🧪️tests/🌐️remote/🟦️.ts":["remote-only requires every"],B+R+"🧪️tests/cache-health-attempt.test.ts":["x"],B+R+"🧪️tests/🧷️memo-root/🟦️.ts":["no cache directory"]}
rows={};t0=time.time()
for f in glob.glob(S+"/origins/*/segments/*.jsonl"):
    if time.time()-t0>70: print("limit");break
    for l in open(f,"rb"):
        if b"hlc" not in l: continue
        try:e=json.loads(l)
        except ValueError: continue
        if e.get("path") in want and e.get("sha256"): rows.setdefault(e["path"],set()).add((int(e["hlc"].split("-")[0]),f.split("/")[-3],e["sha256"],(e.get("base") or "-")[:8]))
for p,r in rows.items():
    print("##",p.replace(B,""))
    for ms,o,h,b in sorted(r):
        c=f"{S}/blobs/{h[:2]}/{h[2:]}";
        if not os.path.exists(c): c=f"{S}/blobs/{h[:2]}/{h}"
        try:t=open(c,encoding="utf8",errors="replace").read()
        except OSError: t=None
        print("  ",time.strftime("%d %b %H:%M",time.localtime(ms/1000)),o,h[:12],"base",b,"no blob" if t is None else [t.count(k) for k in want[p]])
