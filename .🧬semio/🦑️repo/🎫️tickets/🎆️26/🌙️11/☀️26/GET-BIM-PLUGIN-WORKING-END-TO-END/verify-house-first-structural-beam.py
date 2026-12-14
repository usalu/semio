import json, math
from pathlib import Path
import ifcopenshell
root=Path("✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any")
model=json.loads((root/"🖼️assets/🏡️house/📸️snapshot.json").read_text())
ifc=ifcopenshell.open(str(root/"🧪️tests/🧫️fixtures/🏢️ifc4/🏡️example-house/🏡️example-house.ifc"))
key=min(model["beams"])
assert all(not model[family] or key < min(model[family]) for family in ("columns","slabs","walls"))
beam=model["beams"][key];axis=beam["axis"]["Line"]; storey=model["storeys"][beam["storey"]]; building=model["buildings"][storey["building"]];site=model["sites"][building["site"]]
level=storey["level"]; peers=[s for s in model["storeys"].values() if s["building"]==storey["building"]]
elevation=sum(s["height"] for s in peers if 0<=s["level"]<level) if level>=0 else -sum(s["height"] for s in peers if level<=s["level"]<0)
top=elevation+storey["height"]+beam["top_offset"];depth=model["beam_types"][beam["beam_type"]]["profile"]["IShape"]["depth"]
rotation=building["rotation"];sin,cos=math.sin(rotation),math.cos(rotation)
points=[]
for pt in (axis["start"],axis["end"]):
    points.append((building["origin"]["x"]+cos*pt["x"]-sin*pt["y"],building["origin"]["y"]+sin*pt["x"]+cos*pt["y"],site["elevation"]+building["elevation"]+top-depth/2))
product=next(x for x in ifc.by_type("IfcStructuralCurveMember") if x.Name==key)
assert product.Description==key and product.ObjectType=="beam" and product.PredefinedType=="RIGID_JOINED_MEMBER"
shape=product.Representation.Representations[0]
assert shape.RepresentationIdentifier=="Reference" and shape.RepresentationType=="Curve3D"
for actual,expected in zip(shape.Items[0].Points,points):
    assert all(math.isclose(a,b,abs_tol=1e-8) for a,b in zip(actual.Coordinates,expected))
assert tuple(product.Axis.DirectionRatios)==(0.0,0.0,1.0)
print("IfcOpenShell verified first analytical beam source, world points and member shape")
