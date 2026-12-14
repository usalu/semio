"""🪟️ Verify the original and reused glazing rectangle inputs."""
import hashlib,json
from pathlib import Path
import ifcopenshell
root=Path(__file__).parent
v=json.loads((root/'ifc-window-glazing-rectangle-vectors.json').read_text())
for capture in json.loads((root/'ground-bay-history.vectors.json').read_text())['captures']:
    path=root/capture['path']
    assert hashlib.sha256(path.read_bytes()).hexdigest()==capture['sha256']
    m=ifcopenshell.open(str(path))
    for case in v['cases']:
        rect=m.by_id(case['rectangle']); axis=rect.Position; point=axis.Location
        assert axis.id()==case['axis'] and point.id()==case['center']
        assert all(abs(a-b)<1e-9 for a,b in zip(point.Coordinates,v['center']))
        assert all(abs(a-b)<1e-9 for a,b in zip([rect.XDim,rect.YDim],v['size']))
    assert v['cases'][1]['rectangle']==v['cases'][1]['frame']+1
    rect=m.by_id(v['cases'][1]['rectangle']); old=rect.XDim; rect.XDim=old+0.1
    assert abs(rect.XDim-v['size'][0])>1e-9
    rect.XDim=old
    print(capture['path'],'glazing rectangle reuse and wrong-width negative passed')
