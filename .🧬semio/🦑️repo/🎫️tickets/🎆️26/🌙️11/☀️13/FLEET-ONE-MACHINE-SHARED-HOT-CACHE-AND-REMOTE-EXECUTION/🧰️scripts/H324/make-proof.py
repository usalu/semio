"""H324: proof overlay of the staged files (stage tree, else live) inside the ticket folder so an idle fleet worker runs them through the real runner. Imports between overlay files point at the overlay copies, every other relative import points at the live file. Prints the checkout-relative test files."""
import os,re,shutil,sys
ROOT="/Users/ueli/Documents/semio"
SP="/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H324/stage/tree"
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"
OUT=os.path.join(ROOT,T,"🧰️scripts/H324/proof")
R="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-cache"
M={
 R+"/⚖️pin-budget/🟦️.ts":"pb/🟦️.ts",R+"/⚖️pin-budget/🧬️schema/🔣️.json":"pb/🧬️schema/🔣️.json",R+"/⚖️pin-budget/🧪️tests/🟦️.ts":"pb/🧪️tests/🟦️.ts",R+"/⚖️pin-budget/🧪️tests/🐍️.py":"pb/🧪️tests/🐍️.py",
 R+"/💾️store/🟦️.ts":"st/🟦️.ts",R+"/🖥️server/🟦️.ts":"sv/🟦️.ts",R+"/⌨️command/🟦️.ts":"cm/🟦️.ts",
 R+"/💾️store/🧪️tests/📌️pin-ceiling/🟦️.ts":"st/pc/🟦️.ts",R+"/⌨️command/🧪️tests/🏡️served-home/🟦️.ts":"cm/sh/🟦️.ts",
 R+"/💾️store/🧪️tests/🛡️consistency/🟦️.ts":"st/co/🟦️.ts",R+"/💾️store/🧪️tests/🤝️handover/🟦️.ts":"st/ho/🟦️.ts",R+"/💾️store/🧪️tests/⏳️responsive/🟦️.ts":"st/rs/🟦️.ts",
 R+"/📐️blob-bound/🧪️tests/🟦️.ts":"sv/bb/🟦️.ts",R+"/📐️blob-bound/🛡️graph-class/🧪️tests/🟦️.ts":"sv/gc/🟦️.ts",R+"/🏷️retention/🧪️tests/🔗️restorable/🟦️.ts":"st/re/🟦️.ts",
}
TESTS=[k for k,v in M.items() if v.endswith("🟦️.ts") and "/🧪️tests/" in k]
where={k:os.path.join(OUT,v) for k,v in M.items()}
shutil.rmtree(OUT,ignore_errors=True)
spec=re.compile(r'''((?:from|import)\s*\(?\s*["'])(\.{1,2}/[^"']+)(["'])''')
for rel,dest in where.items():
    src=os.path.join(SP,rel)
    if not os.path.exists(src): src=os.path.join(ROOT,rel)
    text=open(src,encoding="utf8").read(); base=os.path.dirname(os.path.join(ROOT,rel))
    def sub(m):
        target=os.path.normpath(os.path.join(base,m.group(2)))
        final=where.get(os.path.relpath(target,ROOT),target)
        r=os.path.relpath(final,os.path.dirname(dest))
        return m.group(1)+(r if r.startswith(".") else "./"+r)+m.group(3)
    os.makedirs(os.path.dirname(dest),exist_ok=True); open(dest,"w",encoding="utf8").write(spec.sub(sub,text))
for rel in TESTS: print(os.path.relpath(where[rel],ROOT))
