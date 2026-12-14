"""🪟️ Verify typed frame extrusion reuse in pinned IFC captures."""
import hashlib,json
from pathlib import Path
import ifcopenshell
root=Path(__file__).parent
v=json.loads((root/'ifc-window-frame-solid-vectors.json').read_text())
captures=json.loads((root/'ground-bay-history.vectors.json').read_text())['captures']
for capture in captures:
    path=root/capture['path']
    assert hashlib.sha256(path.read_bytes()).hexdigest()==capture['sha256']
    m=ifcopenshell.open(str(path))
    for case in v['cases']:
        solid=m.by_id(case['solid'])
        assert solid.SweptArea.id()==case['profile'] and solid.Position.id()==case['axis'] and solid.ExtrudedDirection.id()==case['up']
        assert abs(solid.Depth-case['depth'])<1e-9 and abs(solid.Position.Location.Coordinates[2]-case['z'])<1e-9
        assert case['solid']==case['profile']+1
    solid=m.by_id(v['cases'][0]['solid'])
    previous=solid.Position
    solid.Position=m.by_id(2)
    assert solid.Position.id()!=v['cases'][0]['axis']
    solid.Position=previous
    print(capture['path'],'window frame extrusion and wrong-axis negative passed')
