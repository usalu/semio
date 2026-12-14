#!/usr/bin/env python3
"""🦴 Verify initial structural model, members and retained group linkage."""
import json
from pathlib import Path
import ifcopenshell
root=Path(__file__).resolve().parent
paths=[root/"🗑️generated/acceptance-1796803866284-2d4b3063/Family-House.ifc",root/"🗑️generated/house-content-preview/ifc-flight-without-body.ifc"]
results=[]
for path in paths:
 f=ifcopenshell.open(str(path)); model=f.by_id(3600); first=f.by_id(3606); column=f.by_id(3612); rel=f.by_id(4115)
 assert model.is_a("IfcStructuralAnalysisModel") and first.is_a("IfcStructuralCurveMember") and column.is_a("IfcStructuralCurveMember")
 assert rel.is_a("IfcRelAssignsToGroup") and rel.RelatingGroup.id()==3600
 members=sorted(e.id() for e in rel.RelatedObjects)
 assert len(members)==36 and 3606 in members and 3612 in members
 results.append({"model":{"id":3600,"name":model.Name},"members":[{"id":e.id(),"class":e.is_a(),"name":e.Name} for e in (first,column)],"membership":{"id":4115,"count":len(members),"members":members}})
assert results[0]==results[1]
out={"schema":"house-first-structural-v1","captures":[str(p.relative_to(root)) for p in paths],**results[0]}
(root/"house-first-structural.vectors.json").write_text(json.dumps(out,indent=2)+"\n")
print(json.dumps(out))
