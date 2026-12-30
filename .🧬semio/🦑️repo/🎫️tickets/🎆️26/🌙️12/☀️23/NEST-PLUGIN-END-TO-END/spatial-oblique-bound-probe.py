import math
import time

# A square rotated 45 degrees, partially crossing a unit circle. Its vertical
# extent and the cylinder height are both one, so area equals volume.
def clip(poly, nx, ny, bound):
    out = []
    for i, a in enumerate(poly):
        b = poly[(i + 1) % len(poly)]
        da = nx*a[0] + ny*a[1] - bound
        db = nx*b[0] + ny*b[1] - bound
        if da <= 0: out.append(a)
        if (da < 0 < db) or (db < 0 < da):
            t = da / (da - db)
            out.append((a[0] + t*(b[0]-a[0]), a[1] + t*(b[1]-a[1])))
    return out

def area(poly):
    return abs(sum(a[0]*b[1]-a[1]*b[0] for a, b in zip(poly, poly[1:]+poly[:1]))) / 2

def volume(n, outer):
    radius = 1 / math.cos(math.pi/n) if outer else 1
    poly = [(radius*math.cos(2*math.pi*i/n + (math.pi/n if outer else 0)), radius*math.sin(2*math.pi*i/n + (math.pi/n if outer else 0))) for i in range(n)]
    s = math.sqrt(0.5)
    for nx, ny, d in ((s,s,1.15), (-s,-s,0.35), (-s,s,0.75), (s,-s,0.75)):
        poly = clip(poly, nx, ny, d)
    return area(poly)

for n in (32, 64, 128, 256, 512, 1024, 2048, 4096):
    t = time.perf_counter()
    lo, hi = volume(n, False), volume(n, True)
    elapsed = (time.perf_counter() - t) * 1000
    global_bound = n * (math.tan(math.pi/n) - math.sin(2*math.pi/n)/2)
    print(f"{n:4} {lo:.12f} {hi:.12f} {hi-lo:.3g} {global_bound:.3g} {elapsed:.3f} ms")
