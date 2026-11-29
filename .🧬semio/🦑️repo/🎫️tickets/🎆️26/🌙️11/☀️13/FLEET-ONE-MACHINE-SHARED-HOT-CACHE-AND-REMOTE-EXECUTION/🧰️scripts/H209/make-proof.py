"""H209: proof overlay of the staged supersession module, its test, fixture, oracle and schema: relative imports become absolute live paths except the staged ones. usage: make-proof.py <proof dir>"""
import os,re,shutil,sys
R="/Users/ueli/Documents/semio";SP="/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H209/stage/tree"
U="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache";P=sys.argv[1]
spec=re.compile(r'''((?:from|import)\s*\(?\s*["'])(\.{1,2}/[^"']+)(["'])''')
def conv(src,base,mapping):
    def sub(m):
        t=os.path.normpath(os.path.join(base,m.group(2)));return m.group(1)+mapping.get(t,t)+m.group(3)
    return spec.sub(sub,src)
os.makedirs(P+"/t/🧫️fixtures",exist_ok=True)
shutil.copy(f"{SP}/{U}/🧬️schema/🔣️.json",P+"/schema.json")
sup=f"{R}/{U}/🧹️gc/🪢️supersession";key=f"{R}/{U}/🔏️key"
m={f"{key}/🟦️.ts":P+"/key.ts",f"{sup}/🟦️.ts":P+"/sup.ts"}
open(P+"/key.ts","w").write(conv(open(f"{key}/🟦️.ts").read(),key,{f"{R}/{U}/🧬️schema/🔣️.json":P+"/schema.json"}))
open(P+"/sup.ts","w").write(conv(open(f"{SP}/{U}/🧹️gc/🪢️supersession/🟦️.ts").read(),sup,m))
open(P+"/t/🟦️.ts","w").write(conv(open(f"{SP}/{U}/🧹️gc/🪢️supersession/🧪️tests/🟦️.ts").read(),sup+"/🧪️tests",m))
for n in("🧫️fixtures/🔣️.json","🐍️.py"):shutil.copy(f"{SP}/{U}/🧹️gc/🪢️supersession/🧪️tests/{n}",P+"/t/"+n)
