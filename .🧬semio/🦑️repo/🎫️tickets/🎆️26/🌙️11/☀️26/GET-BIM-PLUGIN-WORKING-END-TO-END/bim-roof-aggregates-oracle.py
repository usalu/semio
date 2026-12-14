import sys
import ifcopenshell

expected=[("Bay Roof",["rf-bay:layer0","rf-bay:layer1","rf-bay:layer2"]),("Main Roof",["rf-main:layer0","rf-main:layer1","rf-main:layer2","rf-main:layer3","rf-main:layer4"])]
for path in sys.argv[1:]:
 model=ifcopenshell.open(path)
 actual=[(r.RelatingObject.Name,[v.Tag for v in r.RelatedObjects]) for r in model.by_type("IfcRelAggregates") if r.RelatingObject.is_a("IfcRoof")]
 assert actual==expected,(path,actual)
 print(path+": roof aggregates and ordered layers match")
