import json, math
from pathlib import Path
import ifcopenshell
root=Path("✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any")
model=json.loads((root/"🖼️assets/🏡️house/📸️snapshot.json").read_text())
ifc=ifcopenshell.open(str(root/"🧪️tests/🧫️fixtures/🏢️ifc4/🏡️example-house/🏡️example-house.ifc"))
beam=min(model["beams"]);key=min(model["columns"])
assert beam<key and all(not model[family] or key<min(model[family]) for family in ("slabs","walls"))
assert all(key<other for other in model["beams"] if other!=beam)
column=model["columns"][key];storey=model["storeys"][column["storey"]];building=model["buildings"][storey["building"]];site=model["sites"][building["site"]]
level=storey["level"];peers=[s for s in model["storeys"].values() if s["building"]==storey["building"]]
elevation=sum(s["height"] for s in peers if 0<=s["level"]<level) if level>=0 else -sum(s["height"] for s in peers if level<=s["level"]<0)
base=elevation+column["base_offset"];top=elevation+storey["height"]+column["top"]["StoreyTop"]["offset"]
sin,cos=math.sin(building["rotation"]),math.cos(building["rotation"]);p=column["position"]
x=building["origin"]["x"]+cos*p["x"]-sin*p["y"];y=building["origin"]["y"]+sin*p["x"]+cos*p["y"]
datum=site["elevation"]+building["elevation"];points=((x,y,base+datum),(x,y,top+datum))
product=next(x for x in ifc.by_type("IfcStructuralCurveMember") if x.Name==key)
assert product.Description==key and product.ObjectType=="column" and product.PredefinedType=="RIGID_JOINED_MEMBER"
shape=product.Representation.Representations[0]
assert shape.RepresentationIdentifier=="Reference" and shape.RepresentationType=="Curve3D"
for actual,expected in zip(shape.Items[0].Points,points):
    assert all(math.isclose(a,b,abs_tol=1e-8) for a,b in zip(actual.Coordinates,expected))
assert tuple(product.Axis.DirectionRatios)==(0.0,0.0,1.0)
print("IfcOpenShell verified second analytical column source, world points and member shape")
