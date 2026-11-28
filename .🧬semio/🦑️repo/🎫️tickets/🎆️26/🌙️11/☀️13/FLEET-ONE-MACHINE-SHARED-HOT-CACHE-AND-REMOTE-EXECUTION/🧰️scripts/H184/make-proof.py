"""H184: builds the proof mirror of the staged limits tree: live limits folder + staged files at their real relative paths under <out>/R, imports that leave the mirror point to the live file. usage (cwd = checkout): make-proof.py <out> <stage-dir>. Prints the test files."""
import os,re,shutil,sys
ROOT=os.getcwd();out=os.path.abspath(sys.argv[1]);stage=sys.argv[2]
B="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚧️limits"
mirror={}
for dp,dn,fs in os.walk(os.path.join(ROOT,B)):
    for f in fs: mirror[os.path.relpath(os.path.join(dp,f),ROOT)]=os.path.join(dp,f)
tree=os.path.join(stage,"tree")
for dp,_,fs in os.walk(tree):
    for f in fs:
        rel=os.path.relpath(os.path.join(dp,f),tree)
        if rel.startswith(B) or "✨️derive/" in rel: mirror[rel]=os.path.join(dp,f)
spec=re.compile(r'''((?:from|import)\s*\(?\s*["'])(\.{1,2}/[^"']+)(["'])''')
def live(base,s):
    p=os.path.normpath(os.path.join(base,s.split("?")[0]))
    for c in [p]+[p+e for e in (".ts",".mjs",".mts",".json")]+[os.path.join(p,"index"+e) for e in (".ts",".mjs")]:
        if os.path.isfile(c): return c
    return p
shutil.rmtree(out,ignore_errors=True)
tests=[]
for rel,src in mirror.items():
    short=("🧰️framework/L/"+rel[len(B)+1:]) if rel.startswith(B+"/") else rel;dest=os.path.join(out,"R",short);os.makedirs(os.path.dirname(dest),exist_ok=True)
    if not rel.endswith((".ts",".mjs")): shutil.copy(src,dest);continue
    text=open(src,encoding="utf8").read();base=os.path.dirname(os.path.join(ROOT,rel))
    def sub(m):
        t=live(base,m.group(2));r=os.path.relpath(t,ROOT)
        return m.group(1)+(m.group(2) if r in mirror or r.startswith(B) else t)+m.group(3)
    open(dest,"w",encoding="utf8").write(spec.sub(sub,text))
    if "/🧪️tests/" in rel and rel.endswith("🟦️.ts") and rel.startswith(B): tests.append(os.path.relpath(dest,ROOT))
print("\n".join(sorted(tests)))
