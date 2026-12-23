import pathlib,re,json,sys,os
REPO=pathlib.Path("/Users/ueli/Documents/semio")
PL=REPO/"✏️s/🔌️plugins"
ARTS=["✒️writer","📖️playbook","➗️mathematical","📜️imperative","🎞️animate","🎬️sequence","🏛️architect","📋️forms","🌿️vcs","🪵️sourcing","🪐️space","🎪️demonstrator"]
PAT=re.compile(r'#\[path\s*=\s*"([^"]+)"\]')
refs={}
for dp,dn,fn in os.walk(PL):
    dn[:]=[d for d in dn if d not in("node_modules","target",".git")]
    for f in fn:
        if not f.endswith(".rs"): continue
        p=pathlib.Path(dp)/f
        for m in PAT.findall(p.read_text(errors="replace")):
            tgt=os.path.normpath(os.path.join(dp,m))
            refs.setdefault(tgt,[]).append(str(p.relative_to(PL)))
leaves=[]
for a in ARTS:
    for dp,dn,fn in os.walk(PL/a):
        dn[:]=[d for d in dn if d not in("node_modules","target")]
        if "🧪️tests" in dp: continue
        for f in fn:
            if f!="🦀️.rs": continue
            p=os.path.join(dp,f)
            if "/🚪️io/📥️import/" in p or "/🚪️io/📤️export/" in p:
                if "/🧪️tests/" in p: continue
                leaves.append(p)
out={}
for l in sorted(leaves):
    r=os.path.normpath(l)
    rel=str(pathlib.Path(r).relative_to(PL))
    out[rel]={"refs":refs.get(r,[])}
json.dump(out,open(sys.argv[1],"w"),ensure_ascii=False,indent=1)
print("leaves",len(out),"unreferenced",sum(1 for v in out.values() if not v["refs"]))
for k,v in out.items():
    if not v["refs"]: print("UNREF",k)
