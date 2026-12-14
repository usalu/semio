"""🧭️ Verify centered frame datums with IFC geometry and the pinned Bay window."""
import hashlib,json
from pathlib import Path
import ifcopenshell
root=Path(__file__).parent
v=json.loads((root/'ifc-window-frame-datum-flexible-vectors.json').read_text())
m=ifcopenshell.file(schema='IFC4')
p2=m.createIfcCartesianPoint([0.,0.]); a2=m.createIfcAxis2Placement2D(p2,None); profile=m.createIfcRectangleProfileDef('AREA',None,a2,1.,1.); up=m.createIfcDirection([0.,0.,1.])
for case in v['cases']:
    assert case['z']==-case['depth']/2
    point=m.createIfcCartesianPoint([0.,0.,case['z']]); axis=m.createIfcAxis2Placement3D(point,None,None)
    solid=m.createIfcExtrudedAreaSolid(profile,axis,up,case['depth'])
    assert solid.Position.Location.Coordinates[2]==case['z'] and solid.Depth==case['depth']
assert v['cases'][1]['z'] != v['cases'][0]['z']
for capture in json.loads((root/'ground-bay-history.vectors.json').read_text())['captures']:
    path=root/capture['path']; assert hashlib.sha256(path.read_bytes()).hexdigest()==capture['sha256']
    model=ifcopenshell.open(str(path)); solid=model.by_id(v['house']['solid'])
    assert solid.Position.id()==v['house']['axis'] and abs(solid.Depth-v['house']['depth'])<1e-9 and abs(solid.Position.Location.Coordinates[2]-v['house']['z'])<1e-9
    print(capture['path'],'window frame datum vectors passed')
