import sys
import json
import math
from pathlib import Path
import ifcopenshell
root=Path("✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any")
model=json.loads((root/"🖼️assets/🏡️house/📸️snapshot.json").read_text())
ifc = ifcopenshell.open(sys.argv[1]) if len(sys.argv)>1 else ifcopenshell.open(str(root/"🧪️tests/🧫️fixtures/🏢️ifc4/🏡️example-house/🏡️example-house.ifc"))
products={x.Name:x for x in ifc.by_type("IfcAnnotation")}
for key,leader in model["leaders"].items():
    product=products[key]
    path,mark,text=product.Representation.Representations[0].Items
    tip,end=(point.Coordinates for point in path.Points)
    dx,dy=leader["offset"]["x"],leader["offset"]["y"]
    assert all(math.isclose(a,b,abs_tol=1e-8) for a,b in zip(end,(tip[0]+dx,tip[1]+dy)))
    style=model["annotation_styles"][leader["style"]]
    assert style["terminator"]=="Tick"
    length=math.hypot(dx,dy); x,y=dx/length,dy/length
    sx,sy=(x-y)/math.sqrt(2),(x+y)/math.sqrt(2);h=style["mark_size"]/2
    expected=((tip[0]-sx*h,tip[1]-sy*h),(tip[0]+sx*h,tip[1]+sy*h))
    for point, coordinates in zip(mark.Points,expected):
        assert all(math.isclose(a,b,abs_tol=1e-8) for a,b in zip(point.Coordinates,coordinates))
    assert text.Literal==leader["text"] and product.Description==leader["text"]
    assert all(math.isclose(a,b,abs_tol=1e-8) for a,b in zip(text.Placement.Location.Coordinates,end))
    assert math.isclose(text.Extent.SizeInX,len(leader["text"])*style["text_height"]*0.55,abs_tol=1e-8)
print("IfcOpenShell verified leader offset, tick and text; joined-face anchor remains independently unresolved")
