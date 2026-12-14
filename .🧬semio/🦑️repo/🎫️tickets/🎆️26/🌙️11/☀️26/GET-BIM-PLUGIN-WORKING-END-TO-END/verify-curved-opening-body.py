"""🌀️ Compare straight and curved-host opening bodies in pinned IFC captures."""
import hashlib,json
from pathlib import Path
import ifcopenshell
root=Path(__file__).parent
v=json.loads((root/'ifc-curved-opening-body-vectors.json').read_text())
for capture in json.loads((root/'ground-bay-history.vectors.json').read_text())['captures']:
    path=root/capture['path']; assert hashlib.sha256(path.read_bytes()).hexdigest()==capture['sha256']
    m=ifcopenshell.open(str(path))
    for c in v['cases']:
        rect=m.by_id(c['rectangle']); extrusion=m.by_id(c['extrusion']); shape=m.by_id(c['shape']); definition=m.by_id(c['definition'])
        assert rect.Position.id()==v['profileAxis'] and abs(rect.XDim-c['width'])<1e-9 and abs(rect.YDim-c['thickness'])<1e-9
        assert (extrusion.SweptArea.id(),extrusion.Position.id(),extrusion.ExtrudedDirection.id())==(c['rectangle'],v['origin'],v['up']) and abs(extrusion.Depth-c['height'])<1e-9
        assert [x.id() for x in shape.Items]==[c['extrusion']] and [x.id() for x in definition.Representations]==[c['shape']]
        assert c['rectangle']==c['placement']+1 and c['extrusion']==c['rectangle']+1
    extrusion=m.by_id(v['cases'][1]['extrusion']); old=extrusion.Depth; extrusion.Depth=old+0.1
    assert abs(extrusion.Depth-v['cases'][1]['height'])>1e-9; extrusion.Depth=old
    print(capture['path'],'curved opening body and wrong-depth negative passed')
