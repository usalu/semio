"""🚪️ Verify two original straight-door sources against captured IFC geometry."""
import hashlib,json
from pathlib import Path
import ifcopenshell
root=Path(__file__).parent
v=json.loads((root/'ifc-door-source-ordinal-vectors.json').read_text())
snapshot=json.loads(Path('✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🖼️assets/🏡️house/📸️snapshot.json').read_text())
for c in v['cases']:
    assert sorted(snapshot['openings'])[c['ordinal']]==c['opening'] and sorted(snapshot['walls'])[c['wallOrdinal']]==c['wall']
    row=snapshot['openings'][c['opening']]; assert row['host']==c['wall'] and row['kind']['Door']['door_type']==c['type']
    assert abs(snapshot['door_types'][c['type']]['width']-c['width'])<1e-9 and abs(snapshot['door_types'][c['type']]['height']-c['height'])<1e-9
assert snapshot['openings'][v['cases'][1]['opening']]['host']!=v['cases'][0]['wall']
for capture in json.loads((root/'ground-bay-history.vectors.json').read_text())['captures']:
    path=root/capture['path']; assert hashlib.sha256(path.read_bytes()).hexdigest()==capture['sha256']
    m=ifcopenshell.open(str(path))
    for c in v['cases']:
        opening=m.by_id(c['product']); relation=m.by_id(c['void']); solid=m.by_id(c['body']); rect=solid.SweptArea
        assert opening.Tag==c['opening'] and relation.RelatedOpeningElement.id()==opening.id()
        assert all(abs(a-b)<1e-9 for a,b in zip(opening.ObjectPlacement.RelativePlacement.Location.Coordinates,c['anchor']))
        assert abs(rect.XDim-c['width'])<1e-9 and abs(rect.YDim-c['thickness'])<1e-9 and abs(solid.Depth-c['height'])<1e-9
    print(capture['path'],'two door sources and wrong-host negative passed')
