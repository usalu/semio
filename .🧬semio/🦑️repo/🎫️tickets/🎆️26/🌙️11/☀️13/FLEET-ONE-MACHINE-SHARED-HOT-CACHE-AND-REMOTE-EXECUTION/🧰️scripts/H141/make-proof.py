"""H141: builds a proof overlay of the staged files inside the ticket folder so an idle fleet worker can run them through the real runner (the worker sees only the replica, not the scratchpad stage). Imports of staged files point at the proof copies, every other relative import is rewritten to a relative path from the proof location to the live file. Output: proof/<name>/ and a list of test files (checkout-relative) on stdout."""
import os,re,sys,shutil
ROOT="/Users/ueli/Documents/semio"
ST="/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H141/stage/tree"
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"
OUT=os.path.join(ROOT,T,"🧰️scripts/H141/proof")
B="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build"
GROUPS={
 "fp":{B+"/🧠️memory/🦶️footprint/🟨️.mjs":"🟨️.mjs",B+"/🧠️memory/🦶️footprint/🧬️schema/🔣️.json":"🧬️schema/🔣️.json"},
 "mem":{B+"/🧠️memory/🟨️.mjs":"🟨️.mjs"},
 "run":{B+"/🕸️graph/📥️inference/📦️project-nodes/🔁️owner-run/🟨️.mjs":"🟨️.mjs",B+"/🕸️graph/📥️inference/📦️project-nodes/🔁️owner-run/🧬️schema/🔣️.json":"🧬️schema/🔣️.json"},
 "live":{B+"/🧠️memory/🦶️footprint/🧪️tests/🫀️live/🟦️.ts":"🟦️.ts",B+"/🧠️memory/🦶️footprint/🧪️tests/🫀️live/🔣️.json":"🔣️.json"},
 "declare":{B+"/🧠️memory/🦶️footprint/🧪️tests/📣️declare/🟦️.ts":"🟦️.ts",B+"/🧠️memory/🦶️footprint/🧪️tests/📣️declare/🔣️.json":"🔣️.json"},
 "lifetime":{B+"/🕸️graph/📥️inference/📦️project-nodes/🔁️owner-run/🧪️tests/🎞️lifetime/🟦️.ts":"🟦️.ts",B+"/🕸️graph/📥️inference/📦️project-nodes/🔁️owner-run/🧪️tests/🎞️lifetime/🔣️.json":"🔣️.json"},
 "fptests":{B+"/🧠️memory/🦶️footprint/🧪️tests/🟦️.ts":"🟦️.ts"},
 "inputs":{B+"/🕸️graph/📥️inference/🧭️script-inputs/🟨️.mjs":"🟨️.mjs"},
 "derived":{B+"/🕸️graph/🧮️derived-nodes/🟨️.mjs":"🟨️.mjs"},
 "release":{B+"/🕸️graph/📥️inference/🧪️tests/🪫️owner-release/🟦️.ts":"🟦️.ts"},
}
extra_copies={"fptests":[B+"/🧠️memory/🦶️footprint/🧪️tests/census-settle.json",B+"/🧠️memory/🦶️footprint/🧪️tests/windows-process.json"]}
TESTS={"live","declare","lifetime","fptests","release"}
where={}
ISOLATED={"inputs","derived","release"}
groupof={}
for g,files in GROUPS.items():
    for rel,name in files.items(): where[rel]=os.path.join(OUT,g,name);groupof[rel]=g
shutil.rmtree(OUT,ignore_errors=True)
spec=re.compile(r'''((?:from|import)\s*\(?\s*["'])(\.{1,2}/[^"']+)(["'])''')
def rewrite(rel,dest):
    mine=groupof[rel] in ISOLATED
    src=os.path.join(ST,rel); text=open(src,encoding="utf8").read(); base=os.path.dirname(os.path.join(ROOT,rel))
    def sub(m):
        target=os.path.normpath(os.path.join(base,m.group(2)))
        targ_rel=os.path.relpath(target,ROOT)
        final=where.get(targ_rel,target)
        if groupof.get(targ_rel) in ISOLATED and not mine: final=target
        return m.group(1)+("./"+os.path.relpath(final,os.path.dirname(dest)) if not os.path.relpath(final,os.path.dirname(dest)).startswith(".") else os.path.relpath(final,os.path.dirname(dest)))+m.group(3)
    os.makedirs(os.path.dirname(dest),exist_ok=True); open(dest,"w",encoding="utf8").write(spec.sub(sub,text))
for rel,dest in where.items(): rewrite(rel,dest)
for rel,sub in [(B+"/🧠️memory/🦶️footprint/🟨️.mjs","🟨️.mjs"),(B+"/🧠️memory/🦶️footprint/🧬️schema/🔣️.json","🧬️schema/🔣️.json")]:
    rewrite(rel,os.path.join(OUT,sub))
rewrite(B+"/🕸️graph/📥️inference/🧭️script-inputs/🟨️.mjs",os.path.join(OUT,"..","..","🕸️graph/📥️inference/🧭️script-inputs/🟨️.mjs"))
for g,rels in extra_copies.items():
    for rel in rels: shutil.copy(os.path.join(ROOT,rel),os.path.join(OUT,g,os.path.basename(rel)))
for g in sorted(TESTS):
    for rel,name in GROUPS[g].items():
        if name.endswith(".ts"): print(os.path.relpath(where[rel],ROOT))
