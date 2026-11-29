"""H206: builds a proof overlay of one or more stages inside the ticket folder (proof/<group>/). Whole live directories are copied, the staged files override them, and every relative import of a copied file points at the proof copy when that file is copied too, else at the live file. usage: make-proof.py <out-list> <stage>... ; the test files to run are written to <out-list> (checkout-relative)."""
import os,re,sys,shutil,json
ROOT="/Users/ueli/Documents/semio"
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"
OUT=os.path.join(ROOT,T,"🧰️scripts/H206/proof")
R="🧰️framework/🛍️products/🦑️repo/🔨️modules/"
DIRS={"b":R+"🔩️native/🥾️bootstrap","t":R+"📚️library/🏗️build/🧰️tool-setup",
 "r":R+"📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready","d":R+"📚️library/🏗️build/🩺️doctor",
 "n":"🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/📈️grow",
 "k":"🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🍎️image/📈️grow",
 "u":R+"📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget"}
use=json.loads(os.environ.get("H206_GROUPS",'["b","t"]'))
TESTS=[x for x in os.environ.get("H206_TESTS","").split(",") if x]
out_list,stages=sys.argv[1],sys.argv[2:]
shutil.rmtree(OUT,ignore_errors=True)
where={}
def add(live_rel,src_abs):
    for g in use:
        d=DIRS[g]
        if live_rel==d or live_rel.startswith(d+"/"):
            where[live_rel]=(os.path.join(OUT,g,os.path.relpath(live_rel,d)),src_abs);return
for g in use:
    base=os.path.join(ROOT,DIRS[g])
    for dp,dn,fn in os.walk(base):
        dn[:]=[x for x in dn if x!="node_modules"]
        for f in fn:
            a=os.path.join(dp,f);add(os.path.relpath(a,ROOT),a)
for st in stages:
    tree=os.path.join(st,"tree")
    for dp,dn,fn in os.walk(tree):
        for f in fn:
            a=os.path.join(dp,f);add(os.path.relpath(a,tree),a)
spec=re.compile(r'''((?:from|import)\s*\(?\s*["'])(\.{1,2}/[^"']+)(["'])''')
def rel(to,frm):
    r=os.path.relpath(to,os.path.dirname(frm));return r if r.startswith(".") else "./"+r
for live_rel,(dest,src) in where.items():
    os.makedirs(os.path.dirname(dest),exist_ok=True)
    if not live_rel.endswith((".ts",".mjs",".mts",".js")):
        shutil.copyfile(src,dest);continue
    text=open(src,encoding="utf8").read();base=os.path.dirname(os.path.join(ROOT,live_rel))
    def sub(m):
        target=os.path.normpath(os.path.join(base,m.group(2)));tr=os.path.relpath(target,ROOT)
        if tr in where:final=where[tr][0]
        elif os.path.isdir(target) and tr in {os.path.dirname(k) for k in where}:final=os.path.join(OUT,[g for g in use if tr.startswith(DIRS[g])][0],os.path.relpath(tr,DIRS[[g for g in use if tr.startswith(DIRS[g])][0]]))
        else:final=target
        return m.group(1)+rel(final,dest)+m.group(3)
    open(dest,"w",encoding="utf8").write(spec.sub(sub,text))
SH="🧰️framework/🛍️products/🦑️repo/🔨️modules/🔩️native/🥾️bootstrap/"
for dest in [d for d,_ in where.values() if d.endswith("🧰️toolchain/🟦️.ts") or (d.endswith("🧪️tests/🟦️.ts") and "/t/" in d)]:
    text=open(dest,encoding="utf8").read()
    text=text.replace('join(here, "../../../../../../../..")','join(here, "'+os.path.relpath(ROOT,os.path.dirname(dest))+'")')
    for n in ("🐚️.sh","🔵️.ps1"):
        text=text.replace('join(root, "'+SH+n+'")','resolve(import.meta.dir,"../../'+n+'")')
    open(dest,"w",encoding="utf8").write(text)
for dest in [d for d,_ in where.values() if d.endswith("/r/🧪️tests/🟦️.ts")]:
    text=open(dest,encoding="utf8").read()
    old='join(import.meta.dir,"../../../../../../🔩️native/🥾️bootstrap/🧬️schema/🔣️.json")'
    assert text.count(old)==1
    open(dest,"w",encoding="utf8").write(text.replace(old,'join(workspaceRootV1,"'+SH+'🧬️schema/🔣️.json")'))
with open(out_list,"w") as f:
    for t in TESTS:
        g,r=t.split(":",1);f.write(os.path.relpath(os.path.join(OUT,g,r),ROOT)+"\n")
print(len(where),"files")
