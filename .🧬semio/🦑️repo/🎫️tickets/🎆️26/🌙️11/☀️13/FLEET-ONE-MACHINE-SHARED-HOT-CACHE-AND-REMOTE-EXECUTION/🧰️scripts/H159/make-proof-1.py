"""H159 (from H146/H141): proof overlay of stage-1 (needs capability on top of H146 stage-offload) inside the ticket folder. Every relative import of a proof member points at the proof copy, every other relative import at the live file. Prints the proof test files (checkout-relative)."""
import os,re,shutil,sys
ROOT="/Users/ueli/Documents/semio"
TREE="/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H159/stage-1/tree"
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"
OUT=os.path.join(ROOT,T,"🧰️scripts/H159/proof")
B="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/"
TF=B+"🔬️test-file/";CT=B+"🌐️remote-execution/🚀️offload/🔬️checkout-test/"
STAGED={TF+"🔣️.json":"tf/policy.json",TF+"🧬️schema/🔣️.json":"tf/schema.json",TF+"🟦️.ts":"tf/main.ts",TF+"⌨️command/🟦️.ts":"tf/command.ts",TF+"🏃️run/🟦️.ts":"tf/run.ts",TF+"🌐️remote/🟦️.ts":"tf/remote.ts",TF+"📖️texts/🔣️.json":"tf/texts.json",
 TF+"🧰️needs/🟦️.ts":"tf/needs.ts",TF+"🧰️needs/🧪️tests/🟦️.ts":"tf/needs-tests.ts",TF+"🧪️tests/🌐️remote/🟦️.ts":"tf/remote-tests.ts",
 B+"🌐️remote-execution/👷️worker/🟦️.ts":"re/worker.ts",
 CT+"🧬️schema/🔣️.json":"ct/schema.json",CT+"📐️policy/🟦️.ts":"ct/policy.ts",CT+"👷️worker/🟦️.ts":"ct/worker.ts",CT+"🔌️client/🟦️.ts":"ct/client.ts",CT+"🧪️tests/🟦️.ts":"ct/tests.ts",CT+"🧪️tests/🌐️scheduler/🟦️.ts":"ct/scheduler.ts"}
LIVE={TF+"📖️texts/🟦️.ts":"tf/texts.ts",TF+"🧪️vitest/🟦️.ts":"tf/vitest.ts",CT+"🧪️tests/🔣️.json":"ct/tests.json",CT+"🧪️tests/🐍️.py":"ct/🐍️.py"}
where={k:os.path.join(OUT,v) for k,v in {**STAGED,**LIVE}.items()}
shutil.rmtree(OUT,ignore_errors=True)
spec=re.compile(r'''((?:from|import)\s*\(?\s*["'])(\.{1,2}/[^"']+)(["'])''')
def rewrite(rel,dest,src):
    text=open(src,encoding="utf8").read();base=os.path.dirname(os.path.join(ROOT,rel))
    def sub(m):
        target=os.path.normpath(os.path.join(base,m.group(2)));final=where.get(os.path.relpath(target,ROOT),target)
        r=os.path.relpath(final,os.path.dirname(dest));return m.group(1)+(r if r.startswith(".") else "./"+r)+m.group(3)
    os.makedirs(os.path.dirname(dest),exist_ok=True);open(dest,"w",encoding="utf8").write(spec.sub(sub,text))
for rel,dest in where.items(): rewrite(rel,dest,os.path.join(TREE,rel) if rel in STAGED else os.path.join(ROOT,rel))
for f in ["tf/needs-tests.ts","tf/remote-tests.ts","ct/tests.ts","ct/scheduler.ts"]: print(os.path.relpath(os.path.join(OUT,f),ROOT))
