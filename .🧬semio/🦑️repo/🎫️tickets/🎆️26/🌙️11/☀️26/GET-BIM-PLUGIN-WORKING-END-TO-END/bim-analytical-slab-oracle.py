import sys
import ifcopenshell

expected = [(6.0,9.0,547.65),(16.0,9.0,547.65),(16.0,17.0,547.65),(6.0,17.0,547.65)]
for path in sys.argv[1:]:
    model=ifcopenshell.open(path)
    member=next(m for m in model.by_type("IfcStructuralSurfaceMember") if m.Name=="sl-a")
    shape=member.Representation.Representations[0]
    assert (shape.RepresentationIdentifier,shape.RepresentationType)==("Reference","Curve3D")
    polyline,=shape.Items
    actual=[tuple(p.Coordinates) for p in polyline.Points]
    assert actual==expected,(path,actual)
    assert member.ObjectType=="slab" and member.PredefinedType=="SHELL"
    changed=actual.copy();changed[0]=(6.,9.,547.66)
    assert changed!=expected
    print(path+": first analytical slab open polyline and SHELL member match")
