import json
import sys
from pathlib import Path
import ifcopenshell

expected=json.loads(Path(sys.argv[1]).read_text())
for path in sys.argv[2:]:
 model=ifcopenshell.open(path)
 row=next(x for x in model.by_type("IfcRelContainedInSpatialStructure") if x.GlobalId==expected["guid"])
 assert row.RelatingStructure.id()==expected["host"]
 actual=[x.id() for x in row.RelatedElements]
 assert actual==expected["children"]
 assert len(actual)==60 and actual!=list(reversed(actual))
 print(path+": 60 ordered ground containment references match")
