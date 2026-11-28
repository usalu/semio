import os,re,shutil,json,sys
ROOT="/Users/ueli/Documents/semio"
SP="/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad"
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"
OUT=os.path.join(ROOT,T,"🧰️scripts/H164/proof")
stages=[a if "/" in a else "H164/"+a for a in sys.argv[1:]]
staged={}
for st in stages:
    tree=f"{SP}/{st}"
    if os.path.isdir(tree+"/tree"):tree+="/tree"
    for d,_,fs in os.walk(tree):
        for f in fs:staged[os.path.relpath(os.path.join(d,f),tree)]=os.path.join(d,f)
shutil.rmtree(OUT,ignore_errors=True)
dest={r:os.path.join(OUT,f"f{i}",os.path.basename(r)) for i,r in enumerate(staged)}
rx=re.compile(r'''((?:from|import)\s*\(?\s*["']|new URL\(["'](?=[^"']*["']\s*,\s*import\.meta\.url))(\.{1,2}/[^"']+)(["'])''')
tests=[]
for r,src in staged.items():
    text=open(src,encoding="utf8").read();base=os.path.dirname(os.path.join(ROOT,r))
    text=text.replace('import.meta.dir',json.dumps(base))
    def sub(m):
        t=os.path.normpath(os.path.join(base,m.group(2)));tr=os.path.relpath(t,ROOT)
        return m.group(1)+(dest[tr] if tr in staged else t)+("/" if m.group(2).endswith("/") else "")+m.group(3)
    out=rx.sub(sub,text)
    lit=re.compile(r'''(["'])(\.{1,2}/[^"']+)\1(?=\s*(?:,\s*import\.meta\.url|:\s*["']\.{1,2}/))''')
    def sub2(m):
        t=os.path.normpath(os.path.join(base,m.group(2)));tr=os.path.relpath(t,ROOT)
        return m.group(1)+(dest[tr] if tr in staged else t)+("/" if m.group(2).endswith("/") else "")+m.group(1)
    out="\n".join(lit.sub(sub2,line) if "import.meta.url" in line else line for line in out.split("\n"))
    os.makedirs(os.path.dirname(dest[r]),exist_ok=True)
    open(dest[r],"w",encoding="utf8").write(out)
    if r.endswith(".ts") and "/🧪️tests/" in r and os.environ.get("PROOF_ONLY","") in r:tests.append(os.path.relpath(dest[r],ROOT))
print("\n".join(tests))
