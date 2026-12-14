"""🪟️ Verify the original and reused glazing solid inputs."""
import hashlib,json
from pathlib import Path
import ifcopenshell
root=Path(__file__).parent
v=json.loads((root/'ifc-window-glazing-solid-vectors.json').read_text())
for capture in json.loads((root/'ground-bay-history.vectors.json').read_text())['captures']:
    path=root/capture['path']
    assert hashlib.sha256(path.read_bytes()).hexdigest()==capture['sha256']
    m=ifcopenshell.open(str(path))
    for case in v['cases']:
        solid=m.by_id(case['solid']); position=solid.Position
        assert (solid.SweptArea.id(),position.id(),position.Location.id(),solid.ExtrudedDirection.id())==(case['rectangle'],case['axis'],case['datum'],case['up'])
        assert abs(solid.Depth-case['depth'])<1e-9 and abs(position.Location.Coordinates[2]-case['z'])<1e-9
    assert v['cases'][1]['solid']==v['cases'][1]['rectangle']+1
    solid=m.by_id(v['cases'][1]['solid']); old=solid.Depth; solid.Depth=old+0.1
    assert abs(solid.Depth-v['cases'][1]['depth'])>1e-9
    solid.Depth=old
    print(capture['path'],'glazing solid reuse and wrong-depth negative passed')
