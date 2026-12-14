"""🪟️ Verify new window frame loops and reused point rows in pinned IFC captures."""
import hashlib, json
from pathlib import Path
import ifcopenshell
root=Path(__file__).parent
v=json.loads((root/'ifc-window-frame-curves-profile-vectors.json').read_text())
captures=json.loads((root/'ground-bay-history.vectors.json').read_text())['captures']
for capture in captures:
    path=root/capture['path']
    assert hashlib.sha256(path.read_bytes()).hexdigest()==capture['sha256']
    m=ifcopenshell.open(str(path))
    for i,coords in zip(v['points'],v['corners']):
        assert all(abs(a-b)<1e-9 for a,b in zip(m.by_id(i).Coordinates,coords))
    for c in v['cases']:
        outer=m.by_id(c['outer']); inner=m.by_id(c['inner']); profile=m.by_id(c['profile'])
        assert [p.id() for p in outer.Points]==v['points'][:4]+v['points'][:1]
        assert [p.id() for p in inner.Points]==v['points'][4:]+v['points'][4:5]
        assert profile.OuterCurve.id()==outer.id() and [x.id() for x in profile.InnerCurves]==[inner.id()]
        assert c['profile']==c['inner']+1
    assert v['cases'][1]['outer']==v['cases'][1]['placement']+1
    profile=m.by_id(v['cases'][1]['profile'])
    previous=profile.OuterCurve
    profile.OuterCurve=m.by_id(v['cases'][0]['outer'])
    assert profile.OuterCurve.id()!=v['cases'][1]['outer']
    profile.OuterCurve=previous
    print(capture['path'],'window frame loops and wrong-curve negative passed')
