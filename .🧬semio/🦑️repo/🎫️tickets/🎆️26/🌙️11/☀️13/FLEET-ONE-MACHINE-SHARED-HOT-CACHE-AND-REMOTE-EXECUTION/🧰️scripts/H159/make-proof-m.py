"""H159: mirror proof overlay. The mirror root `m` inside the ticket folder holds, for every checkout path of a case, real directories whose other entries are symlinks to the live ones; the staged files and the live test files being proved are real copies at their live relative location. Relative imports and relative file reads of the tests therefore resolve exactly as in the checkout, and a real file loads the real files next to it (staged ones) while symlinked live files load live code. Nothing is placed in the source tree. Prints the proof test files (checkout-relative)."""
import os,shutil,sys
ROOT="/Users/ueli/Documents/semio"
SP="/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/"
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"
M=os.path.join(ROOT,T,"🧰️scripts/H159/m")
L="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/"
B=L+"🏗️build/"
D=L+"🕸️dependencies/🧭️direction/"
SKIP={".git",".🧬semio",".cache"}
# (checkout-relative path, source: stage name under SP or "live")
CASES={
 "impl":[(B+"🧷️format-stamps/🧪️tests/🔁️implementation-edit/🟦️.ts","H144/stage-2")],
 "golay":[(L+"🔍️discovery/🐹️go-layout/🧪️tests/🟦️.ts","H144/stage-2")],
 "grel":[(B+"🕸️graph/🧪️tests/🕊️graph-release/🟦️.ts","H144/stage-2"),(B+"🕸️graph/🧪️tests/🕊️graph-release/🟨️.mjs","H144/stage-2")],
 "cons":[(D+"🏗️construction/🧪️tests/🟦️.ts","live"),(D+"🚀️bootstrap/🟨️.cjs","H144/stage-3"),(D+"🚀️bootstrap/🟦️.ts","live")],
 "bound":[(D+"🏗️construction/🧪️tests/🚫️resolved-boundary-classification/🟦️.ts","live"),(D+"🚀️bootstrap/🟨️.cjs","H144/stage-3"),(D+"🚀️bootstrap/🟦️.ts","live")],
 "nnt":[(L+"🧪️tests/✂️node-native-typescript/🟦️.ts","H159/stage-3")],
}
S1=SP+"H159/stage-1/tree/"
def tree_cases():
    rows=[]
    for base in [B+"🔬️test-file",B+"🌐️remote-execution/🚀️offload/🔬️checkout-test"]:
        for d,_,fs in os.walk(os.path.join(ROOT,base)):
            for f in fs: rows.append((os.path.relpath(os.path.join(d,f),ROOT),"live"))
    for d,_,fs in os.walk(S1):
        for f in fs: rows.append((os.path.relpath(os.path.join(d,f),S1),"H159/stage-1"))
    rows.append((B+"🌐️remote-execution/👷️worker/🟦️.ts","live"))
    merged={}
    for rel,src in rows: merged[rel]=src
    return list(merged.items())
CASES["tf"]=tree_cases()
TESTS={"tf":[B+"🔬️test-file/🧰️needs/🧪️tests/🟦️.ts",B+"🔬️test-file/🧪️tests/🌐️remote/🟦️.ts",B+"🌐️remote-execution/🚀️offload/🔬️checkout-test/🧪️tests/🟦️.ts",B+"🌐️remote-execution/🚀️offload/🔬️checkout-test/🧪️tests/🌐️scheduler/🟦️.ts"]}
PICK=sys.argv[1:] or list(CASES)
shutil.rmtree(M,ignore_errors=True)
real={}
for name in PICK:
    for rel,src in CASES[name]: real[rel]=os.path.join(ROOT,rel) if src=="live" else os.path.join(SP,src,"tree",rel)
def fill(rel_dir):
    live=os.path.join(ROOT,rel_dir) if rel_dir else ROOT;mir=os.path.join(M,rel_dir) if rel_dir else M
    os.makedirs(mir,exist_ok=True)
    keep={r[len(rel_dir)+1 if rel_dir else 0:].split("/")[0] for r in real if (r.startswith(rel_dir+"/") if rel_dir else True)}
    for entry in os.listdir(live):
        if not rel_dir and entry in SKIP: continue
        dest=os.path.join(mir,entry);child=(rel_dir+"/" if rel_dir else "")+entry
        if entry in keep and child not in real: fill(child)
        elif child in real: shutil.copy(real[child],dest)
        elif not os.path.lexists(dest): os.symlink(os.path.join(live,entry),dest)
fill("")
for name in PICK:
    for rel in TESTS.get(name,[CASES[name][0][0]] if CASES[name] else []): print(os.path.relpath(os.path.join(M,rel),ROOT))
