"""H278: structure-preserving proof overlay (same idea as H273/make-mirror-proof.py): live modules and single files named in a spec are copied to <out>/<alias>/..., the staged files of the given stages (later stages override earlier ones) replace their live copies, every relative import of a copied script is pointed at the copy when it lands in a mirrored place and at the live file otherwise. Aliases keep the layout below `🔨️modules` (alias `m/<path below the repo modules>`), so a test that finds its siblings by walking up still finds them.
usage (cwd = checkout): python3 make-proof.py <out-dir-inside-checkout> <spec.json> <stage-dir>...   spec = {"aliases": [[alias, live-path-relative-to-the-checkout]...], "tests": [checkout-relative path of a staged or live file]}; prints the overlay test files (checkout relative)."""
import json,os,re,shutil,sys,time
ROOT=os.getcwd();out=os.path.abspath(sys.argv[1]);spec_file=sys.argv[2];stages=sys.argv[3:]
spec=json.load(open(spec_file,encoding="utf8"))
MODULES=[(a,m) for a,m in spec["aliases"]]
SKIP={"node_modules","target","🗑️generated",".cache","dist",".nx"}
SCRIPT=(".ts",".mjs",".mts",".tsx",".js")
staged={}
for s in stages:
    tree=os.path.join(s,"tree")
    for dp,_,fs in os.walk(tree):
        for f in fs: staged[os.path.relpath(os.path.join(dp,f),tree)]=os.path.join(dp,f)
shutil.rmtree(out,ignore_errors=True)
def mirrored(rel):
    for a,m in MODULES:
        if rel==m or rel.startswith(m+"/"): return a,rel[len(m)+1:] if rel!=m else ""
    return None
imp=re.compile(r'''((?:from|import)\s*\(?\s*["'])(\.{1,2}/[^"']+)(["'])''')
def resolve(base,specifier):
    path=os.path.normpath(os.path.join(base,specifier.split("?")[0]))
    for c in [path]+[path+e for e in (".ts",".mjs",".mts",".tsx",".js",".json")]+[os.path.join(path,"index"+e) for e in (".ts",".mjs")]:
        if os.path.isfile(c): return os.path.relpath(c,ROOT)
    return os.path.relpath(path,ROOT)
def place(rel):
    hit=mirrored(rel)
    if not hit: return os.path.join(ROOT,rel)
    return os.path.join(out,hit[0],hit[1]) if hit[1] else os.path.join(out,hit[0])
def relpath(target,dest):
    r=os.path.relpath(target,os.path.dirname(dest));return r if r.startswith(".") else "./"+r
files={}
for a,m in MODULES:
    live=os.path.join(ROOT,m)
    if os.path.isdir(live):
        for dp,dn,fs in os.walk(live):
            dn[:]=[d for d in dn if d not in SKIP]
            for f in fs: files[os.path.relpath(os.path.join(dp,f),ROOT)]=os.path.join(dp,f)
    elif os.path.isfile(live): files[m]=live
files.update({r:p for r,p in staged.items() if mirrored(r)})
longest=0
for rel,src in files.items():
    dest=place(rel);longest=max(longest,len(os.path.relpath(dest,ROOT)));os.makedirs(os.path.dirname(dest),exist_ok=True)
    if not rel.endswith(SCRIPT): shutil.copy(src,dest);continue
    text=open(src,encoding="utf8").read();base=os.path.dirname(os.path.join(ROOT,rel))
    open(dest,"w",encoding="utf8").write(imp.sub(lambda m:m.group(1)+relpath(place(resolve(base,m.group(2))),dest)+m.group(3),text))
if longest>256: sys.exit("path longer than 256 characters: %d"%longest)
for rel,old,new in spec.get("patches",[]):
    dest=place(rel);text=open(dest,encoding="utf8").read();assert old in text,(rel,old)
    ups="/".join([".."]*len(os.path.relpath(os.path.dirname(dest),ROOT).split(os.sep)))
    open(dest,"w",encoding="utf8").write(text.replace(old,new.replace("{ROOTUPS}",ups)))
tests=[]
for rel in spec["tests"]:
    dest=place(rel)
    with open(dest,"a",encoding="utf8") as handle: handle.write("\n// proof build %s: a result is never reused for another build of the siblings this file reads\n"%time.time())
    tests.append(os.path.relpath(dest,ROOT))
print("\n".join(tests))
sys.stderr.write("longest overlay path: %d characters\n"%longest)
