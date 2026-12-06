"""🧬 WM1: the proof tree of WM1 = live + ST1 (the chain module that uses the merge API WM1 changes) merged on live, then the WM1 edits applied to that. usage: mkproofstage.py <out-dir>"""
import hashlib,json,os,shutil,subprocess,sys,tempfile
W="/Users/ueli/semio-wave-sp/1205/WM1";R="/Users/ueli/Documents/semio/";ST1="/Users/ueli/semio-wave-sp/1204/ST1/stage"
out=os.path.abspath(sys.argv[1]);assert out.startswith(W+"/")
sys.path.insert(0,W);import oracle
sha=lambda b:hashlib.sha256(b).hexdigest()
P="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/"
mine=[P+x for x in ("🟦️.ts","🧭️flow/🟦️.ts","🧺️batch/🟦️.ts","🧬️schema/🔣️.json","📖️texts/🔣️.json","🧪️tests/🟦️.ts","🧪️tests/🌊️drift/🟦️.ts")]
d=json.load(open(ST1+"/stage.json"));tmp=tempfile.mkdtemp()
def merged(rel):
    tree=open(ST1+"/tree/"+rel,"rb").read();h=d["bases"].get(rel);live=open(R+rel,"rb").read() if os.path.exists(R+rel) else None
    if h is None or live is None or sha(live)==h:return tree if (h is None or live is None) else tree
    base=open(ST1+"/base/"+h,"rb").read()
    r=oracle.merge_refined(base,tree,live)
    assert r[1] is not None,("ST1 conflict on live",rel)
    return r[1]
for r,_,fs in os.walk(ST1+"/tree"):
    for f in fs:
        rel=os.path.relpath(os.path.join(r,f),ST1+"/tree")
        if not (rel.startswith(P) or "🔀️merge/" in rel):continue
        dest=os.path.join(tmp,"stbase",rel);os.makedirs(os.path.dirname(dest),exist_ok=True);open(dest,"wb").write(merged(rel))
for rel in mine:
    dest=os.path.join(tmp,"stbase",rel)
    if not os.path.exists(dest):os.makedirs(os.path.dirname(dest),exist_ok=True);shutil.copyfile(R+rel,dest)
if os.path.exists(out):shutil.rmtree(out)
os.makedirs(out)
subprocess.run([sys.executable,"/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION/🧰️scripts/WM1/edit_land.py",tmp+"/stbase",out],check=True)
for r,_,fs in os.walk(tmp+"/stbase"):
    for f in fs:
        rel=os.path.relpath(os.path.join(r,f),tmp+"/stbase");dest=os.path.join(out,rel)
        if rel in mine:continue
        os.makedirs(os.path.dirname(dest),exist_ok=True);shutil.copyfile(os.path.join(r,f),dest)
subprocess.run([sys.executable,"/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION/🧰️scripts/WM1/edit_st1.py",tmp+"/stbase",out],check=True)
M=[r for r in ("🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🔀️merge",)][0]
shutil.copytree(W+"/stage/tree/"+M,out+"/"+M,dirs_exist_ok=True)
print("proof tree files",sum(len(f) for _,_,f in os.walk(out)))
