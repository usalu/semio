import sys
import ifcopenshell

names=["Height","GrossFloorArea","NetFloorArea","GrossVolume","GrossPerimeter","GrossWallArea","NetWallArea","NetCeilingArea"]
keys=["sp-g4","sp-g5","sp-u1","sp-u2","sp-u3","sp-u4"]
previous=None
for path in sys.argv[1:]:
    model=ifcopenshell.open(path);out=[]
    for key in keys:
        room=next(s for s in model.by_type("IfcSpace") if s.ObjectType==key)
        qset=next(r.RelatingPropertyDefinition for r in room.IsDefinedBy if r.is_a("IfcRelDefinesByProperties") and r.RelatingPropertyDefinition.is_a("IfcElementQuantity") and r.RelatingPropertyDefinition.Name=="Qto_SpaceBaseQuantities")
        rows=qset.Quantities
        assert [q.Name for q in rows]==names
        out.append((key,room.id(),qset.id(),[q[3] for q in rows]))
    if previous is not None:assert out==previous
    previous=out
    for row in out:print(path,*row)
