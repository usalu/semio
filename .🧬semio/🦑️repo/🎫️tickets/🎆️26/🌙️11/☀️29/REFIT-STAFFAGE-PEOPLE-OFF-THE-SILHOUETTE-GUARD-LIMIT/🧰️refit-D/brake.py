"""🚲️ The hand edit of the cyclist's clip `brake-and-stop`, as a trial copy and never a write of the catalog: brake.py <catalog file> <out file>. The clip keyed the travel of the bicycle with the ease `smooth`, whose tangent at the first key of a clip that does not loop is zero: the bicycle stood still at 0 s and reached 4 m/s within the first tenth of a second (13 kN at the tyres, the `force residual` of the check CLI). The edit lets the first key ease `linear` and re-keys both wheels and the travel in the text of the file, nothing else: the bicycle enters at the speed of `pedal-cycle` (`inPlaceVelocity.forwardMS`), rolls at it through the keys 0, 0.1 and 0.2 s, which lie on one line so the speed is continuous where the linear key meets the smooth ones, and slows evenly to rest at 1.6 s. Wheel angles keep four decimals, the travel is the arc of the rear wheel (radius 0.34 m) as the author script `human-wheel-secondary.ts` of 26/12/02 NATURAL-MOTION computed it, and both descriptions state the new distance."""
import json, math, re, sys

source, out = sys.argv[1], sys.argv[2]
text = open(source, encoding="utf8").read()
asset = json.loads(text)["asset"]
speed = next(c for c in asset["clips"] if c["id"] == "pedal-cycle")["inPlaceVelocity"]["forwardMS"]
clip = next(c for c in asset["clips"] if c["id"] == "brake-and-stop")
times = [k["t"] for k in clip["keys"]]
radius, coast, end = 0.34, 0.2, clip["durationS"]
assert times == [round(0.1 * i, 1) for i in range(17)] and end == 1.6
slowing = speed / (end - coast)
angle = lambda t: round(-math.degrees((speed * t - (slowing * (t - coast) ** 2 / 2 if t > coast else 0)) / radius), 4)
number = lambda v: json.dumps(int(v) if v == int(v) else v)
start, stop = text.index('"id": "brake-and-stop"'), text.index('"id": "dismount"')
part = text[start:stop]
part, n = re.subn(r'("t": 0,\s*"pose": "riding-upright",\s*"ease": )"smooth"', r'\1"linear"', part)
assert n == 1
for bone, value in (("rear-wheel", angle), ("front-wheel", angle), ("bicycle-travel", lambda t: -radius * math.radians(angle(t)))):
    values = iter([value(t) for t in times])
    field = "dx" if bone == "bicycle-travel" else "angleDeg"
    part, n = re.subn(r'("%s": \{\s*"%s": )-?[\d.e-]+' % (bone, field), lambda m: m.group(1) + number(next(values)), part)
    assert n == len(times), (bone, n)
distance = -radius * math.radians(angle(end))
for old, new in (
    ("The cyclist stops pedalling and brakes to rest in 1.6 s. The bicycle rolls 3.42 m as both tyres slow together.", f"The cyclist stops pedalling, rolls on for 0.2 s at cruising speed and brakes to rest at 1.6 s. The bicycle rolls {distance:.2f} m as both tyres slow together."),
    ("Der Radfahrer tritt nicht mehr und bremst in 1,6 s bis zum Stillstand. Das Fahrrad rollt 3,42 m, während beide Reifen gemeinsam langsamer werden.", f"Der Radfahrer tritt nicht mehr, rollt 0,2 s in Reisegeschwindigkeit weiter und bremst bis 1,6 s zum Stillstand. Das Fahrrad rollt {distance:.2f} m, während beide Reifen gemeinsam langsamer werden.".replace(f"{distance:.2f}", f"{distance:.2f}".replace(".", ","))),
):
    assert part.count(old) == 1, old
    part = part.replace(old, new)
result = text[:start] + part + text[stop:]
before, after = json.loads(text)["asset"], json.loads(result)["asset"]
for key in before:
    assert key == "clips" or before[key] == after[key], key
for a, b in zip(before["clips"], after["clips"]):
    assert a["id"] == "brake-and-stop" or a == b, a["id"]
open(out, "w", encoding="utf8").write(result)
print(f"entry speed {speed:.6f} m/s, slowing {slowing:.4f} m/s² from {coast} s, distance {distance:.6f} m, last wheel angle {angle(end)}°")
