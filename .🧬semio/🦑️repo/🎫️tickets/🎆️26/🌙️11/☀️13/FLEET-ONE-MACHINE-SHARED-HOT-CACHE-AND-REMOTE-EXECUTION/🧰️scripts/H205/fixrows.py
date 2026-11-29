"""H205: step 1 routes the unrouted test files (edits the stage tables), step 2 sets every platform verdict to what the evidence derives (platlaw.py over live + stage), step 3 makes the project targets of the suites that leave a host out uncacheable and of the live class. usage: fixrows.py route|rows|targets"""
import json,os,sys
SPD="/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H205/stage"
os.environ["STAGES"]=SPD+"/tree"+(":"+os.environ["EXTRA"] if os.environ.get("EXTRA") else "")
sys.path.insert(0,os.path.dirname(os.path.abspath(__file__)))
from stage import Stage,ROOT
R=ROOT
PROC="🧰️framework/🔨️modules/🏃️process";LIB="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library"
TAB={"process":PROC+"/🧪️testing/🗂️suites/🔣️.json","caching":LIB+"/⚡️caching/🗂️suites/🔣️.json","build":LIB+"/🏗️build/🗂️suites/🔣️.json"}
PRJ={"process":PROC+"/📋️project.json","caching":LIB+"/⚡️caching/📋️project.json","build":LIB+"/⚡️caching/📋️project.json"}
EXCLUDE={"build/build-command-line"}
st=Stage()
def load(rel):return json.loads(st.current(rel).decode("utf8"))
def dump(o):return json.dumps(o,indent=2,ensure_ascii=False)+"\n"
mode=sys.argv[1]
if mode=="route":
    t=load(TAB["build"])
    for s in t["suites"]:
        if s["id"]=="build-watchdog" and "💓️renewal" not in s["trees"]:s["trees"].append("💓️renewal")
    st.put(TAB["build"],dump(t))
    p=load(TAB["process"])
    for s in p["suites"]:
        if s["id"]=="process-tree-termination":
            for f in ["🪓️termination/🧹️reaper/🪟️job/🧪️tests/🟦️.ts","🪓️termination/🧹️reaper/🧪️tests/🟦️.ts","🪓️termination/🧪️tests/🛡️identity/🟦️.ts","🪓️termination/🤝️shared-child/🧪️tests/🟦️.ts"]:
                if f not in s["files"]:s["files"].append(f)
    st.put(TAB["process"],dump(p))
elif mode=="rows":
    import platlaw
    tabs={k:load(v) for k,v in TAB.items()}
    changed=0
    for key,(have,want,n) in platlaw.out.items():
        if key in EXCLUDE or (have==want):continue
        name,sid=key.split("/",1)
        for i,s in enumerate(tabs[name]["suites"]):
            if s["id"]!=sid:continue
            plat={"platforms":want[0]}
            if want[1]:plat["platformCauses"]=want[1]
            new={}
            for k in s.keys():
                if k=="platforms":new.update(plat)
                elif k=="platformCauses":continue
                else:new[k]=s[k]
            if "platforms" not in new:new.update(plat)
            tabs[name]["suites"][i]=new;changed+=1
    for k,v in tabs.items():st.put(TAB[k],dump(v))
    print("rows changed",changed)
elif mode=="targets":
    import platlaw,re
    files={v:load(v) for v in set(PRJ.values())};prj={k:files[v] for k,v in PRJ.items()}
    done=set()
    for key,(have,want,n) in platlaw.out.items():
        if "win32" in want[0]:continue
        name,sid=key.split("/",1)
        ts=prj[name]["targets"]
        for tn,row in ts.items():
            m=re.search(r" test (\S+)$",row.get("options",{}).get("command",""))
            if m and m.group(1)==sid:
                ok=row.get("cache") is False and row.get("metadata",{}).get("semio",{}).get("cache",{}).get("class")=="live"
                if not ok:
                    row["cache"]=False
                    meta=row.setdefault("metadata",{}).setdefault("semio",{})
                    meta["cache"]={"version":1,"class":"live","reason":"exercises-host-resources"}
                    done.add((PRJ[name],tn))
    for rel,obj in files.items():st.put(rel,dump(obj))
    print("targets",sorted(x[1] for x in done))
st.title="Route 💓️renewal and the four termination tests, correct the platform verdicts of the suites to their evidence, make the land suite law follow added, removed and changed test files"
st.save()
