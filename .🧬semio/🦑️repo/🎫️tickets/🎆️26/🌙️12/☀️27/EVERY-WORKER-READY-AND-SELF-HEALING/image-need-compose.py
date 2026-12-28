"""Builds `image-need-check-stage`, the composition the checks of the image need stage run in: every file and deletion of the lower stages in order, then of `image-need-stage`, over the live tree. Rebuilt from scratch each time; never landed."""
import hashlib,json,os,shutil,subprocess
base=os.path.expanduser("~/.local/share/semio/");live="/Users/ueli/Documents/semio"
out=base+"image-need-check-stage"
layers=["5a8-1-stage","round-record-5a8-stage","b7-2-source-stage","image-need-stage","ready-tests-repair-stage"]
def digest(path): return hashlib.sha256(open(path,"rb").read()).hexdigest() if os.path.isfile(path) else None
shutil.rmtree(out,ignore_errors=True)
bases,deletes={},set()
for layer in layers:
    manifest=json.load(open(base+layer+"/stage.json",encoding="utf-8"))
    for at,_,names in os.walk(base+layer+"/tree"):
        for name in names:
            if name==".DS_Store": continue
            source=os.path.join(at,name);path=os.path.relpath(source,base+layer+"/tree");target=out+"/tree/"+path
            os.makedirs(os.path.dirname(target),exist_ok=True)
            under=target if os.path.isfile(target) else os.path.join(live,path);recorded=manifest["bases"].get(path)
            if recorded and os.path.isfile(under) and digest(under)!=recorded and digest(under)!=digest(source):
                merged=subprocess.run(["git","merge-file","-p",under,base+layer+"/base/"+recorded,source],capture_output=True)
                if merged.returncode: raise SystemExit(f"{layer}: no clean three-way merge for {path}")
                open(target,"wb").write(merged.stdout);print("three-way",layer,path.split("modules/")[-1])
            else: shutil.copyfile(source,target)
            bases[path]=digest(os.path.join(live,path));deletes.discard(path)
    for path in manifest.get("deletes",[]):
        if os.path.isfile(out+"/tree/"+path): os.remove(out+"/tree/"+path)
        bases[path]=digest(os.path.join(live,path));deletes.add(path)
json.dump({"version":1,"id":"image-need-check-stage","lane":"agent","title":"Check composition of the image need stage, never landed","bases":bases,"deletes":sorted(path for path in deletes if bases[path] is not None)},open(out+"/stage.json","w",encoding="utf-8"),ensure_ascii=False,indent=1)
print(len(bases),"paths composed from",", ".join(layers))
