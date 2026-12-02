import os,re,shutil,sys
root="/Users/ueli/Documents/semio"
st="/Users/ueli/semio-wave-sp/1201/H440/stage/tree"
ov="/Users/ueli/semio-wave-sp/1201/H440/ov"
F="🧰️framework/"
SW=F+"🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/"
HC=F+"🔨️modules/🏃️process/🏗️build/🌡️host-capacity/"
RB=F+"🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/"
roots=[RB+"🚧️limits/🧪️tests/🐞️probes/🟦️.ts",RB+"🏡️resident/🧪️tests/🔭️watch/🟦️.ts",SW+"🌿️git/🧪️tests/🟦️.ts",SW+"🔁️replica/🧪️tests/🛟️boot.ts",HC+"🛡️warden/🧪️tests/🟦️.ts",F+"🔨️modules/🏃️process/🏗️build/🧽️scratch-tree/🧪️tests/🟦️.ts",
 F+"🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧠️memory/🫧️release/🟨️.mjs",HC+"🎫️gate/🟦️.ts",F+"🔨️modules/🏃️process/🏗️build/🧽️scratch-tree/🟦️.ts",
 F+"🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🪜️priority/🟦️.ts"]
def where(rel):
    p=os.path.join(st,rel)
    return p if os.path.exists(p) else os.path.join(root,rel)
pat=re.compile(r'''(?:from\s*|import\s*\(\s*|import\s+)["']([^"']+)["']''')
seen=set();bare=set();stack=list(roots)
while stack:
    rel=stack.pop()
    if rel in seen:continue
    seen.add(rel);p=where(rel)
    if not os.path.exists(p):print("MISSING",rel);continue
    if not rel.endswith((".ts",".mjs",".mts",".js")):continue
    try:text=open(p,encoding="utf8").read()
    except Exception as e:print("ERR",rel,e);continue
    for m in pat.finditer(text):
        s=m.group(1)
        if s.startswith("."):stack.append(os.path.normpath(os.path.join(os.path.dirname(rel),s)))
        elif not s.startswith("node:"):bare.add(s)
if os.path.exists(ov):shutil.rmtree(ov)
os.makedirs(ov)
n=0
for rel in sorted(seen):
    src=where(rel)
    if os.path.isfile(src):
        dst=os.path.join(ov,rel);os.makedirs(os.path.dirname(dst),exist_ok=True);shutil.copy2(src,dst);n+=1
        if rel.endswith(".mjs"):
            d=src[:-4]+".d.mts"
            if os.path.isfile(d):shutil.copy2(d,os.path.join(ov,rel[:-4]+".d.mts"))
for d in [RB+"🚧️limits",RB+"🏡️resident",HC[:-1],F+"🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission",F+"🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache"]:
    shutil.copytree(os.path.join(root,d),os.path.join(ov,d),dirs_exist_ok=True,ignore=shutil.ignore_patterns("node_modules","*generated*"))
for rel in sorted(seen):
    if rel.endswith("/🟦️.ts") and "/🧪️tests/" in rel:
        d=os.path.dirname(rel)
        for base in (st,root):
            full=os.path.join(base,d)
            if os.path.isdir(full):shutil.copytree(full,os.path.join(ov,d),dirs_exist_ok=True,ignore=shutil.ignore_patterns("node_modules","*generated*"))
        sc=os.path.join(os.path.dirname(d),"🧬️schema")
        for base in (root,st):
            full=os.path.join(base,sc)
            if os.path.isdir(full):shutil.copytree(full,os.path.join(ov,sc),dirs_exist_ok=True)
for dp,dn,fn in os.walk(st):
    for f in fn:
        s=os.path.join(dp,f);rel=os.path.relpath(s,st);dst=os.path.join(ov,rel);os.makedirs(os.path.dirname(dst),exist_ok=True);shutil.copy2(s,dst);n+=1
for f in ["package.json","tsconfig.json"]:shutil.copy2(os.path.join(root,f),os.path.join(ov,f))
open(os.path.join(ov,"bunfig.toml"),"w").write('[test]\npathIgnorePatterns = ["**/generated/**"]\n')
for pkg in ["ajv","fast-deep-equal","json-schema-traverse","require-from-string","fast-uri","typescript","@types/bun","bun-types","@types/node","undici-types"]:
    s=os.path.join(root,"node_modules",pkg)
    if os.path.exists(s):
        d=os.path.join(ov,"node_modules",pkg);os.makedirs(os.path.dirname(d),exist_ok=True);shutil.copytree(s,d,symlinks=True)
print(n,"files; bare:",sorted(bare))
