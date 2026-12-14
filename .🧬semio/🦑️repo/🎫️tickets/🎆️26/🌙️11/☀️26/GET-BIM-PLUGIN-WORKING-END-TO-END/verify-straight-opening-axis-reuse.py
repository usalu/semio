"""🧭️ Verify reused straight opening axes in two pinned House captures."""
import hashlib,json
from pathlib import Path
import ifcopenshell
root=Path(__file__).parent
v=json.loads((root/'ifc-straight-opening-axis-reuse-vectors.json').read_text())
for capture in json.loads((root/'ground-bay-history.vectors.json').read_text())['captures']:
    path=root/capture['path']
    assert hashlib.sha256(path.read_bytes()).hexdigest()==capture['sha256']
    m=ifcopenshell.open(str(path))
    for case in v['cases']:
        first=m.by_id(case['firstPlacement']); again=m.by_id(case['againPlacement']); axis=again.RelativePlacement
        assert first.RelativePlacement.id()==axis.id()==case['axis'] and axis.Location.id()==case['point']
        assert again.PlacementRelTo.id()!=first.PlacementRelTo.id() and case['axis']<case['againPlacement']
        assert m.by_id(case['againPlacement']-1).is_a('IfcRelFillsElement')
    case=v['cases'][0]; again=m.by_id(case['againPlacement']); old=again.RelativePlacement; again.RelativePlacement=m.by_id(v['cases'][1]['axis'])
    assert again.RelativePlacement.id()!=case['axis']; again.RelativePlacement=old
    print(capture['path'],'straight opening axis reuse and wrong-axis negative passed')
