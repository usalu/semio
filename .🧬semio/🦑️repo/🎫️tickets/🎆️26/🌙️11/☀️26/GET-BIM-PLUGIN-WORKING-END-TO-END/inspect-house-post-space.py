from pathlib import Path
import ifcopenshell
root=Path(__file__).resolve().parent
paths=[root/"🗑️generated/acceptance-1796803866284-2d4b3063/Family-House.ifc",root/"🗑️generated/house-content-preview/ifc-flight-without-body.ifc"]
for path in paths:
 f=ifcopenshell.open(str(path))
 spaces=f.by_type("IfcSpace")
 last=max(x.id() for x in spaces)
 print(path.name,"spaces",len(spaces),"last",last, f.by_id(last).Name)
 for i in range(last+1,last+21):
  e=f.by_id(i)
  if e: print(i,e.is_a(),getattr(e,"Name",None))
