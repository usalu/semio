from math import cos, sin, tau
from random import Random
from shapely.geometry import Polygon

def turn(a, b, c):
    return (b[0]-a[0])*(c[1]-a[1]) - (b[1]-a[1])*(c[0]-a[0])

def blocks(points, ring, pos, a, b, c):
    q = points[ring[pos]]
    return q not in (a,b,c) and min(turn(a,b,q),turn(b,c,q),turn(c,a,q)) >= 0 and turn(points[ring[pos-1]],q,points[ring[(pos+1)%len(ring)]]) <= 0

def replay(points, cursor_mode):
    ring = list(range(len(points)))
    if Polygon(points).exterior.is_ccw is False:
        ring.reverse()
    emitted, deferred = [], []
    cursor, idle, operations = 0, 0, 0
    while len(ring) > 3:
        n = len(ring)
        tri = (ring[cursor-1], ring[cursor], ring[(cursor+1)%n])
        a,b,c = (points[i] for i in tri)
        orientation = turn(a,b,c)
        if orientation == 0:
            deferred.append(tri)
        elif orientation > 0:
            if cursor_mode:
                probe = (cursor+2)%n
                while probe != (cursor-1)%n:
                    operations += 1
                    if blocks(points,ring,probe,a,b,c):
                        break
                    probe = (probe+1)%n
                allowed = probe == (cursor-1)%n
            else:
                allowed = not any(blocks(points,ring,(cursor+shift)%n,a,b,c) for shift in range(2,n-1))
            if allowed:
                emitted.append(tri)
            else:
                tri = None
        else:
            tri = None
        if tri is not None:
            ring.pop(cursor)
            cursor %= len(ring)
            idle = 0
            continue
        cursor = (cursor+1)%n
        idle += 1
        if idle > n:
            fallback = next((p for p in ((cursor+shift)%n for shift in range(n)) if turn(points[ring[p-1]],points[ring[p]],points[ring[(p+1)%n]]) > 0),None)
            if fallback is None:
                break
            emitted.append((ring[fallback-1],ring[fallback],ring[(fallback+1)%n]))
            ring.pop(fallback)
            cursor, idle = fallback%len(ring), 0
    if len(ring) == 3:
        final = (ring[cursor-1],ring[cursor],ring[(cursor+1)%3])
        if turn(*(points[i] for i in final)) > 0:
            emitted.append(final)
    for a,v,b in reversed(deferred):
        for j,t in enumerate(emitted):
            k = next((i for i in range(3) if (t[i],t[(i+1)%3]) == (a,b)),None)
            if k is not None:
                c = t[(k+2)%3]
                emitted[j] = (a,v,c)
                emitted.append((v,b,c))
                break
    return emitted, operations

collinear=[(1,0),(2,0),(2,2),(0,2),(0,0)]
assert replay(collinear,True)[0] == [(4,0,2),(4,2,3),(0,1,2)]
random = Random(534)
probes = 0
for _ in range(300):
    count=random.randrange(5,27)
    radii=[random.uniform(1,5) for i in range(count)]
    ring=[(r*cos(tau*i/count),r*sin(tau*i/count)) for i,r in enumerate(radii)]
    if random.randrange(2): ring.reverse()
    actual, steps = replay(ring,True)
    probes += steps
    assert actual == replay(ring,False)[0]
    assert abs(sum(Polygon([ring[i] for i in tri]).area for tri in actual)-Polygon(ring).area)<1e-10
assert probes > 1000
print(f"300 ordered triangulations match bulk selection and GEOS areas; exercised {probes} one-vertex probes")
