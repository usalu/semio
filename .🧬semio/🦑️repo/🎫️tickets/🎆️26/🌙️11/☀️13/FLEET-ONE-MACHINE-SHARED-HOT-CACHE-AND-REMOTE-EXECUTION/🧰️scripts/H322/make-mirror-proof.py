"""H220 (from H192): structure-preserving proof overlay of staged modules inside the ticket folder, so idle fleet workers can run their test files with every sibling file the tests read (Python oracles, fixtures, schemas, the sidecar child file) at its real relative place. H186's overlay flattened folders and lost them.
usage (cwd = checkout): python3 make-mirror-proof.py <out-dir-inside-checkout> <stage-dir>... ; prints the proof test files (checkout-relative) on stdout.
Every module that a stage touches is copied whole (live files) to <out>/<alias>/ and the staged files replace their live copies. Every relative import of a copied script that resolves, from the file's LIVE place, into another mirrored module points at that module's copy; every other relative import points at the live file. A test that walks up to find the repository .gitignore finds the live one, because the overlay lies inside the checkout."""
import json,os,re,shutil,sys,time
ROOT=os.getcwd();out=os.path.abspath(sys.argv[1]);stages=sys.argv[2:]
B="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/"
MODULES=[("rc",B+"🦀️rust-change"),("cg",B+"🌐️remote-execution/🚀️offload/🔬️checkout-test"),("nd",B+"🌐️remote-execution/🌡️load/🧮️need"),("na",B+"🌐️remote-execution/🧪️tests/🧮️need-admission"),("np",B+"🌐️remote-execution/🧪️tests/🧮️need-placement"),("ld",B+"🚉️land"),("cu","🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🛠️preparation")]
SKIP={"node_modules","target","🗑️generated",".cache","dist",".nx"}
SCRIPT=(".ts",".mjs",".mts",".tsx",".js")
staged={}
for s in stages:
    tree=os.path.join(s,"tree")
    for dp,_,fs in os.walk(tree):
        for f in fs: staged[os.path.relpath(os.path.join(dp,f),tree)]=os.path.join(dp,f)
used=[(a,m) for a,m in MODULES if any(r.startswith(m+"/") for r in staged)]
shutil.rmtree(out,ignore_errors=True)
def mirrored(rel):
    for a,m in used:
        if rel==m or rel.startswith(m+"/"): return a,rel[len(m)+1:]
    return None
spec=re.compile(r'''((?:from|import)\s*\(?\s*["'])(\.{1,2}/[^"']+)(["'])''')
def resolve(base,specifier):
    path=os.path.normpath(os.path.join(base,specifier.split("?")[0]))
    for c in [path]+[path+e for e in (".ts",".mjs",".mts",".tsx",".js",".json")]+[os.path.join(path,"index"+e) for e in (".ts",".mjs")]:
        if os.path.isfile(c): return os.path.relpath(c,ROOT)
    return os.path.relpath(path,ROOT)
def place(rel):
    hit=mirrored(rel)
    return os.path.join(out,hit[0],hit[1]) if hit else os.path.join(ROOT,rel)
def relpath(target,dest):
    r=os.path.relpath(target,os.path.dirname(dest));return r if r.startswith(".") else "./"+r
files={}
for a,m in used:
    live=os.path.join(ROOT,m)
    if os.path.isdir(live):
        for dp,dn,fs in os.walk(live):
            dn[:]=[d for d in dn if d not in SKIP]
            for f in fs: files[os.path.relpath(os.path.join(dp,f),ROOT)]=os.path.join(dp,f)
files.update({r:p for r,p in staged.items() if mirrored(r)})
longest=0
for rel,src in files.items():
    dest=place(rel);longest=max(longest,len(os.path.relpath(dest,ROOT)));os.makedirs(os.path.dirname(dest),exist_ok=True)
    if rel.endswith(".py"):
        live_dir=rel.split("/")[:-1];over_dir=os.path.relpath(dest,ROOT).split(os.sep)[:-1]
        def climb(m):
            land=live_dir[:len(live_dir)-int(m.group(1))]
            return '[".."]*%d),%s'%(len(over_dir),",".join(json.dumps(part,ensure_ascii=False) for part in land)) if land else '[".."]*%d)'%len(over_dir)
        text=open(src,encoding="utf8").read()
        open(dest,"w",encoding="utf8").write(re.sub(r'\["\.\."\]\*(\d+)\)',climb,text));continue
    if not rel.endswith(SCRIPT): shutil.copy(src,dest);continue
    text=open(src,encoding="utf8").read();base=os.path.dirname(os.path.join(ROOT,rel))
    open(dest,"w",encoding="utf8").write(spec.sub(lambda m:m.group(1)+relpath(place(resolve(base,m.group(2))),dest)+m.group(3),text))
if longest>256: sys.exit("path longer than 256 characters: %d"%longest)
tests=[];staged_dirs={os.path.dirname(r) for r in staged}
for rel in files:
    name=os.path.basename(rel);home=os.path.dirname(os.path.dirname(rel))
    if rel.endswith("🧪️tests/🧮️need-admission/🟦️.ts") or rel.endswith("🧪️tests/🧮️need-placement/🟦️.ts") or rel.endswith("🧪️tests/🧭️ownership/🟦️.ts") or rel.endswith("🧪️tests/🟦️.ts") and (rel in staged or home in staged_dirs) or "🧪️tests/" in rel and name in ("🟦️.ts","🛡️resilience.ts") and rel in staged:
        tests.append(os.path.relpath(place(rel),ROOT))
        with open(place(rel),"a",encoding="utf8") as handle: handle.write("\n// proof build %s: a result is never reused for another build of the siblings this file reads\n"%time.time())
print("\n".join(sorted(tests)))
sys.stderr.write("longest overlay path: %d characters\n"%longest)
