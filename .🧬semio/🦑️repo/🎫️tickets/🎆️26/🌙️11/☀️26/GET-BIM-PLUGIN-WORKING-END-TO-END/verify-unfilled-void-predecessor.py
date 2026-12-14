"""🕳️ Check the unfilled authored void and its next opening in pinned IFC captures."""
import hashlib,json
from pathlib import Path
import ifcopenshell
root=Path(__file__).parent
v=json.loads((root/'ifc-unfilled-void-predecessor-vectors.json').read_text())
snapshot=json.loads(Path('✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🖼️assets/🏡️house/📸️snapshot.json').read_text())
keys=sorted(snapshot['openings'])
assert keys[v['index']]==v['opening'] and keys[v['nextIndex']]==v['next'] and v['index']+1==v['nextIndex']
assert 'Void' in snapshot['openings'][v['opening']]['kind'] and 'Void' not in snapshot['openings'][keys[v['index']-1]]['kind']
for capture in json.loads((root/'ground-bay-history.vectors.json').read_text())['captures']:
    path=root/capture['path']; assert hashlib.sha256(path.read_bytes()).hexdigest()==capture['sha256']
    m=ifcopenshell.open(str(path)); opening=m.by_id(v['product']); relation=m.by_id(v['void']); point=m.by_id(v['nextPoint']); axis=m.by_id(v['nextAxis']); place=m.by_id(v['nextPlacement'])
    assert opening.Tag==v['opening'] and relation.RelatedOpeningElement.id()==opening.id()
    assert all(r.RelatingOpeningElement.id()!=opening.id() for r in m.by_type('IfcRelFillsElement'))
    assert v['nextPoint']==v['void']+1 and v['nextAxis']==v['nextPoint']+1 and v['nextPlacement']==v['nextAxis']+1
    assert all(abs(a-b)<1e-9 for a,b in zip(point.Coordinates,v['anchor'])) and axis.Location.id()==point.id() and place.RelativePlacement.id()==axis.id()
    print(capture['path'],'unfilled void and wrong-kind negative passed')
