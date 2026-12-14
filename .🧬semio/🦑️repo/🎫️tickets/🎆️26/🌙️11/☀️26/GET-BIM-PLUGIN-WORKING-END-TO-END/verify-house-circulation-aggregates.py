import json
from pathlib import Path
import ifcopenshell
root=Path("✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any")
model=json.loads((root/"🖼️assets/🏡️house/📸️snapshot.json").read_text())
ifc=ifcopenshell.open(str(root/"🧪️tests/🧫️fixtures/🏢️ifc4/🏡️example-house/🏡️example-house.ifc"))
rels=[r for r in ifc.by_type("IfcRelAggregates") if r.RelatingObject.is_a() in ("IfcStair","IfcRailing","IfcRamp")]
expected=[]
for family in ("stairs","railings","ramps"):
    for key in sorted(model[family]):
        matches=[r for r in rels if r.RelatingObject.Tag==key]
        if matches: expected.append((family,key,matches[0]))
assert len(expected)==5
assert [r.id() for _,_,r in expected]==list(range(4126,4131))
for family,key,relation in expected:
    parts=relation.RelatedObjects
    assert all(p.Tag.startswith(key+":") for p in parts)
    if family=="stairs":
        count=1 if model[family][key]["flight"]=="Straight" else 2
        assert [p.is_a() for p in parts]==["IfcStairFlight"]*count+["IfcMember"]
    elif family=="railings":
        assert all(p.is_a() in ("IfcMember","IfcPlate") for p in parts)
    else:
        assert [p.is_a() for p in parts]==["IfcRampFlight"]*2+["IfcSlab"]*3
print("IfcOpenShell verified",len(expected),"ordered stair, railing and ramp aggregates")
