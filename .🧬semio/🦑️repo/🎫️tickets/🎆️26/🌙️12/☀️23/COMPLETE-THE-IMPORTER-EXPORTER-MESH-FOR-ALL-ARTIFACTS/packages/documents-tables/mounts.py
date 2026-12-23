import pathlib,re,json,sys,os
ROOT=pathlib.Path("/Users/ueli/Documents/semio/✏️s/🔌️plugins")
ARTS=["✒️writer","📖️playbook","➗️mathematical","📜️imperative","🎞️animate","🎬️sequence","🏛️architect","📋️forms","🌿️vcs","🪵️sourcing","🪐️space","🎪️demonstrator"]
PAT=re.compile(r'#\[path\s*=\s*"([^"]+)"\]\s*\n\s*(?:pub\s+)?mod\s+\w+')
def mounted_from(f):
    t=f.read_text(errors="replace")
    return [ (f.parent/p).resolve() for p in PAT.findall(t) ]
result={}
for a in ARTS:
    for io in ROOT.joinpath(a).rglob("🚪️io/🦀️.rs"):
        if "node_modules" in str(io) or "/🧪️tests/" in str(io): continue
        seen=set(); stack=[io.resolve()]
        while stack:
            f=stack.pop()
            if f in seen or not f.exists(): continue
            seen.add(f)
            stack.extend(mounted_from(f))
        base=io.parent.resolve()
        leaves=[]
        for leaf in base.rglob("🦀️.rs"):
            s=str(leaf)
            if "/🧪️tests/" in s or "/📥️import/" not in s and "/📤️export/" not in s: continue
            if "/🗿️artifacts/" not in s: continue
            leaves.append(leaf.resolve())
        unm=[str(l.relative_to(base)) for l in leaves if l not in seen]
        rel=str(io.parent.relative_to(ROOT))
        result[rel]={"reached_files":len(seen),"leaves":len(leaves),"unmounted_leaves":unm}
json.dump(result,open(sys.argv[1],"w"),ensure_ascii=False,indent=1)
for k,v in result.items(): print(k,"leaves",v["leaves"],"unmounted",len(v["unmounted_leaves"]))
