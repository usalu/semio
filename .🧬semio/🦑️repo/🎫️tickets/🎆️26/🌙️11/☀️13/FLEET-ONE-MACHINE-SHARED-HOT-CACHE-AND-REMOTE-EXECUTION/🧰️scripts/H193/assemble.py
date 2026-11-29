"""H193: builds the landing stage SP/H193/stage-H180 from the cumulative merged tree: every file of the merged tree that differs from its baseline (the H122+H175 tree, else the live file) is stage-owned; its base is the baseline content (a new file has none). usage: assemble.py"""
import hashlib,json,os,shutil
ROOT="/Users/ueli/Documents/semio"
SP="/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H193"
merged=SP+"/merged";pre=SP+"/pre-frozen";stage=SP+"/stage-H180"
def sha(b): return hashlib.sha256(b).hexdigest()
old=json.load(open(stage+"/stage.json"))
shutil.rmtree(stage+"/tree",ignore_errors=True);shutil.rmtree(stage+"/base",ignore_errors=True);os.makedirs(stage+"/tree");os.makedirs(stage+"/base")
bases={};new=[];changed=[]
for d,_,fs in os.walk(merged):
    for f in fs:
        p=os.path.join(d,f);rel=os.path.relpath(p,merged);data=open(p,"rb").read()
        for cand in (os.path.join(pre,rel),os.path.join(ROOT,rel)):
            if os.path.exists(cand): base=open(cand,"rb").read();break
        else: base=None
        if base is not None and base==data: continue
        dest=os.path.join(stage,"tree",rel);os.makedirs(os.path.dirname(dest),exist_ok=True);shutil.copy(p,dest)
        if base is None: new.append(rel)
        else:
            h=sha(base);bases[rel]=h;open(os.path.join(stage,"base",h),"wb").write(base);changed.append(rel)
old["lane"]="H193";old["bases"]=dict(sorted(bases.items()))
old["title"]="H180 + H187 + H193: image unit, owners, lane-held eviction, ticket ownership (ticket_close is the only deleter of a closed ticket's generated output; the worker sweep is plan-only and the doctor reports what ticket_close left), eviction rows for every removal, one retention rule (24 h minimum age on the variant cap, stale retirement, the host store's capacity eviction and planned evictions), quiet-partition retire"
json.dump(old,open(stage+"/stage.json","w"),ensure_ascii=False,indent=1)
print(len(changed),"changed,",len(new),"new")
