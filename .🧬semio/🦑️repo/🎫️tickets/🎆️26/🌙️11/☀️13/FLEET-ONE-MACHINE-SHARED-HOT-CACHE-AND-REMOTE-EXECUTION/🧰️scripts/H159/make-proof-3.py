"""H159: proof overlay of stage-2 (doctor probes, shared support, image growth test) inside the ticket folder; relative imports of members point at the proof copies, every other one at the live file. Prints the proof test files."""
import os,re,shutil
ROOT="/Users/ueli/Documents/semio"
TREE="/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H159/stage-2/tree"
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"
OUT=os.path.join(ROOT,T,"🧰️scripts/H159/proof3")
D="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🩺️doctor/🧪️tests/"
STAGED={D+"🔎️probes/🟦️.ts":"probes.ts",D+"🧰️support/🟦️.ts":"support.ts",D+"💽️storage-grow-image/🟦️.ts":"grow.ts"}
where={k:os.path.join(OUT,v) for k,v in STAGED.items()}
shutil.rmtree(OUT,ignore_errors=True);os.makedirs(OUT)
spec=re.compile(r'''((?:from|import)\s*\(?\s*["'])(\.{1,2}/[^"']+)(["'])''')
for rel,dest in where.items():
    text=open(os.path.join(TREE,rel),encoding="utf8").read();base=os.path.dirname(os.path.join(ROOT,rel))
    def sub(m):
        t=os.path.normpath(os.path.join(base,m.group(2)));final=where.get(os.path.relpath(t,ROOT),t);r=os.path.relpath(final,os.path.dirname(dest))
        return m.group(1)+(r if r.startswith(".") else "./"+r)+m.group(3)
    open(dest,"w",encoding="utf8").write(spec.sub(sub,text))
for f in ["probes.ts","grow.ts"]: print(os.path.relpath(os.path.join(OUT,f),ROOT))
