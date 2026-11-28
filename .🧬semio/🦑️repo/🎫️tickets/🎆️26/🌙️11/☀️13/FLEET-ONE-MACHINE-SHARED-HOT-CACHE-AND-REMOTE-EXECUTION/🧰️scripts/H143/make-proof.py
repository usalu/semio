import os,re,shutil,json
ROOT="/Users/ueli/Documents/semio"
SP="/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H143"
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"
OUT=os.path.join(ROOT,T,"🧰️scripts/H143/proof")
B="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build"
SLICE=B+"/🏡️resident/🏗️composition/🌐️host/👷️slice-pool/🟨️.mjs"
# (group, relpath, source: stage-file or live)
items=[]
for st in ("stage-1","stage-2","stage-3"):
    tree=f"{SP}/{st}/tree"
    for d,_,fs in os.walk(tree):
        for f in fs: items.append((os.path.relpath(os.path.join(d,f),tree),os.path.join(d,f)))
staged={r:s for r,s in items}
extra={B+"/🏡️resident/🧪️tests/🧷️history/🟦️.ts":os.path.join(ROOT,B+"/🏡️resident/🧪️tests/🧷️history/🟦️.ts"),B+"/🏡️resident/🧪️tests/📨️protocol/🟦️.ts":os.path.join(ROOT,B+"/🏡️resident/🧪️tests/📨️protocol/🟦️.ts")}
allf={**extra,**staged}
shutil.rmtree(OUT,ignore_errors=True)
dest={r:os.path.join(OUT,f"f{i}",os.path.basename(r)) for i,r in enumerate(allf)}
rx=re.compile(r'''((?:from|import)\s*\(?\s*["']|new URL\(["'])(\.{1,2}/[^"']+)(["'])''')
list_out=[]
for r,src in allf.items():
    if r.endswith(".json") or r.endswith("🟨️.mjs") and r!=SLICE and False: pass
    text=open(src,encoding="utf8").read(); base=os.path.dirname(os.path.join(ROOT,r))
    if r.endswith("📨️protocol/🟦️.ts"):
        fx=B+"/🏡️resident/🧪️tests/🧫️fixtures/🔣️.json"
        text=text.replace('join(HERE,"🧫️fixtures/🔣️.json")',json.dumps(dest[fx]),1)
    if not r.endswith("📨️protocol/🟦️.ts"): text=text.replace('import.meta.dir',json.dumps(base))
    def sub(m):
        t=os.path.normpath(os.path.join(base,m.group(2))); tr=os.path.relpath(t,ROOT)
        final=dest.get(tr,t) if tr in staged else t
        return m.group(1)+final+m.group(3)
    os.makedirs(os.path.dirname(dest[r]),exist_ok=True)
    open(dest[r],"w",encoding="utf8").write(rx.sub(sub,text))
    if r.endswith(".ts") and "/🧪️tests/" in r and not r.endswith("fixtures/🔣️.json"): list_out.append(os.path.relpath(dest[r],ROOT))
open(os.path.join(ROOT,T,"wave-1127/🗑️generated/H143/proof-files.txt"),"w").write("\n".join(list_out)+"\n")
print("\n".join(list_out))
