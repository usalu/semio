"""🧭️ Verify every pinned House opening placement axis in both IFC captures."""
import hashlib,json
from pathlib import Path
from collections import Counter
import ifcopenshell
root=Path(__file__).parent
v=json.loads((root/'ifc-house-opening-axis-inventory-vectors.json').read_text())
snap_path=Path('✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🖼️assets/🏡️house/📸️snapshot.json')
assert hashlib.sha256(snap_path.read_bytes()).hexdigest()==v['snapshotSha256']
snapshot=json.loads(snap_path.read_text()); counts=Counter()
assert len(v['openings'])==len(snapshot['openings'])==35
for c in v['openings']:
    o=snapshot['openings'][c['key']]; wall=snapshot['walls'][o['host']]
    counts[next(iter(o['kind']))+'/'+next(iter(wall['axis']))]+=1
assert dict(counts)==v['counts']
for capture in json.loads((root/'ground-bay-history.vectors.json').read_text())['captures']:
    path=root/capture['path']; assert hashlib.sha256(path.read_bytes()).hexdigest()==capture['sha256']
    m=ifcopenshell.open(str(path))
    for c in v['openings']:
        opening=m.by_id(c['opening']); place=opening.ObjectPlacement; axis=place.RelativePlacement
        assert opening.Tag==c['key'] and place.id()==c['placement'] and axis.id()==c['axis']
        assert axis.Axis is not None and axis.RefDirection is not None
    print(capture['path'],'all authored opening axes explicit')
