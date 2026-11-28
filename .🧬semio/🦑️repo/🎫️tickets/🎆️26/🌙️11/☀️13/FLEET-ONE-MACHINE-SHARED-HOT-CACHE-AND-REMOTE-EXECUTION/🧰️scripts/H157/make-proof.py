"""H157: proof overlay of staged files (all stages given as args) inside the ticket; prints proof test files (checkout-relative)."""
import os,re,sys,shutil,json
ROOT="/Users/ueli/Documents/semio"
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"
OUT=os.path.join(ROOT,T,"🧰️scripts/H157/proof")
shutil.rmtree(OUT,ignore_errors=True)
files={}
extras=[a[8:] for a in sys.argv[1:] if a.startswith("--extra=")]
lives=[a[7:] for a in sys.argv[1:] if a.startswith("--live=")]
sys.argv=[a for a in sys.argv if not a.startswith("--extra=") and not a.startswith("--live=")]
for st in sys.argv[1:]:
    tree=os.path.join(st,"tree")
    for d,_,fs in os.walk(tree):
        for f in fs:
            p=os.path.join(d,f);rel=os.path.relpath(p,tree)
            if f.endswith((".ts",".json",".mjs")): files[rel]=p
LIB="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/"
for rel in extras:
    files[rel]=os.path.join(ROOT,rel)
for rel in lives:
    files[rel]=os.path.join(ROOT,rel)
verbatim=set(extras)
where={rel:(os.path.join(OUT,"L",rel[len(LIB):]) if rel.startswith(LIB) else os.path.join(OUT,"X"+str(i),os.path.basename(rel))) for i,rel in enumerate(sorted(files))}
spec=re.compile(r'''((?:from|import)\s*\(?\s*["'])(\.{1,2}/[^"']+)(["'])''')
for rel,dest in where.items():
    if rel in verbatim:
        os.makedirs(os.path.dirname(dest),exist_ok=True);shutil.copy(files[rel],dest)
        if dest.endswith("🟦️.ts"):
            text=open(dest,encoding="utf8").read()
            for old,new in [tuple(x.split("\t",1)) for x in os.environ.get("PROOF_SUBST_EXTRA","").split("\n") if "\t" in x]: text=text.replace(old,new)
            open(dest,"w",encoding="utf8").write(text)
        continue
    text=open(files[rel],encoding="utf8").read();base=os.path.dirname(os.path.join(ROOT,rel))
    def sub(m):
        target=os.path.normpath(os.path.join(base,m.group(2)));final=where.get(os.path.relpath(target,ROOT),target)
        r=os.path.relpath(final,os.path.dirname(dest));return m.group(1)+(r if r.startswith(".") else "./"+r)+m.group(3)
    text=spec.sub(sub,text);live=os.path.join(ROOT,rel)
    if rel.endswith(".ts"):
        text=text.replace("isMainModuleV1(import.meta.url","isMainModuleV1(@@IMU@@").replace("findWorkspaceRoot(import.meta.dir","findWorkspaceRoot(@@IMD@@").replace("or import.meta.dir,","or @@IMD2@@,").replace("import.meta.dirname",json.dumps(os.path.dirname(live),ensure_ascii=False)).replace("import.meta.dir",json.dumps(os.path.dirname(live),ensure_ascii=False)).replace("import.meta.url",json.dumps("file://"+live,ensure_ascii=False))
        for r2,d2 in where.items():
            if r2.endswith(".json") and "/🧫️fixtures/" in r2:
                tail=r2[r2.index("🧫️fixtures/"):]
                rel2=os.path.relpath(d2,os.path.dirname(live));text=re.sub(r"(?<![\w/.])(?<!from \")(?<!from ')(?<!import \")(?<!import ')(?:\.\./)+"+re.escape(tail),lambda m:rel2,text);text=re.sub(r"(?<![\w/.])🧪️tests/"+re.escape(tail),lambda m:os.path.relpath(d2,os.path.join(ROOT,LIB)),text)
    text=text.replace("@@IMU@@","import.meta.url").replace("@@IMD@@","import.meta.dir").replace("@@IMD2@@","import.meta.dir")
    for old,new in [tuple(a.split("\t",1)) for a in os.environ.get("PROOF_SUBST","").split("\n") if "\t" in a]:
        if old in text and rel.endswith("🟦️.ts"): text=text.replace(old,new)
    os.makedirs(os.path.dirname(dest),exist_ok=True);open(dest,"w",encoding="utf8").write(text)
    if "/🧪️tests/" in rel and rel.endswith("🟦️.ts"): print(os.path.relpath(dest,ROOT))
