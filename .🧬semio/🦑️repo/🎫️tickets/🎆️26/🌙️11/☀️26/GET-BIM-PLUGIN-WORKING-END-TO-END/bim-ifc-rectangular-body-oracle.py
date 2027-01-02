import math
from pathlib import Path
import ifcopenshell
import ifcopenshell.geom
import ifcopenshell.util.placement
import ifcopenshell.validate

source = Path(__file__).with_name("ifc-stepped-quarter-turn.ifc").read_text()
def frame_ok(placement):
    try:
        matrix=ifcopenshell.util.placement.get_axis2placement(placement)
        return all(math.isfinite(float(x)) for row in matrix for x in row)
    except (AttributeError,TypeError,ValueError,IndexError):
        return False

def decode(product):
    if not product.ObjectPlacement or not product.Representation:
        return None
    try:
        world=ifcopenshell.util.placement.get_local_placement(product.ObjectPlacement)
        if not all(math.isfinite(float(x)) for row in world for x in row): return None
    except (AttributeError,TypeError,ValueError,IndexError,RecursionError): return None
    bodies=[x for x in product.Representation.Representations if x.is_a("IfcShapeRepresentation") and x.RepresentationIdentifier=="Body"]
    if len(bodies)!=1 or bodies[0].RepresentationType!="SweptSolid" or not bodies[0].Items:return None
    for solid in bodies[0].Items:
        if not solid.is_a("IfcExtrudedAreaSolid") or not solid.SweptArea.is_a("IfcRectangleProfileDef"):return None
        if solid.Position and not frame_ok(solid.Position):return None
        profile=solid.SweptArea
        if profile.Position and not frame_ok(profile.Position):return None
        try:
            values=[solid.Depth,profile.XDim,profile.YDim,*solid.ExtrudedDirection.DirectionRatios]
            magnitude=math.hypot(*values[3:])
            if not all(math.isfinite(x) for x in values) or min(values[:3])<=0 or magnitude<=1e-12:return None
        except (AttributeError,TypeError,ValueError):return None
    return len(bodies[0].Items)

model=ifcopenshell.file.from_string(source)
flight=model.by_guid("0000000000000000000501")
landing=model.by_guid("0000000000000000000503")
assert decode(flight)==3
assert decode(landing)==1
settings=ifcopenshell.geom.settings()
settings.set(settings.USE_WORLD_COORDS,True)
for product in (flight,landing):
    shape=ifcopenshell.geom.create_shape(settings,product)
    assert len(shape.geometry.verts)>0

rep=flight.Representation.Representations[0]
rep.RepresentationType="Brep"
assert decode(flight) is None
rep.RepresentationType="SweptSolid"
rep.Items[0].SweptArea.XDim=0.
assert decode(flight) is None
def fresh():
    model=ifcopenshell.file.from_string(source)
    product=model.by_guid("0000000000000000000501")
    return model,product,product.Representation.Representations[0]

model,product,rep=fresh()
product.Representation.Representations=(rep,rep)
assert decode(product) is None
model,product,rep=fresh()
rep.Items=(*rep.Items,model.create_entity("IfcCartesianPoint",(1.,2.,3.)))
assert decode(product) is None
model,product,rep=fresh()
rep.Items[0].ExtrudedDirection.DirectionRatios=(0.,0.,0.)
assert decode(product) is None
model,product,rep=fresh()
rep.Items[0].Position.Axis=model.create_entity("IfcDirection",(1.,0.,0.))
rep.Items[0].Position.RefDirection=model.create_entity("IfcDirection",(1.,0.,0.))
assert decode(product) is None
model,product,rep=fresh()
product.ObjectPlacement.PlacementRelTo=product.ObjectPlacement
assert decode(product) is None
print("IfcOpenShell confirms three treads and one landing, geometry and seven invalid representation, item, frame or placement cases")

