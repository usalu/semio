from random import Random
from shapely.geometry import MultiPoint, Polygon, box

def clipped_pair(a,b,bound,sign):
    sa,sb=sign*(a[0]-bound),sign*(b[0]-bound)
    if sa>=0: yield a
    if (sa>=0)!=(sb>=0):
        weight=sa/(sa-sb)
        yield tuple(x+(y-x)*weight for x,y in zip(a,b))

def pairs(points):
    return zip(points,points[1:]+points[:1])

def bulk(points,lo,hi):
    low=[p for a,b in pairs(points) for p in clipped_pair(a,b,lo,1)]
    return [p for a,b in pairs(low) for p in clipped_pair(a,b,hi,-1)]

def stream(points,lo,hi):
    first=last=None; out=[]
    for a,b in pairs(points):
        for p in clipped_pair(a,b,lo,1):
            if last is None: first=p
            else: out.extend(clipped_pair(last,p,hi,-1))
            last=p
    if last is not None: out.extend(clipped_pair(last,first,hi,-1))
    return out

rng=Random(318)
for _ in range(500):
    poly=MultiPoint([(rng.uniform(-20,20),rng.uniform(-20,20)) for j in range(12)]).convex_hull
    points=list(poly.exterior.coords)[:-1]
    lo,hi=sorted([rng.uniform(-25,25),rng.uniform(-25,25)])
    result=stream(points,lo,hi)
    assert result==bulk(points,lo,hi)
    expected=poly.intersection(box(lo,-30,hi,30))
    if len(result)<3: assert abs(expected.area)<1e-12
    else:
        actual=Polygon(result)
        assert abs(actual.area-expected.area)<1e-10
        if actual.area>1e-9: assert actual.centroid.distance(expected.centroid)<1e-10
assert abs(8.750005*0.3-2.6250015)<1e-12
print("500 clipped polygons match ordered buffered output and GEOS areas and centroids")
