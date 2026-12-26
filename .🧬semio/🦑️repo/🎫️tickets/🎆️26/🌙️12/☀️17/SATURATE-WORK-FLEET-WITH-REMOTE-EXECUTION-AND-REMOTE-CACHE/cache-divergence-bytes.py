"""Compares the kept and refused outputs of the stored unit divergences (input: a folder written by cache-divergence-fetch.ts)."""
import json,os,sys,re,collections,datetime
root=sys.argv[1]
E=[e for e in json.load(open(root+"/list.json"))["evidence"] if e["sort"]=="unit"]
def ranges(a,b,limit=4096):
    n=min(len(a),len(b));out=[];i=0;step=4096
    while i<n:
        if a[i:i+step]==b[i:i+step]: i+=step;continue
        for j in range(i,min(i+step,n)):
            if a[j]!=b[j]:
                if out and j-out[-1][1]<=8: out[-1][1]=j+1
                else: out.append([j,j+1])
        i+=step
        if len(out)>limit: break
    return out
def printable(x): return re.sub(rb"[^\x20-\x7e]",b".",x).decode()
def read(e,f):
    p=f"{root}/{e['id']}/{f}"; return open(p,"rb").read() if os.path.exists(p) else None
verbose=sys.argv[2:] 
for e in sorted(E,key=lambda e:e["atMs"]):
    if verbose and not any(v in e["id"] for v in verbose): continue
    names={f["name"]:f["path"] for f in e["files"]}
    print("\n##",datetime.datetime.fromtimestamp(e["atMs"]/1000).strftime("%d %H:%M"),e["id"],"kept",e["keptOrigin"],"refused",e["refusedOrigin"])
    for name,path in names.items():
        if not name.startswith("kept.") or name=="kept.ac": continue
        a,b=read(e,name),read(e,name.replace("kept","refused"))
        short=path.split("/")[-1].replace("@@semio-extra@@","")
        if a is None or b is None: print(" ",short,"not stored");continue
        r=ranges(a,b); d=sum(y-x for x,y in r)
        print(f"  {short}: {len(a)} / {len(b)} bytes, ranges {len(r)}, bytes in ranges {d}, first at {r[0][0] if r else min(len(a),len(b))}")
        if path=="⟨stderr⟩" or short=="run.json" or short.endswith("semio-deps"):
            x=a.decode("utf8","replace");y=b.decode("utf8","replace")
            if short.endswith("semio-deps"):
                x=json.loads(x);y=json.loads(y)
                keys=[k for k in x if x[k]!=y.get(k)]
                dx=dict(x.get("dependencies",[]));dy=dict(y.get("dependencies",[]))
                print("     differing keys",keys,"; differing dependency hashes:",[k for k in dx if dx[k]!=dy.get(k)][:6])
            else:
                import difflib
                for l in list(difflib.unified_diff(x.splitlines(),y.splitlines(),lineterm="",n=0))[2:8]: print("     ",l[:400])
        else:
            for x0,y0 in r[:3]:
                print(f"     @{x0}+{y0-x0} kept  {printable(a[max(0,x0-48):min(y0,x0+64)+48])}")
                print(f"     @{x0}+{y0-x0} refus {printable(b[max(0,x0-48):min(y0,x0+64)+48])}")
