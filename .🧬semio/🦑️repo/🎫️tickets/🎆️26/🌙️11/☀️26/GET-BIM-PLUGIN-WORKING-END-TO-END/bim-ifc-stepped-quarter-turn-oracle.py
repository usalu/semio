import hashlib
from pathlib import Path
import ifcopenshell
import ifcopenshell.geom
import ifcopenshell.validate
import ifcopenshell.util.shape

path=Path(__file__).with_name("ifc-stepped-quarter-turn.ifc")
print("SHA256",hashlib.sha256(path.read_bytes()).hexdigest())
model=ifcopenshell.open(str(path))
log=ifcopenshell.validate.json_logger()
ifcopenshell.validate.validate(model,log)
assert not log.statements,log.statements
stair=model.by_guid("0000000000000000000500")
parts=stair.IsDecomposedBy[0].RelatedObjects
assert len(parts)==3 and stair.PredefinedType=="QUARTER_TURN_STAIR"
settings=ifcopenshell.geom.settings()
settings.set(settings.USE_WORLD_COORDS,True)
def points(part):
    shape=ifcopenshell.geom.create_shape(settings,part)
    expected_volume = 0.04 if part.is_a("IfcSlab") else 3 * .32 * 1. * .04
    assert abs(ifcopenshell.util.shape.get_volume(shape.geometry) - expected_volume) < 1e-8
    assert len(part.Representation.Representations[0].Items) == (1 if part.is_a("IfcSlab") else 3)
    v=shape.geometry.verts
    return list(zip(v[::3],v[1::3],v[2::3]))
def box(points):
    return tuple((min(p[i] for p in points),max(p[i] for p in points)) for i in range(3))
def check(actual,expected):
    for (a,b),(c,d) in zip(actual,expected):
        assert abs(a-c)<1e-8 and abs(b-d)<1e-8,(actual,expected)
a,b,c=[points(part) for part in parts]
check(box(a),((0,.96),(-.5,.5),(.11,.45)))
check(box(b),((.96,1.96),(-.5,.5),(.56,.6)))
check(box(c),((.96,1.96),(.5,1.46),(.71,1.05)))
for n in range(3):
    low=(n+1)*.15-.04
    subset=[p for p in a if low-1e-8<=p[2]<=(n+1)*.15+1e-8]
    check(box(subset),((n*.32,(n+1)*.32),(-.5,.5),(low,(n+1)*.15)))
    low+=.6
    subset=[p for p in c if low-1e-8<=p[2]<=low+.04+1e-8]
    check(box(subset),((.96,1.96),(.5+n*.32,.5+(n+1)*.32),(low,low+.04)))
print("IFC4 valid: 6 individual tread boxes and one landing match native LTurn coordinates")
