"""H146 (from H141): proof overlay of stage-offload inside the ticket folder, so an idle fleet worker runs the staged worker, client, command and tests through the real runner. Every relative import of a proof member points at the proof copy when the target is a member, else at the live file. Usage: python3 make-proof-offload.py <stage-tree-dir>; prints the proof test files (checkout-relative)."""
import os,re,shutil,sys
ROOT="/Users/ueli/Documents/semio"
TREE=sys.argv[1]
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"
OUT=os.path.join(ROOT,T,"🧰️scripts/H146/proof-collect")
B="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/"
TF=B+"🔬️test-file/";CT=B+"🌐️remote-execution/🚀️offload/🔬️checkout-test/"
DR=B+"🌡️host-capacity/🧹️disk-recovery/"
STAGED={DR+"🟦️.ts":"dr/index.ts",DR+"🧪️tests/🌊️volume-floor/🟦️.ts":"dr/tests.ts"}
LIVE={}
where={**{k:os.path.join(OUT,v) for k,v in STAGED.items()},**{k:os.path.join(OUT,v) for k,v in LIVE.items()}}
shutil.rmtree(OUT,ignore_errors=True)
spec=re.compile(r'''((?:from|import)\s*\(?\s*["'])(\.{1,2}/[^"']+)(["'])''')
def rewrite(rel,dest,src):
    text=open(src,encoding="utf8").read();base=os.path.dirname(os.path.join(ROOT,rel))
    def sub(m):
        target=os.path.normpath(os.path.join(base,m.group(2)));final=where.get(os.path.relpath(target,ROOT),target)
        r=os.path.relpath(final,os.path.dirname(dest));return m.group(1)+(r if r.startswith(".") else "./"+r)+m.group(3)
    os.makedirs(os.path.dirname(dest),exist_ok=True);open(dest,"w",encoding="utf8").write(spec.sub(sub,text))
for rel,dest in where.items(): rewrite(rel,dest,os.path.join(TREE,rel) if rel in STAGED else os.path.join(ROOT,rel))
for f in ["dr/tests.ts"]: print(os.path.relpath(os.path.join(OUT,f),ROOT))
