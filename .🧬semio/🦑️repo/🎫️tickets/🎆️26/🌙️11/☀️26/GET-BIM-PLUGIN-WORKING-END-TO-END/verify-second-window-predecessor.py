"""🪟️ Verify the next source-ordered window follows the committed window fill."""
import hashlib,json
from pathlib import Path
import ifcopenshell
root=Path(__file__).parent
v=json.loads((root/'ifc-second-window-predecessor-vectors.json').read_text())
snapshot=json.loads(Path('✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🖼️assets/🏡️house/📸️snapshot.json').read_text())
assert sorted(snapshot['openings'])[v['previousIndex']]==v['previousOpening']
assert sorted(snapshot['openings'])[v['openingIndex']]==v['opening']
assert sorted(snapshot['walls'])[v['wallIndex']]==v['wall']
assert v['previousIndex']+1==v['openingIndex'] and snapshot['openings'][v['opening']]['host']==v['wall']
for capture in json.loads((root/'ground-bay-history.vectors.json').read_text())['captures']:
    path=root/capture['path']
    assert hashlib.sha256(path.read_bytes()).hexdigest()==capture['sha256']
    m=ifcopenshell.open(str(path)); fill=m.by_id(v['fill']); point=m.by_id(v['point']); axis=m.by_id(v['axis']); placement=m.by_id(v['placement'])
    assert fill.RelatingOpeningElement.Tag==v['previousOpening'] and fill.RelatedBuildingElement.is_a('IfcWindow')
    assert v['point']==v['fill']+1 and v['axis']==v['point']+1 and v['placement']==v['axis']+1
    assert all(abs(a-b)<1e-9 for a,b in zip(point.Coordinates,v['anchor']))
    assert (axis.Location.id(),axis.Axis.id(),axis.RefDirection.id())==(v['point'],v['up'],v['direction'])
    assert (placement.PlacementRelTo.id(),placement.RelativePlacement.id())==(v['hostPlacement'],v['axis'])
    assert v['previousIndex']+1!=v['openingIndex']+1
    print(capture['path'],'second window predecessor and wrong-ordinal negative passed')
