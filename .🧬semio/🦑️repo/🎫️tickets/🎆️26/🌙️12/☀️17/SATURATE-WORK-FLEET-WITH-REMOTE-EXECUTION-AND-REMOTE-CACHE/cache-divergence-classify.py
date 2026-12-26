"""Puts each stored unit divergence into one class by the bytes that differ."""
import json,sys,struct,collections,datetime,re
root=sys.argv[1]
def rd(e,n):
    try: return open(f"{root}/{e['id']}/{n}","rb").read()
    except OSError: return None
def groups(a,b,gap=8):
    g=[]
    for i in range(min(len(a),len(b))):
        if a[i]!=b[i]:
            if g and i-g[-1][1]<=gap: g[-1][1]=i
            else: g.append([i,i])
    return g
def macho(d):
    n=struct.unpack_from("<I",d,16)[0];o=32;r={}
    for _ in range(n):
        c,s=struct.unpack_from("<II",d,o)
        if c==0x32: r["sdk"]=struct.unpack_from("<I",d,o+16)[0];r["ld"]=struct.unpack_from("<I",d,o+28)[0]
        o+=s
    return r
tally=collections.defaultdict(list)
for e in sorted(json.load(open(root+"/list.json"))["evidence"],key=lambda e:e["atMs"]):
    if e["sort"]!="unit": continue
    out={f["path"].replace("@@semio-extra@@",""):(rd(e,f["name"]),rd(e,f["name"].replace("kept","refused"))) for f in e["files"] if f["side"]=="kept" and f["name"]!="kept.ac"}
    paths=list(out); label=None; note=""
    meta=next((p for p in paths if p.endswith(".rmeta")),None)
    binary=next((p for p in paths if p.endswith(".dylib") or p.endswith("build_script_build")),None)
    if binary:
        a,b=out[binary];x,y=macho(a),macho(b)
        if x!=y: label="linked: other SDK and linker (27.2/ld 27106 against 27.3/ld 27200)"
        elif len(a)!=len(b) and not (b"/semio/workspace" in a+b): label="linked: same SDK and linker, string table of another size"
        elif (b"/semio/workspace/build.rs" in a)!=(b"/semio/workspace/build.rs" in b): label="linked: embedded source path differs (/semio/workspace against the checkout path)"
        else: label="linked: other"
    elif meta:
        a,b=out[meta];deps=next((p for p in paths if p.endswith(".semio-deps")),None)
        if deps:
            s=[json.loads(x)["svh"] for x in out[deps]]
            g=groups(a,b) if len(a)==len(b) else []
            own=bytes.fromhex(s[0])[::-1];isvh=[r for r in g if a.find(own,max(0,r[0]-15),r[1]+16)>=0]
            if len(a)!=len(b): label="rlib metadata: other length (crate hash differs)"
            elif len(g)==1 and g[0][1]-g[0][0]<=16: label="rlib metadata: only the crate hash differs"
            else: label="rlib metadata: crate hash and recorded expansion/table data differ"
            note=f"end-offsets {[(len(a)-r[0],r[1]-r[0]+1) for r in g[:6]]} svh-group {len(isvh)} other-16-byte-groups {sum(1 for r in g if r not in isvh and r[1]-r[0]>=13 and r[1]-r[0]<=15)}"
        else: label="rlib metadata: equal crate hash, order/table bytes differ"; note=f"ranges {[(len(a)-r[0],r[1]-r[0]+1) for r in groups(a,b,64)[:6]]}"
    elif paths==["⟨stderr⟩"]:
        a,b=(x or b"" for x in out["⟨stderr⟩"]); label="stderr only: sandboxed xcrun cache warnings" if b"xcrun_db" in a+b else "stderr only: other"
    elif "out/run.json" in paths:
        a,b=out["out/run.json"];A,B=json.loads(a),json.loads(b)
        label="build script run: package input digest differs" if A.get("facts")!=B.get("facts") else "build script run: other";note=A["package"]
    tally[label].append((datetime.datetime.fromtimestamp(e["atMs"]/1000).strftime("%d %H:%M"),e["keptOrigin"],e["refusedOrigin"],[p.split("/")[-1] for p in paths if p.endswith(("rmeta","dylib","script_build","stderr⟩","run.json"))],note,e["id"]))
for k,v in sorted(tally.items(),key=lambda kv:-len(kv[1])):
    print(f"\n{len(v):3d}  {k}")
    for r in v: print("       ",*r[:5])
