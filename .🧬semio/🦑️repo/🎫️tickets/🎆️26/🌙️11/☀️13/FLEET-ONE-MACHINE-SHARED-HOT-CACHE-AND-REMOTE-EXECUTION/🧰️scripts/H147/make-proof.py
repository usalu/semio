"""H147: proof overlay of staged files (all stages given as args) inside the ticket; prints proof test files (checkout-relative)."""
import os,re,sys,shutil,json
ROOT="/Users/ueli/Documents/semio"
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"
OUT=os.path.join(ROOT,T,"🧰️scripts/H147/proof")
shutil.rmtree(OUT,ignore_errors=True)
files={}
for st in sys.argv[1:]:
    tree=os.path.join(st,"tree")
    for d,_,fs in os.walk(tree):
        for f in fs:
            p=os.path.join(d,f);rel=os.path.relpath(p,tree)
            if f.endswith((".ts",".json",".mjs")): files[rel]=p
LIB="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/"
where={rel:(os.path.join(OUT,"L",rel[len(LIB):]) if rel.startswith(LIB) else os.path.join(OUT,"X"+str(i),os.path.basename(rel))) for i,rel in enumerate(sorted(files))}
spec=re.compile(r'''((?:from|import)\s*\(?\s*["'])(\.{1,2}/[^"']+)(["'])''')
for rel,dest in where.items():
    text=open(files[rel],encoding="utf8").read();base=os.path.dirname(os.path.join(ROOT,rel))
    def sub(m):
        target=os.path.normpath(os.path.join(base,m.group(2)));final=where.get(os.path.relpath(target,ROOT),target)
        r=os.path.relpath(final,os.path.dirname(dest));return m.group(1)+(r if r.startswith(".") else "./"+r)+m.group(3)
    text=spec.sub(sub,text);live=os.path.join(ROOT,rel)
    if rel.endswith(".ts"):
        text=text.replace("import.meta.dirname",json.dumps(os.path.dirname(live),ensure_ascii=False)).replace("import.meta.dir",json.dumps(os.path.dirname(live),ensure_ascii=False)).replace("import.meta.url",json.dumps("file://"+live,ensure_ascii=False))
        for r2,d2 in where.items():
            if r2.endswith(".json") and "/🧫️fixtures/" in r2:
                tail=r2[r2.index("🧫️fixtures/"):]
                rel2=os.path.relpath(d2,os.path.dirname(live));text=re.sub(r"(?:\.\./)+"+re.escape(tail),lambda m:rel2,text);text=re.sub(r"(?<![\w/.])🧪️tests/"+re.escape(tail),lambda m:d2,text)
    os.makedirs(os.path.dirname(dest),exist_ok=True);open(dest,"w",encoding="utf8").write(text)
    if "/🧪️tests/" in rel and rel.endswith("🟦️.ts"): print(os.path.relpath(dest,ROOT))
