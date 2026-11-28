"""H156: builds (only real import statements are rewritten, never the text of a fixture that a test writes)  a proof overlay of the resident member inside the ticket folder: the live non-test files and tests of `🏡️resident` copied, the staged files laid over them, every relative import that leaves the member rewritten to the live file, so an idle fleet worker (which sees only the replica) runs the staged code through the real runner. usage: make-proof.py <stage-tree> <out>; prints the test files (checkout-relative) named in TESTS env (comma separated member-relative paths) or all staged test files."""
import os,re,sys,shutil
ROOT="/Users/ueli/Documents/semio"
B="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build"
RES=B+"/🏡️resident"
ST,OUT=sys.argv[1],sys.argv[2]
spec=re.compile(r'''((?:^[ \t]*(?:import|export)\b[^\n"'`]*?\bfrom\s*|^[ \t]*\}\s*from\s*|^[ \t]*import\s*|(?<![\w$.`"'])import\s*\(\s*)["'])(\.{1,2}/[^"']+)(["'])''',re.M)
shutil.rmtree(OUT,ignore_errors=True)
files={}
for base,_,names in os.walk(os.path.join(ROOT,RES)):
    for n in names:
        p=os.path.join(base,n); files[os.path.relpath(p,ROOT)]=p
staged={}
for base,_,names in os.walk(ST):
    for n in names:
        p=os.path.join(base,n); staged[os.path.relpath(p,ST)]=p
for rel,p in staged.items():
    if rel.startswith(RES+"/"): files[rel]=p
def dest(rel): return os.path.join(OUT,os.path.relpath(rel,RES))
def inside(rel): return rel.startswith(RES+"/")
def has(rel): return rel in files or os.path.exists(os.path.join(ROOT,rel))
for rel,src in files.items():
    d=dest(rel); os.makedirs(os.path.dirname(d),exist_ok=True)
    if not re.search(r"\.(mjs|ts|mts|js)$",rel): shutil.copy(src,d); continue
    text=open(src,encoding="utf8").read(); here=os.path.dirname(os.path.join(ROOT,rel))
    def sub(m):
        target=os.path.normpath(os.path.join(here,m.group(2))); tr=os.path.relpath(target,ROOT)
        final=dest(tr) if inside(tr) and tr in files else target
        r=os.path.relpath(final,os.path.dirname(d))
        return m.group(1)+(r if r.startswith(".") else "./"+r)+m.group(3)
    open(d,"w",encoding="utf8").write(spec.sub(sub,text))
want=[x for x in os.environ.get("TESTS","").split(",") if x]
for rel in sorted(staged):
    if inside(rel) and rel.endswith(".ts") and "/🧪️tests/" in rel and (not want or os.path.relpath(rel,RES) in want):
        print(os.path.relpath(dest(rel),ROOT))

bench=os.path.join(os.path.dirname(os.path.abspath(__file__)),"bench.ts")
if os.path.exists(bench) and os.environ.get("BENCH"):
    d=os.path.join(OUT,"🧪️tests/⚙️operation/🔥️warm/🧮️bench.ts"); shutil.copy(bench,d); print(os.path.relpath(d,ROOT))

diag=os.path.join(os.path.dirname(os.path.abspath(__file__)),"diag.ts")
if os.path.exists(diag) and os.environ.get("BENCH"):
    d=os.path.join(OUT,"🧪️tests/⚙️operation/🔥️warm/🩻️diag.ts"); shutil.copy(diag,d); print(os.path.relpath(d,ROOT))

d2=os.path.join(os.path.dirname(os.path.abspath(__file__)),"diag2.ts")
if os.path.exists(d2) and os.environ.get("BENCH"):
    d=os.path.join(OUT,"🧪️tests/⚙️operation/🔥️warm/🩻️diag2.ts"); shutil.copy(d2,d); print(os.path.relpath(d,ROOT))
