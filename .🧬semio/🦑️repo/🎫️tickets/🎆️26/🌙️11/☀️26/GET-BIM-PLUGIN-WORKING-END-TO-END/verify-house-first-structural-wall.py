import json, math
from pathlib import Path
import ifcopenshell
root=Path("✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any")
model=json.loads((root/"🖼️assets/🏡️house/📸️snapshot.json").read_text())
ifc=ifcopenshell.open(str(root/"🧪️tests/🧫️fixtures/🏢️ifc4/🏡️example-house/🏡️example-house.ifc"))
key=min(model["walls"]);assert all(not model[k] or max(model[k])<key for k in ("beams","columns","slabs"))
wall=model["walls"][key]; axis=wall["axis"]["Line"]; storey=model["storeys"][wall["storey"]]; building=model["buildings"][storey["building"]];site=model["sites"][building["site"]]
level=storey["level"]; peers=[s for s in model["storeys"].values() if s["building"]==storey["building"]]
elevation=sum(s["height"] for s in peers if 0<=s["level"]<level) if level>=0 else -sum(s["height"] for s in peers if level<=s["level"]<0)
assert wall["location"]=="Center" and "Roof" in wall["top"]
roof=model["roofs"][wall["top"]["Roof"]["roof"]];assert roof["shape"]["Gable"]["ridge_direction"]==0
ys=[v["point"]["y"] for v in roof["footprint"]]; top=elevation+storey["height"]+roof["base_offset"]+((max(ys)-min(ys))/2+roof["overhang"])*math.tan(roof["shape"]["Gable"]["pitch"])
base=elevation+wall["base_offset"]; thickness=sum(layer["thickness"] for layer in model["wall_types"][wall["wall_type"]]["layers"])
a,b=axis["start"],axis["end"];dx,dy=b["x"]-a["x"],b["y"]-a["y"];length=math.hypot(dx,dy);offset=thickness/2
start=(a["x"]-dy/length*offset,a["y"]+dx/length*offset);end=(b["x"]-dy/length*offset,b["y"]+dx/length*offset)
sin,cos=math.sin(building["rotation"]),math.cos(building["rotation"]);datum=site["elevation"]+building["elevation"]
def world(p,z):return (building["origin"]["x"]+cos*p[0]-sin*p[1],building["origin"]["y"]+sin*p[0]+cos*p[1],z+datum)
points=(world(start,base),world(end,base),world(end,top),world(start,top))
product=next(x for x in ifc.by_type("IfcStructuralSurfaceMember") if x.Name==key)
assert product.Description==key and product.ObjectType=="wall" and product.PredefinedType=="SHELL"
shape=product.Representation.Representations[0];assert shape.RepresentationIdentifier=="Reference" and shape.RepresentationType=="Curve3D"
assert len(shape.Items[0].Points)==4
for actual,expected in zip(shape.Items[0].Points,points):
    assert all(math.isclose(a,b,abs_tol=1e-8) for a,b in zip(actual.Coordinates,expected))
print("IfcOpenShell verified first analytical wall ordering, four world points and attached roof extent")
