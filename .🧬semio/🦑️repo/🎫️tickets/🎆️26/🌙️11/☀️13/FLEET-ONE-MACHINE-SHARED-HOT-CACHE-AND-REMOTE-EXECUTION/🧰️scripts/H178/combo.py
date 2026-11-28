import sys,os,json,shutil
S=sys.argv[1]
out=f"{S}/H178/combo";shutil.rmtree(out,ignore_errors=True)
shutil.copytree(f"{S}/H165/stage/tree",f"{out}/tree")
for dp,_,fs in os.walk(f"{S}/H178/stage/tree"):
    for f in fs:
        src=os.path.join(dp,f);rel=os.path.relpath(src,f"{S}/H178/stage/tree");dst=f"{out}/tree/{rel}"
        os.makedirs(os.path.dirname(dst),exist_ok=True);shutil.copyfile(src,dst)
h165=json.load(open(f"{S}/H165/stage/stage.json"));h178=json.load(open(f"{S}/H178/stage/stage.json"))
bases=dict(h165["bases"])
for p,d in h178["bases"].items():
    if p in h165["bases"]:continue
    if os.path.exists(f"{S}/H165/stage/tree/{p}"):continue
    bases[p]=d
json.dump({"version":1,"id":"combo","lane":"H178","title":"H165 plus H178 (typecheck proof only)","bases":bases,"deletes":[]},open(f"{out}/stage.json","w"),ensure_ascii=False)
