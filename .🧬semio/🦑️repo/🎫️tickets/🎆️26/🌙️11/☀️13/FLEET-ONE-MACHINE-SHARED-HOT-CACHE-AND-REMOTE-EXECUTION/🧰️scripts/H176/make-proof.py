"""H176: builds the proof overlay of the stage inside the ticket folder: the live test-file directory, overlaid by the staged H172/s1 files (declared needs) and by this stage, so an idle fleet worker can run it through the real runner. Imports that leave the directory point at the live files; imports inside stay inside. Prints the test files (checkout-relative)."""
import os,re,sys,shutil
ROOT="/Users/ueli/Documents/semio"
SP="/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad"
L="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file"
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"
OUT=os.path.join(ROOT,T,"🧰️scripts/H176/proof/tf")
LAYERS=[os.path.join(ROOT,L),os.path.join(SP,"H172/s1/tree",L),os.path.join(SP,"H176",sys.argv[1] if len(sys.argv)>1 else "stage-1","tree",L)]
files={}
for layer in LAYERS:
    for d,ds,fs in os.walk(layer):
        ds[:]=[x for x in ds if x!="node_modules"]
        for f in fs:
            if f.endswith((".ts",".json",".py",".mjs")):files[os.path.relpath(os.path.join(d,f),layer)]=os.path.join(d,f)
shutil.rmtree(os.path.dirname(OUT),ignore_errors=True)
spec=re.compile(r'''((?:from|import)\s*\(?\s*["'])(\.{1,2}/[^"']+)(["'])''')
live=os.path.join(ROOT,L)
for rel,src in sorted(files.items()):
    dest=os.path.join(OUT,rel);os.makedirs(os.path.dirname(dest),exist_ok=True)
    if not rel.endswith((".ts",".mjs")):shutil.copy(src,dest);continue
    text=open(src,encoding="utf8").read()
    def sub(m):
        target=os.path.normpath(os.path.join(live,os.path.dirname(rel),m.group(2)))
        if target==live or target.startswith(live+os.sep):return m.group(0)
        r=os.path.relpath(target,os.path.dirname(dest))
        return m.group(1)+(r if r.startswith(".") else "./"+r)+m.group(3)
    open(dest,"w",encoding="utf8").write(spec.sub(sub,text))
for rel in sys.argv[2:]:print(os.path.relpath(os.path.join(OUT,rel),ROOT))
