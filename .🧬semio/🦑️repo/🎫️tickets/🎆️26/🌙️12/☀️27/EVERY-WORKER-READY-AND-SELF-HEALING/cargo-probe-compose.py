"""Builds `cargo-probe-check-stage`, the composition the checks of the Cargo probe run in: every file and deletion of the lower stages in order, then of `cargo-probe-stage`, over the live tree. Rebuilt from scratch each time; never landed."""
import hashlib,json,os,shutil
base=os.path.expanduser("~/.local/share/semio/");live="/Users/ueli/Documents/semio"
out=base+"cargo-probe-check-stage"
layers=["5a8-1-stage","round-record-5a8-stage","b7-2-source-stage","ready-true-cause-stage","cargo-probe-stage"]
def digest(path): return hashlib.sha256(open(path,"rb").read()).hexdigest() if os.path.isfile(path) else None
shutil.rmtree(out,ignore_errors=True)
bases,deletes={},set()
for layer in layers:
    manifest=json.load(open(base+layer+"/stage.json",encoding="utf-8"))
    for at,_,names in os.walk(base+layer+"/tree"):
        for name in names:
            if name==".DS_Store": continue
            source=os.path.join(at,name);path=os.path.relpath(source,base+layer+"/tree");target=out+"/tree/"+path
            os.makedirs(os.path.dirname(target),exist_ok=True);shutil.copyfile(source,target)
            bases[path]=digest(os.path.join(live,path));deletes.discard(path)
    for path in manifest.get("deletes",[]):
        if os.path.isfile(out+"/tree/"+path): os.remove(out+"/tree/"+path)
        bases[path]=digest(os.path.join(live,path));deletes.add(path)
json.dump({"version":1,"id":"cargo-probe-check-stage","lane":"agent","title":"Check composition of the cargo probe, never landed","bases":bases,"deletes":sorted(path for path in deletes if bases[path] is not None)},open(out+"/stage.json","w",encoding="utf-8"),ensure_ascii=False,indent=1)
print(len(bases),"paths composed from",", ".join(layers))
