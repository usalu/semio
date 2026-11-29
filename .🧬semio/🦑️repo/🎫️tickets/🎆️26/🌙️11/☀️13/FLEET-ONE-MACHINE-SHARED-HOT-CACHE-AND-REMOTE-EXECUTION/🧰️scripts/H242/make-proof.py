"""H155: builds a proof overlay of ANY stage inside the ticket folder so idle fleet workers can run its test files (the replica carries the folder; workers see no scratchpad).
usage (cwd = checkout): python3 make-stage-proof.py <out-dir-inside-checkout> <stage-dir> [<stage-dir> ...]
Every staged file is copied to <out>/g<N>/<basename> (N per source folder, short paths), every relative import of a staged file is rewritten to the proof copy of a staged target or to a relative path to the live file, non-staged siblings of a staged test folder are copied (fixtures). Prints the checkout-relative proof test files on stdout."""
import os,re,shutil,sys
ROOT=os.getcwd()
if len(sys.argv)<3: sys.exit("usage: make-stage-proof.py <out> <stage-dir>...")
out=os.path.abspath(sys.argv[1]);stages=sys.argv[2:]
staged={}
for s in stages:
    tree=os.path.join(s,"tree")
    for dp,_,fs in os.walk(tree):
        for f in fs:
            staged[os.path.relpath(os.path.join(dp,f),tree)]=os.path.join(dp,f)
AUTHORED=set(staged)
SCRIPT=(".ts",".mjs",".mts",".tsx",".js")
spec=re.compile(r'''((?:from|import)\s*\(?\s*["'])(\.{1,2}/[^"']+)(["'])''')
def target(base,specifier):
    path=os.path.normpath(os.path.join(base,specifier.split("?")[0]))
    for c in [path]+[path+e for e in (".ts",".mjs",".mts",".tsx",".js",".json")]+[os.path.join(path,"index"+e) for e in (".ts",".mjs")]:
        if os.path.isfile(c): return os.path.relpath(c,ROOT)
    return os.path.relpath(path,ROOT)
folders=set()
for rel in staged:
    d=os.path.dirname(rel)
    for base in (d,os.path.dirname(d)):
        folders.add(base)
        full=os.path.join(ROOT,base)
        if os.path.isdir(full):
            for child in os.listdir(full):
                if os.path.isdir(os.path.join(full,child)) and "generated" not in child: folders.add(os.path.join(base,child))
live_scripts=[os.path.join(f,n) for f in sorted(folders) if os.path.isdir(os.path.join(ROOT,f)) for n in os.listdir(os.path.join(ROOT,f)) if n.endswith(SCRIPT) and os.path.isfile(os.path.join(ROOT,f,n))]
derived={}
grown=True
while grown:
    grown=False
    for rel in live_scripts:
        if rel in staged or rel in derived: continue
        src=os.path.join(ROOT,rel)
        try: text=open(src,encoding="utf8").read()
        except Exception: continue
        base=os.path.dirname(src)
        for m in spec.finditer(text):
            if target(base,m.group(2)) in staged or target(base,m.group(2)) in derived:
                derived[rel]=src;grown=True;break
for rel,src in derived.items(): staged[rel]=src
shutil.rmtree(out,ignore_errors=True)
groups={};where={}
for rel in sorted(staged):
    d=os.path.dirname(rel); groups.setdefault(d,len(groups)+1)
    where[rel]=os.path.join(out,"g%d"%groups[d],os.path.basename(rel))
def relpath(final,dest):
    r=os.path.relpath(final,os.path.dirname(dest));return r if r.startswith(".") else "./"+r
for rel,src in staged.items():
    dest=where[rel];os.makedirs(os.path.dirname(dest),exist_ok=True)
    if not rel.endswith((".ts",".mjs",".mts",".tsx",".js")):
        shutil.copy(src,dest);continue
    text=open(src,encoding="utf8").read();base=os.path.dirname(os.path.join(ROOT,rel))
    def sub(m):
        tr=target(base,m.group(2));target_path=os.path.join(ROOT,tr)
        return m.group(1)+relpath(where.get(tr,target_path),dest)+m.group(3)
    open(dest,"w",encoding="utf8").write(spec.sub(sub,text))
tests=[]
for rel,dest in where.items():
    if (rel in AUTHORED or (rel in derived and re.search(os.environ.get("ALSO","^$"),rel))) and "🧪️tests/" in rel and rel.endswith(("🟦️.ts",".test.ts")):
        live=os.path.dirname(os.path.join(ROOT,rel))
        for f in os.listdir(live):
            p=os.path.join(live,f);q=os.path.join(os.path.dirname(dest),f)
            if os.path.isfile(p) and not os.path.exists(q): shutil.copy(p,q)
        tests.append(os.path.relpath(dest,ROOT))
for dest in list(where.values()):
    if dest.endswith("farm-width/🟦️.ts") or os.path.basename(os.path.dirname(dest)).startswith("g") and open(dest,encoding="utf8").read(200000).count("🐍️.py")>0:
        text=open(dest,encoding="utf8").read();here=os.path.dirname(dest)
        schema=[w for r,w in where.items() if r.endswith("🪜️plan-stage/🧬️schema/🔣️.json")]
        if schema:
            live_footprint=os.path.join(ROOT,[r for r in [os.path.relpath(os.path.join(dp,"🔣️.json"),ROOT) for dp,_,fs in os.walk(os.path.join(ROOT,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧠️memory/🦶️footprint/🧬️schema")) if "🔣️.json" in fs]][0])
            text=text.replace('join(here,"..","..","🧬️schema","🔣️.json")',"join(here,%r)"%os.path.relpath(schema[0],here)).replace('join(here,"..","..","..","🦶️footprint","🧬️schema","🔣️.json")',"join(here,%r)"%os.path.relpath(live_footprint,here)).replace('join(here,"..","..","..","🪶️lean","🧬️schema","🔣️.json")',"join(here,%r)"%os.path.relpath(live_footprint.replace("🦶️footprint","🪶️lean"),here))
            open(dest,"w",encoding="utf8").write(text)
for rel in sorted(AUTHORED|set(derived)):
    dest=where[rel]
    if not (rel.endswith(".ts") and ("🧪️tests/" in rel or rel in derived)) or dest.endswith("farm-width/🟦️.ts") or "farm-width" in rel: continue
    text=open(dest,encoding="utf8").read()
    if "import.meta.url" not in text: continue
    liverel=os.path.relpath(os.path.dirname(os.path.join(ROOT,rel)),os.path.dirname(dest))
    nodes=[w for r,w in where.items() if r.endswith("project-nodes/🟨️.mjs")]
    if "cooperative-farm" in rel and nodes:
        base=os.path.dirname(os.path.join(ROOT,rel))
        text=text.replace('"../../📥️inference/📦️project-nodes/🟨️.mjs"',repr(os.path.relpath(nodes[0],base)).replace("'",'"'))
    text=text.replace("import.meta.url","new URL("+repr(liverel+"/"+os.path.basename(rel)).replace("'",'"')+",import.meta.url).href")
    open(dest,"w",encoding="utf8").write(text)
print("\n".join(sorted(tests)))
