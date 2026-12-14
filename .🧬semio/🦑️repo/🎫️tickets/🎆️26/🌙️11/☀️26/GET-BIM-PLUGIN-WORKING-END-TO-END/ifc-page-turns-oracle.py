from pathlib import Path
import json
v=json.loads(Path(__file__).with_name("ifc-page-turns.json").read_text())
index=0;pending=None;page=None;chunks=[];sealed=False
for step in v["steps"]:
    if step=="select":
        assert pending is None and index<len(v["source"]);pending=v["source"][index]
    elif step=="allocate":
        assert page is None and pending is not None;page=""
    elif step=="place":
        assert page is not None and pending is not None and len(page)<v["page_size"]
        page+=pending;pending=None;index+=1
    elif step=="push":
        assert page;chunks.append(page);page=None
    elif step=="seal":
        assert index==len(v["source"]) and pending is None and page is None;sealed=True
    elif step=="deny_capacity": assert page is None and pending is not None
    elif step=="deny_copy": assert page is not None and pending is not None
    elif step=="deny_push": assert page and pending is None
    else: raise AssertionError(step)
assert sealed and chunks==v["expected_chunks"]
print("IFC page denial, retry, chunk handoff and seal model passes")
