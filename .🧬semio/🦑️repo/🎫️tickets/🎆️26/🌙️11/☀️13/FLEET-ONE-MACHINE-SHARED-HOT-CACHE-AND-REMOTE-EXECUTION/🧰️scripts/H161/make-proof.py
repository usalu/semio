import os,re,shutil
ROOT="/Users/ueli/Documents/semio"
SP="/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H161"
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"
U="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache"
OUT=os.path.join(ROOT,T,"🧰️scripts/H161/proof")
spec=re.compile(r'''((?:from|import)\s*\(?\s*["'])(\.{1,2}/[^"']+)(["'])''')
for d in("m","c","p","key"): shutil.rmtree(OUT+"/"+d,ignore_errors=True)
def port(stage,dest,rel_dir):
    base=os.path.join(ROOT,rel_dir)
    text=open(os.path.join(SP,"stage-1",rel_dir,stage),encoding="utf8").read()
    if stage.endswith(".ts"):
        def sub(m):
            if m.group(2).startswith("./") and m.group(2).endswith(".json"): return m.group(0)
            return m.group(1)+os.path.normpath(os.path.join(base,m.group(2)))+m.group(3)
        text=spec.sub(sub,text)
    os.makedirs(os.path.dirname(dest),exist_ok=True);open(dest,"w",encoding="utf8").write(text)
def key_port():
    kd=U+"/🔏️key"
    text=open(os.path.join(SP,"stage-1",kd,"🟦️.ts"),encoding="utf8").read()
    text=spec.sub(lambda m:m.group(1)+("./🧬️schema/🔣️.json" if m.group(2).endswith("🧬️schema/🔣️.json") else os.path.normpath(os.path.join(ROOT,kd,m.group(2))))+m.group(3),text)
    os.makedirs(OUT+"/key",exist_ok=True);open(OUT+"/key/🟦️.ts","w",encoding="utf8").write(text)
    os.makedirs(OUT+"/key/🧬️schema",exist_ok=True);shutil.copy(os.path.join(SP,"stage-1",U,"🧬️schema/🔣️.json"),OUT+"/key/🧬️schema/🔣️.json")
    pd=U+"/🧪️tests/🧳️portable"
    text=open(os.path.join(SP,"stage-1",U,"🧪️tests/🧳️portable/🟦️.ts"),encoding="utf8").read()
    def sub(m):
        if m.group(2).startswith("./"): return m.group(0)
        if m.group(2)=="../../🔏️key/🟦️.ts" and "buildKeyEnvironmentV1}" in text[max(0,m.start()-40):m.start()]: return m.group(1)+"../key/🟦️.ts"+m.group(3)
        return m.group(1)+os.path.normpath(os.path.join(ROOT,pd,m.group(2)))+m.group(3)
    text=spec.sub(sub,text)
    os.makedirs(OUT+"/p",exist_ok=True);open(OUT+"/p/🟦️.ts","w",encoding="utf8").write(text)
    shutil.copytree(os.path.join(ROOT,pd,"🧫️fixtures"),OUT+"/p/🧫️fixtures")
    print(os.path.relpath(OUT+"/p/🟦️.ts",ROOT))
key_port()
for short,name in(("m","🆔️metadata"),("c","🌍️cross-root")):
    d=U+"/🧪️tests/"+name
    for f in os.listdir(os.path.join(SP,"stage-1",d)): port(f,os.path.join(OUT,short,f),d)
    if short=="c": print(os.path.relpath(OUT+"/c/🟦️.ts",ROOT))
    else: print(os.path.relpath(OUT+"/m/🟦️.ts",ROOT))
