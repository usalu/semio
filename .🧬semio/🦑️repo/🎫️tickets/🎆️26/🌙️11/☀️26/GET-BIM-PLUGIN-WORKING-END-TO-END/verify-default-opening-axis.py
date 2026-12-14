"""🧭️ Verify synthetic unjoined opening default axes using IFC placements."""
import json
from pathlib import Path
import ifcopenshell
import ifcopenshell.util.placement
root=Path(__file__).parent
v=json.loads((root/'ifc-default-opening-axis-vectors.json').read_text())
m=ifcopenshell.file(schema='IFC4')
hp=m.createIfcCartesianPoint([float(x) for x in v['host']['placement']]); ha=m.createIfcAxis2Placement3D(hp,None,None); host=m.createIfcLocalPlacement(None,ha)
assert v['host']['unjoined']
for c in v['cases']:
    assert c['anchor']==[c['offset'],c['centreY'],c['sill']]
    p=m.createIfcCartesianPoint([float(x) for x in c['anchor']]); a=m.createIfcAxis2Placement3D(p,None,None); place=m.createIfcLocalPlacement(host,a)
    assert a.Axis is None and a.RefDirection is None
    mat=ifcopenshell.util.placement.get_local_placement(place)
    assert all(abs(mat[i][3]-c['world'][i])<1e-9 for i in range(3))
    assert all(abs(mat[i][j]-(1.0 if i==j else 0.0))<1e-9 for i in range(3) for j in range(3))
    explicit=m.createIfcDirection([1.,0.,0.]); a.RefDirection=explicit
    assert a.RefDirection is not None
    a.RefDirection=None
print('synthetic door and window default axes and explicit-direction negative passed')
