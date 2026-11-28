"""H159: proof overlay of H144's staged files (stage-2 tests, stage-3 loader) beside copies of their live test directories, in the ticket folder (never in the source tree). Each case gets proof/<name>/ with the (staged or live) test as t.ts, the other files of its live directory copied, staged files replacing live ones, and relative imports rewritten to the proof copy when one exists else to the live file. Prints the proof test files (checkout-relative)."""
import os,re,shutil,sys
ROOT="/Users/ueli/Documents/semio"
SP="/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H144/"
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"
OUT=os.path.join(ROOT,T,"🧰️scripts/H159/proof2")
L="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/"
B=L+"🏗️build/"
D=L+"🕸️dependencies/🧭️direction/"
CASES={
 "impl":(B+"🧷️format-stamps/🧪️tests/🔁️implementation-edit/🟦️.ts","stage-2",[]),
 "golay":(L+"🔍️discovery/🐹️go-layout/🧪️tests/🟦️.ts","stage-2",[]),
 "grel":(B+"🕸️graph/🧪️tests/🕊️graph-release/🟦️.ts","stage-2",[]),
 "genp":(B+"🕸️graph/🧪️tests/🕰️generation-protocol/🟦️.ts","live",[(B+"🕸️graph/🧪️tests/🕰️generation-protocol/🔣️.json","stage-2")]),
 "cons":(D+"🏗️construction/🧪️tests/🟦️.ts","live",[(D+"🚀️bootstrap/🟨️.cjs","stage-3"),(D+"🚀️bootstrap/🟦️.ts","live")]),
 "nnt":(L+"🧪️tests/✂️node-native-typescript/🟦️.ts","H159:stage-3",[]),
 "bound":(D+"🏗️construction/🧪️tests/🚫️resolved-boundary-classification/🟦️.ts","live",[(D+"🚀️bootstrap/🟨️.cjs","stage-3"),(D+"🚀️bootstrap/🟦️.ts","live")]),
}
spec=re.compile(r'''((?:from|import)\s*\(?\s*["'])(\.{1,2}/[^"']+)(["'])''')
shutil.rmtree(OUT,ignore_errors=True)
def src(rel,stage): return os.path.join(SP.replace("H144/","")+("H159/" if stage.startswith("H159:") else "H144/"),stage.split(":")[-1],"tree",rel) if stage!="live" else os.path.join(ROOT,rel)
for name,(rel,stage,extras) in CASES.items():
    base=os.path.join(OUT,name);where={}
    live_dir=os.path.dirname(os.path.join(ROOT,rel))
    for entry in os.listdir(live_dir):
        full=os.path.join(live_dir,entry)
        if entry==os.path.basename(rel): where[full]=os.path.join(base,"t.ts")
        elif os.path.isfile(full): where[full]=os.path.join(base,entry)
        elif os.path.isdir(full): where[full]=os.path.join(base,entry)
    members={}
    for erel,estage in [(rel,stage)]+extras:
        full=os.path.join(ROOT,erel)
        if full not in where: where[full]=os.path.join(base,"x"+str(len(where))+os.path.splitext(erel)[1])
        members[full]=src(erel,estage)
    for full,dest in where.items():
        source=members.get(full,full)
        if os.path.isdir(source):
            shutil.copytree(source,dest,dirs_exist_ok=True);continue
        os.makedirs(os.path.dirname(dest),exist_ok=True)
        if dest.endswith((".ts",".mjs",".cjs")):
            text=open(source,encoding="utf8").read();bd=os.path.dirname(full)
            def sub(m):
                t=os.path.normpath(os.path.join(bd,m.group(2)));final=where.get(t,t);r=os.path.relpath(final,os.path.dirname(dest))
                return m.group(1)+(r if r.startswith(".") else "./"+r)+m.group(3)
            open(dest,"w",encoding="utf8").write(spec.sub(sub,text))
        else: shutil.copy(source,dest)
    print(os.path.relpath(os.path.join(base,"t.ts"),ROOT))
