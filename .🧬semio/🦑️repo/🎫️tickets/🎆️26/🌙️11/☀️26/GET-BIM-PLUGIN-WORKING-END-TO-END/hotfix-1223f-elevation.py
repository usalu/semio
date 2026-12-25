"""🏔️ The plan point the published component stores for a click in the default 3D view of the demo house (site elevation 100), against the floor point the author sees: the host's auto-framed camera, the ray through one canvas pixel, met with the plane z=0 (stated by the guest) and with the floor z=100."""
import math

SIZE = (1200, 800)
LOW, HIGH = (-0.15, -0.15, 100.0), (8.15, 6.15, 103.0)
sub = lambda a, b: [a[i] - b[i] for i in range(3)]
add = lambda a, b, k=1.0: [a[i] + k * b[i] for i in range(3)]
dot = lambda a, b: sum(x * y for x, y in zip(a, b))
unit = lambda a: [x / math.sqrt(dot(a, a)) for x in a]
cross = lambda a, b: [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]

for fov in (50.0, 45.0):
    centre = [(a + b) / 2 for a, b in zip(LOW, HIGH)]
    radius = math.dist(LOW, HIGH) / 2
    half = math.radians(fov) / 2
    distance = radius / math.sin(half) * 1.25
    camera = add(centre, unit([0.9, -1.1, 0.8]), distance)
    forward = unit(sub(centre, camera))
    right = unit(cross(forward, [0, 0, 1]))
    up = cross(right, forward)
    focal = SIZE[1] / 2 / math.tan(half)
    seen = sub([4.0, 3.0, 100.0], camera)
    pixel = [round(SIZE[0] / 2 + focal * dot(seen, right) / dot(seen, forward)), round(SIZE[1] / 2 - focal * dot(seen, up) / dot(seen, forward))]
    ray = unit(add(add(forward, right, (pixel[0] - SIZE[0] / 2) / focal), up, (SIZE[1] / 2 - pixel[1]) / focal))
    meet = lambda z: add(camera, ray, (z - camera[2]) / ray[2])
    wanted, stored = meet(100.0), meet(0.0)
    offset = [stored[0] - wanted[0], stored[1] - wanted[1]]
    print(f"fov {fov}: camera {[round(v, 2) for v in camera]} pixel {pixel} of {SIZE} intended {[round(v, 2) for v in wanted[:2]]} stored {[round(v, 2) for v in stored[:2]]} offset {[round(v, 2) for v in offset]} = {math.hypot(*offset):.1f} m, incidence {abs(ray[2]):.2f}")
