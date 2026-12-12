import json,glob,os,copy
R="/Users/ueli/Documents/semio/✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/"
def load(p): return json.load(open(p))
def save(p,o): open(p,"w").write(json.dumps(o,ensure_ascii=False,indent=2)+"\n")
def with_input(step,value):
    out={}
    for k,v in step.items():
        out[k]=v
        if k=="label": out["input"]=value
    if "input" in step: out["input"]=value
    return out
def chain(steps,stock):
    prev=stock;out=[]
    for s in steps:
        out.append(with_input(s,prev)); prev=s["id"]+"#0"
    return out
def patch_diff_rows(o,inputs):
    if isinstance(o,dict):
        if "measure" in o and "id" in o and "label" in o and "enabled" in o and "input" not in o:
            return with_input(o,inputs[o["id"]])
        if set(o.keys())>={"label","enabled","measure","origin"} and "id" not in o and "input" not in o:
            return with_input(o,None)
        return {k:patch_diff_rows(v,inputs) for k,v in o.items()}
    if isinstance(o,list): return [patch_diff_rows(v,inputs) for v in o]
    return o
def case_dirs():
    for kind in sorted(glob.glob(R+"*")):
        for case in sorted(glob.glob(kind+"/*")):
            if os.path.isdir(case+"/📸️snapshot"): yield kind,case
for kind,case in case_dirs():
    name=os.path.basename(kind)
    bp=case+"/📸️snapshot/⬅️before/🔣️.json";ap=case+"/📸️snapshot/➡️after/🔣️.json"
    b=load(bp);a=load(ap)
    if name.endswith("reorder-steps"):
        s1,s2=b["stepPayloads"]
        s3=copy.deepcopy(s2);s3["id"]="step-3";s3["label"]="Third Cut"
        b["stepPayloads"]=[s1,s2,s3];a["stepPayloads"]=[s1,s3,s2]
    for snap in (b,a):
        snap["stepPayloads"]=chain(snap["stepPayloads"],snap["stockId"])
    if name.endswith("reorder-steps"):
        for snap in (b,a):
            for s in snap["stepPayloads"]:
                if s["id"]=="step-3": s["input"]="step-1#1"
    inputs={s["id"]:s["input"] for snap in (b,a) for s in snap["stepPayloads"]}
    save(bp,b);save(ap,a)
    for leaf in ("🦠️mutation","🔺️diff","🎯️outcome"):
        p=case+"/"+leaf+"/🔣️.json"
        if not os.path.exists(p): continue
        o=load(p)
        if leaf=="🦠️mutation" and o.get("mutation")=="createStep":
            o["step"]=with_input(o["step"],inputs[o["step"]["id"]])
        if leaf=="🦠️mutation" and name.endswith("reorder-steps"):
            o={"mutation":"reorderSteps","id":"step-3","toIndex":1}
        if leaf=="🔺️diff":
            o=patch_diff_rows(o,inputs)
            if name.endswith("reorder-steps"):
                o["stepPayloads"]["moved"]=[{"id":"step-3","from":2,"to":1}]
        save(p,o)
# new change-step-input case
src=R+"🔀reorder-steps/🔀️accepts/"
dst=R+"🔌change-step-input/🔌️accepts/"
for sub in ("📸️snapshot/⬅️before","📸️snapshot/➡️after","🦠️mutation","🔺️diff","🎯️outcome"):
    os.makedirs(dst+sub,exist_ok=True)
b=load(src+"📸️snapshot/⬅️before/🔣️.json")
a=copy.deepcopy(b)
for s in a["stepPayloads"]:
    if s["id"]=="step-3": s["input"]="step-2#0"
save(dst+"📸️snapshot/⬅️before/🔣️.json",b)
save(dst+"📸️snapshot/➡️after/🔣️.json",a)
save(dst+"🦠️mutation/🔣️.json",{"mutation":"changeStepInput","id":"step-3","newInput":"step-2#0"})
save(dst+"🎯️outcome/🔣️.json",{"status":"applied","messages":[]})
save(dst+"🔺️diff/🔣️.json",{"workshop":None,"stockId":None,"stockLabel":None,"stockPose":None,"stockPayload":None,"stockSolid":None,"stepPayloads":{"removed":[],"inserted":[],"moved":[],"modified":[{"id":"step-3","patch":{"label":None,"input":"step-2#0","enabled":None,"measure":None,"origin":None}}]}})
