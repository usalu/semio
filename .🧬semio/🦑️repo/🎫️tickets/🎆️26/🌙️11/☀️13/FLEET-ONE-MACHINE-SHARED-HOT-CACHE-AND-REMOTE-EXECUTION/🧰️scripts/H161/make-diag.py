import os,re,sys
ROOT="/Users/ueli/Documents/semio"
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"
U="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache"
OUT=os.path.join(ROOT,T,"🧰️scripts/H161/proof")
spec=re.compile(r'''((?:from|import)\s*\(?\s*["'])(\.{1,2}/[^"']+)(["'])''')
def port(rel,dest,edit=lambda t:t):
    text=open(os.path.join(ROOT,rel),encoding="utf8").read();base=os.path.dirname(os.path.join(ROOT,rel))
    text=edit(text)
    text=spec.sub(lambda m:m.group(1)+os.path.normpath(os.path.join(base,m.group(2)))+m.group(3),text)
    os.makedirs(os.path.dirname(dest),exist_ok=True);open(dest,"w",encoding="utf8").write(text)
def same_meta(t):
    return t.replace('metadata:{a:hash(label+"a"),b:hash(label+"b")},extra:{a:"-"+hash(label+"xa"),b:"-"+hash(label+"xb")}','metadata:{a:hash("a"),b:hash("b")},extra:{a:"-"+hash("xa"),b:"-"+hash("xb")}').replace('expect(readFileSync(join(second.work,"target","deps","a"+second.extra.a+".d"),"utf8")).not.toContain(first.extra.a);','')
def same_hash(t):
    return t.replace('"0f1e2d3c4b5a6978"','"a1b2c3d4e5f60718"').replace('"1122334455667788"','"a1b2c3d4e5f60718"')
port(U+"/🧪️tests/🆔️metadata/🟦️.ts",OUT+"/m/🟦️.ts",same_meta)
port(U+"/🧪️tests/🌍️cross-root/🟦️.ts",OUT+"/c/🟦️.ts",same_hash)
for n in("m","c"): print(os.path.relpath(OUT+"/"+n+"/🟦️.ts",ROOT))
