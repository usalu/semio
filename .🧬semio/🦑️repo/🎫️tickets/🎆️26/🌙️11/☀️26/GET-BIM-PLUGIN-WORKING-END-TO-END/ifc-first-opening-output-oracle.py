#!/usr/bin/env python3
"""🚪️ Verify first opening shape, product and void relationship."""
from pathlib import Path
import hashlib,json
import ifcopenshell
r=Path(__file__).parent
v=json.loads((r/"ifc-first-opening-output-vectors.json").read_text())
p=r/"🗑️generated/acceptance-1796803866284-2d4b3063/Family-House.ifc"
assert hashlib.sha256(p.read_bytes()).hexdigest()==v["sha256"]
d=ifcopenshell.open(str(p))
s=d.by_id(v["shape"]); assert s.is_a("IfcShapeRepresentation") and s.ContextOfItems.id()==v["body_context"] and s.RepresentationIdentifier=="Body" and s.RepresentationType=="SweptSolid" and [x.id() for x in s.Items]==[v["extrusion"]]
df=d.by_id(v["definition"]); assert df.is_a("IfcProductDefinitionShape") and [x.id() for x in df.Representations]==[v["shape"]]
o=d.by_id(v["product"]); assert o.is_a("IfcOpeningElement") and o.GlobalId==v["product_guid"] and o.Tag==v["key"] and o.ObjectPlacement.id()==v["placement"] and o.Representation.id()==v["definition"]
link=d.by_id(v["void"]); assert link.is_a("IfcRelVoidsElement") and link.GlobalId==v["void_guid"] and [link.RelatingBuildingElement.id(),link.RelatedOpeningElement.id()]==[v["host"],v["product"]]
print("verified opening shape, product and void link")
