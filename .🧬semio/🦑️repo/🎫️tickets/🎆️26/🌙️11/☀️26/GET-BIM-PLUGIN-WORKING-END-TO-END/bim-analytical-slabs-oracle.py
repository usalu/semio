import sys
import ifcopenshell

expected = {
 "sl-a": [(6.,9.,547.65),(16.,9.,547.65),(16.,17.,547.65),(6.,17.,547.65)],
 "sl-b": [(6.,9.,539.455),(16.,9.,539.455),(16.,10.,539.455),(16.,13.,539.455),(16.,17.,539.455),(6.,17.,539.455)],
 "sl-g": [(6.,9.,542.15),(16.,9.,542.15),(16.,10.,542.15),(16.,13.,542.15),(16.,17.,542.15),(6.,17.,542.15)],
 "sl-u": [(6.,9.,544.95),(16.,9.,544.95),(16.,10.,544.95),(16.,13.,544.95),(16.,17.,544.95),(6.,17.,544.95)],
}
for path in sys.argv[1:]:
 model=ifcopenshell.open(path)
 members=[m for m in model.by_type("IfcStructuralSurfaceMember") if m.ObjectType=="slab"]
 assert [m.Name for m in members]==list(expected)
 for member in members:
  shape,=member.Representation.Representations
  assert (shape.RepresentationIdentifier,shape.RepresentationType,member.PredefinedType)==("Reference","Curve3D","SHELL")
  polyline,=shape.Items
  actual=[tuple(p.Coordinates) for p in polyline.Points]
  assert actual==expected[member.Name],(path,member.Name,actual)
 print(path+": all four analytical slab polylines match")
