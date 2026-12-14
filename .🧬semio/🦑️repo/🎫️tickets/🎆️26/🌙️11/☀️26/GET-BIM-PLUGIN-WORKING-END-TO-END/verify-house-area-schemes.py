#!/usr/bin/env python3
"""📐 Verify source-ordered area schemes in retained IFC4 exports."""
import json
from pathlib import Path
import ifcopenshell
root=Path(__file__).resolve().parent
paths=[root/"🗑️generated/acceptance-1796803866284-2d4b3063/Family-House.ifc",root/"🗑️generated/house-content-preview/ifc-flight-without-body.ifc"]
results=[]
for path in paths:
 f=ifcopenshell.open(str(path)); rows=[]
 for n in range(3371,3375):
  e=f.by_id(n)
  rows.append({"id":n,"class":e.is_a(),"name":getattr(e,"Name",None),"description":getattr(e,"Description",None)})
 results.append(rows)
assert results[0]==results[1]
out={"schema":"house-area-schemes-v1","captures":[str(p.relative_to(root)) for p in paths],"rows":results[0]}
(root/"house-area-schemes.vectors.json").write_text(json.dumps(out,indent=2)+"\n")
print(json.dumps(out))
