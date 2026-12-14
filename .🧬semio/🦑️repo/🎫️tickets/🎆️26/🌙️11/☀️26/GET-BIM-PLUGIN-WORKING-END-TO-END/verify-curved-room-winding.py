from pathlib import Path
import json, random
import ifcopenshell
from shapely.geometry import Polygon, Point

ticket=Path(__file__).parent
rng=random.Random(27418)
for capture in json.loads((ticket/"ground-bay-history.vectors.json").read_text())["captures"]:
    model=ifcopenshell.open(str(ticket/capture["path"]))
    room=next(s for s in model.by_type("IfcSpace") if s.ObjectType=="sp-b2")
    ring=[p.Coordinates[:2] for p in room.Representation.Representations[0].Items[0].SweptArea.OuterCurve.Points][:-1]
    poly=Polygon(ring)
    assert poly.is_valid and not poly.interiors and len(ring)==907
    checked=0
    for _ in range(512):
        p=(rng.uniform(-1,12),rng.uniform(-1,9))
        if poly.boundary.distance(Point(p))<1e-8:continue
        inside=False
        for a,b in zip(ring,ring[1:]+ring[:1]):
            if (a[1]>p[1])!=(b[1]>p[1]) and p[0]<a[0]+(p[1]-a[1])/(b[1]-a[1])*(b[0]-a[0]):
                inside=not inside
        assert inside==poly.contains(Point(p)),(p,inside)
        checked+=1
    print(capture["path"],"room winding agrees with Shapely",checked)
