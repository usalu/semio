"""🐍️ Independent oracle of the replica claim notices: which paths of a publication or an application run into a claim of another live agent, derived with plain string rules (no shared code) and compared with the fixture."""
import json,os,sys
here=os.path.dirname(os.path.abspath(__file__))
fx=json.load(open(os.path.join(here,"🧫️fixtures","🔣️.json"),encoding="utf8"))
pol=json.load(open(os.path.join(here,"..","🧬️schema","🔣️.json"),encoding="utf8"))["definitions"]["Policy"]["const"]
def norm(text):
    if text.startswith("/") or "\\" in text:return None
    parts=[p for p in text.split("/") if p not in("","." )]
    if not parts or ".." in parts:return None
    return "/".join(parts)+("/" if text.endswith("/") else "")
def overlap(a,b):return a==b or(a.endswith("/") and b.startswith(a)) or(b.endswith("/") and a.startswith(b))
bad=[]
for case in fx["cases"]:
    own=case["ownOrigin"];maximum=case.get("maximum",pol["maximumNotices"])
    relevant=[c for c in case["claims"] if (c["origin"]==own if case["direction"]=="applied" else c["origin"]!=own)]
    notices=[];more=0
    for raw in case["paths"]:
        path=norm(raw)
        if path is None:continue
        held=next((c for c in relevant if overlap(c["path"],path)),None)
        if held is None:continue
        if len(notices)<maximum:notices.append({"path":path,"holder":held["agent"],"heldPath":held["path"],"origin":held["origin"]})
        else:more+=1
    if notices!=case["notices"] or more!=case.get("more",0):bad.append((case["id"],notices,more))
for row in bad:print("MISMATCH",row)
print(len(fx["cases"]),"cases;",len(bad),"mismatches")
sys.exit(1 if bad else 0)
