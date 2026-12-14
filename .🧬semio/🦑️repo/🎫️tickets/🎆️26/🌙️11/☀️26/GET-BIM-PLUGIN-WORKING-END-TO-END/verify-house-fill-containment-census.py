#!/usr/bin/env python3
"""🚪 Verify completed opening/fill census in retained IFC4 exports."""
import json
from pathlib import Path
import ifcopenshell
root=Path(__file__).resolve().parent
paths=[root/"🗑️generated/acceptance-1796803866284-2d4b3063/Family-House.ifc",root/"🗑️generated/house-content-preview/ifc-flight-without-body.ifc"]
results=[]
for path in paths:
 f=ifcopenshell.open(str(path))
 openings=sorted(f.by_type("IfcOpeningElement"),key=lambda e:e.id())
 rows=[]
 for e in openings:
  fills=list(e.HasFillings);assert len(fills)<=1
  rows.append({"opening_id":e.id(),"fill_id":fills[0].RelatedBuildingElement.id() if fills else None,"fill_class":fills[0].RelatedBuildingElement.is_a() if fills else None})
 assert len(rows)==35 and sum(x["fill_id"] is not None for x in rows)==34
 results.append(rows)
assert results[0]==results[1]
out={"schema":"house-fill-containment-census-v1","captures":[str(p.relative_to(root)) for p in paths],"openings":results[0]}
(root/"house-fill-containment-census.vectors.json").write_text(json.dumps(out,indent=2)+"\n")
print(json.dumps({"openings":len(results[0]),"fills":sum(x["fill_id"] is not None for x in results[0]),"voids":[x for x in results[0] if x["fill_id"] is None]}))
