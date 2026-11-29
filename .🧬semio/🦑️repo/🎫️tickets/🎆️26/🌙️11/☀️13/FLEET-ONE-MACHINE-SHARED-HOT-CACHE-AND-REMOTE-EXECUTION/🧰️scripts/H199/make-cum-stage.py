"""H199: builds SP/H199/stage-H92-2 (the staged H92 overlaid by the rebased stage-2, bases = live) so one fleet gate check proves both."""
import json,hashlib,os,shutil,sys
SP="/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H199"
sha=lambda p:hashlib.sha256(open(p,'rb').read()).hexdigest()
c=SP+"/stage-H92-2";shutil.rmtree(c,ignore_errors=True);shutil.copytree(SP+"/stage-H92/tree",c+"/tree")
for d,_,fs in os.walk(SP+"/stage-2/tree"):
    for f in fs:
        s=os.path.join(d,f);t=c+"/tree/"+os.path.relpath(s,SP+"/stage-2/tree");os.makedirs(os.path.dirname(t),exist_ok=True);shutil.copy(s,t)
h=json.load(open(SP+"/stage-H92/stage.json"));j=json.load(open(SP+"/stage-2/stage.json"))
bases=dict(h["bases"])
for p in j["bases"]:
    if p not in bases:bases[p]=sha(p) if os.path.exists(p) else None
h.update(bases=bases,id="stage-H92-2",title="H92 + stage-2 cumulative proof stage (never landed as one)")
json.dump(h,open(c+"/stage.json","w"),ensure_ascii=False,indent=1)
print(len(bases),"files")
