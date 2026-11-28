"""H166: proof overlay of staged files (all stages given as args) inside the ticket; prints proof test files (checkout-relative)."""
import os,re,sys,shutil,json
ROOT="/Users/ueli/Documents/semio"
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"
OUT=os.path.join(ROOT,T,"🧰️scripts/H166/proof")
shutil.rmtree(OUT,ignore_errors=True)
files={}
rust={}
extras=[a[8:] for a in sys.argv[1:] if a.startswith("--extra=")]
lives=[a[7:] for a in sys.argv[1:] if a.startswith("--live=")]
sys.argv=[a for a in sys.argv if not a.startswith("--extra=") and not a.startswith("--live=")]
for st in sys.argv[1:]:
    tree=os.path.join(st,"tree")
    for d,_,fs in os.walk(tree):
        for f in fs:
            p=os.path.join(d,f);rel=os.path.relpath(p,tree)
            if f.endswith((".ts",".json",".mjs")): files[rel]=p
            elif f.endswith(".rs"): rust[rel]=p
LIB="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/"
for rel in extras:
    files[rel]=os.path.join(ROOT,rel)
for rel in lives:
    files[rel]=os.path.join(ROOT,rel)
verbatim=set(extras)
mapped={}
for rel,src in rust.items():
    dest=os.path.join(OUT,"R",rel);os.makedirs(os.path.dirname(dest),exist_ok=True);shutil.copy(src,dest);mapped[os.path.join(ROOT,rel)]=dest
for rel in [x for x in os.environ.get("PROOF_MAP_EXTRA","").split("\n") if x]:
    for st in sys.argv[1:][::-1]:
        src=os.path.join(st,"tree",rel)
        if os.path.exists(src):
            dest=os.path.join(OUT,"R",rel);os.makedirs(os.path.dirname(dest),exist_ok=True);shutil.copy(src,dest);mapped[os.path.join(ROOT,rel)]=dest;break
overlay=[x for x in os.environ.get("PROOF_FS_OVERLAY","").split("\n") if x]
fsimp=re.compile(r'import \{([^}]*)\} from "node:fs";')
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
    for row in [x.split("\t") for x in os.environ.get("PROOF_PRE","").split("\n") if "\t" in x]:
        if row[0] in text and rel.endswith("🟦️.ts") and (row[2] if len(row)>2 else "") in rel: text=text.replace(row[0],row[1])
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
    for row in [a.split("\t") for a in os.environ.get("PROOF_SUBST","").split("\n") if "\t" in a]:
        old,new=row[0],row[1];scope=row[2] if len(row)>2 else ""
        if old in text and rel.endswith("🟦️.ts") and scope in rel: text=text.replace(old,new)
    m=fsimp.search(text)
    if m and rel.endswith("🟦️.ts") and any(o in rel for o in overlay) and "readFileSync" in m.group(1):
        names=[n.strip() for n in m.group(1).split(",")]
        rest=[n for n in names if n not in("readFileSync","existsSync")]
        pre=("import { "+", ".join(rest)+" } from \"node:fs\";\n" if rest else "")+"import * as __fs from \"node:fs\";\nconst __M: Record<string, string> = "+json.dumps(mapped,ensure_ascii=False)+";\nconst __m = (p: unknown) => __M[String(p)] ?? p;\nconst readFileSync = ((p: unknown, ...a: unknown[]) => (__fs.readFileSync as (...x: unknown[]) => unknown)(__m(p), ...a)) as typeof __fs.readFileSync;\n"+("const existsSync = ((p: unknown) => __fs.existsSync(__m(p) as string)) as typeof __fs.existsSync;\n" if "existsSync" in names else "")
        text=text[:m.start()]+pre+text[m.end():]
    os.makedirs(os.path.dirname(dest),exist_ok=True);open(dest,"w",encoding="utf8").write(text)
    if "/🧪️tests/" in rel and rel.endswith("🟦️.ts"): print(os.path.relpath(dest,ROOT))
