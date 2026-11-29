"""H214: proof copies of staged test files inside the ticket folder. usage (cwd = checkout): make-proof.py <out-list> <stage-dir>:<checkout-relative file>... ; each staged file is copied to proof/<n>/ (n = index) under its own name, every relative import resolves to the LIVE file unless it names another proof file of the same call, and `import.meta.dir` is replaced by the join of the proof directory with the relative path to the live directory, so the test reads its live siblings. Prints the proof files to run into <out-list>."""
import os,re,shutil,sys,time
ROOT=os.getcwd();T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"
OUT=os.path.join(ROOT,T,"🧰️scripts/H214/proof");shutil.rmtree(OUT,ignore_errors=True)
items=[a.split(":",1) for a in sys.argv[2:]];copies={}
for i,(stage,rel) in enumerate(items): copies[rel]=os.path.join(OUT,"0" if os.environ.get("H214_FLAT") else str(i),os.path.basename(rel))
spec=re.compile(r'''((?:from|import)\s*\(?\s*["'])(\.{1,2}/[^"']+)(["'])''')
def resolve(base,s):
    p=os.path.normpath(os.path.join(base,s.split("?")[0]))
    for c in [p]+[p+e for e in (".ts",".mjs",".mts",".js",".json")]+[os.path.join(p,"index"+e) for e in (".ts",".mjs")]:
        if os.path.isfile(c): return c
    return p
lines=[]
for stage,rel in items:
    dest=copies[rel];os.makedirs(os.path.dirname(dest),exist_ok=True)
    src=os.path.join(stage,"tree",rel);live_dir=os.path.dirname(os.path.join(ROOT,rel))
    def sub(m):
        t=resolve(live_dir,m.group(2));tr=os.path.relpath(t,ROOT);final=copies.get(tr,t)
        r=os.path.relpath(final,os.path.dirname(dest));return m.group(1)+(r if r.startswith(".") else "./"+r)+m.group(3)
    text=spec.sub(sub,open(src,encoding="utf8").read())
    text=text.replace("import.meta.dir",'require("node:path").join(import.meta.dir,%s)'%repr(os.path.relpath(live_dir,os.path.dirname(dest))).replace("'",'"'))
    text+="\n// proof build %s\n"%time.time()
    open(dest,"w",encoding="utf8").write(text);lines.append(os.path.relpath(dest,ROOT))
open(sys.argv[1],"w").write("\n".join(lines)+"\n")
