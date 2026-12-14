"""🪟️ Verify straight and curved original window host memberships."""
import hashlib,json
from pathlib import Path
import ifcopenshell
root=Path(__file__).parent
v=json.loads((root/'ifc-opening-hosted-row-vectors.json').read_text())
snapshot=json.loads(Path('✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🖼️assets/🏡️house/📸️snapshot.json').read_text())
for c in v['cases']:
    assert sorted(snapshot['openings'])[c['ordinal']]==c['opening'] and sorted(snapshot['walls'])[c['wallOrdinal']]==c['wall']
    row=snapshot['openings'][c['opening']]; assert row['host']==c['wall'] and 'Window' in row['kind']
assert snapshot['openings'][v['cases'][0]['opening']]['host']!=v['cases'][1]['wall']
for capture in json.loads((root/'ground-bay-history.vectors.json').read_text())['captures']:
    path=root/capture['path']; assert hashlib.sha256(path.read_bytes()).hexdigest()==capture['sha256']
    m=ifcopenshell.open(str(path))
    for c in v['cases']:
        relation=m.by_id(c['voidId']); assert relation.RelatedOpeningElement.id()==c['openingId'] and relation.RelatingBuildingElement.id()==c['wallId']
        assert relation.RelatedOpeningElement.Tag==c['opening']
    print(capture['path'],'straight and curved host memberships and wrong-host negative passed')
