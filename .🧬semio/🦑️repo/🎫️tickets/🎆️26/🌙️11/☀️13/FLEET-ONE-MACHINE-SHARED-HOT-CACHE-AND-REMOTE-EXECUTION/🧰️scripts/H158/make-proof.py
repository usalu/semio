"""H158: proof overlay of all staged files (every stage-* tree) inside the ticket; staged imports point at proof copies, other relative imports at the live files. Prints proof test files (checkout-relative) for stages given as args."""
import os,re,sys,shutil,glob
ROOT="/Users/ueli/Documents/semio"
SP="/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H158"
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"
OUT=os.path.join(ROOT,T,"🧰️scripts/H158/proof")
staged={}
for tree in sorted(glob.glob(SP+"/stage-*/tree"))+[SP.replace("H158","H145")+"/stage-2/tree"]:
    for dp,_,fs in os.walk(tree):
        for f in fs:
            p=os.path.join(dp,f); staged.setdefault(os.path.relpath(p,tree),p)
shutil.rmtree(OUT,ignore_errors=True)
where={rel:os.path.join(OUT,"s%d"%i,os.path.basename(rel)) for i,rel in enumerate(sorted(staged))}
spec=re.compile(r'''((?:from|import)\s*\(?\s*["'])(\.{1,2}/[^"']+)(["'])''')
for rel,dest in where.items():
    text=open(staged[rel],encoding="utf8").read(); base=os.path.dirname(os.path.join(ROOT,rel)); basel=base
    if rel.endswith((".ts",".mjs",".js")):
        def sub(m):
            if text[max(0,m.start()-7):m.start()]=="'await " : return m.group(0)
            if m.group(2)=="./leaf.ts": return m.group(0)
            if re.search("[À-ͯ]|u00e4|u00e9",m.group(2)): return m.group(0)
            t=os.path.normpath(os.path.join(base,m.group(2))); final=where.get(os.path.relpath(t,ROOT),t)
            r=os.path.relpath(final,os.path.dirname(dest)); return m.group(1)+(r if r.startswith(".") else "./"+r)+m.group(3)
        text=spec.sub(sub,text)
        if "nx.json" in where: text=text.replace('join(root, "nx.json")','"%s"'%where["nx.json"])
        text=text.replace("import.meta.dir",'"%s"'%basel).replace("import.meta.dirname",'"%s"'%basel)
        text=re.sub(r'new URL\((["\'][^"\']+["\']),\s*import\.meta\.url\)',lambda m:'new URL(%s,"file://%s/")'%(m.group(1),basel),text)
    os.makedirs(os.path.dirname(dest),exist_ok=True); open(dest,"w",encoding="utf8").write(text)
only=sys.argv[1:]
for rel,dest in where.items():
    if rel.endswith("🟦️.ts") and "🧪️tests" in rel and "/🪪️original/" not in rel and (not only or any(staged[rel].startswith(SP+"/stage-%s/"%o) for o in only)): print(os.path.relpath(dest,ROOT))
