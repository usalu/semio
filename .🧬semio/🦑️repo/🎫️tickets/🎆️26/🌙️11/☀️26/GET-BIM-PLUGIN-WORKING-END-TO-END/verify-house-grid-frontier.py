#!/usr/bin/env python3
"""🧭 Verify the original Grid and list subsequent IFC publication cohorts."""
import json
from pathlib import Path
from collections import Counter
import ifcopenshell
root=Path(__file__).resolve().parent
paths=[root/"🗑️generated/acceptance-1796803866284-2d4b3063/Family-House.ifc",root/"🗑️generated/house-content-preview/ifc-flight-without-body.ifc"]
results=[]
for path in paths:
 f=ifcopenshell.open(str(path)); grid=f.by_id(3400)
 assert grid.is_a("IfcGrid")
 axes=list(grid.UAxes)+list(grid.VAxes)
 assert sorted(a.id() for a in axes)==[3378,3382,3386,3390,3394,3398]
 rows={"grid":{"id":grid.id(),"name":grid.Name,"axes":[{"id":a.id(),"tag":a.AxisTag} for a in axes]},"post_grid":[]}
 for lo,hi in [(3401,3598),(3599,4114),(4115,4160),(4161,4262),(4263,4998),(4999,5599),(5600,100000)]:
  entities=[e for e in f if lo<=e.id()<=hi]
  if entities: rows["post_grid"].append({"first":min(e.id() for e in entities),"last":max(e.id() for e in entities),"classes":dict(sorted(Counter(e.is_a() for e in entities).items()))})
 results.append(rows)
assert results[0]==results[1]
out={"schema":"house-grid-and-frontier-v1","captures":[str(p.relative_to(root)) for p in paths],**results[0]}
(root/"house-grid-and-frontier.vectors.json").write_text(json.dumps(out,indent=2)+"\n")
print(json.dumps(out))
