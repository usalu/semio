"""🌸 Closes the openings of the hawthorn plan around the top mass at all four scales by hand: hawthorn.py <source asset json> <target asset json> [--try <widening> ...].
The top mass `top` is widened as a dome: every vertex moves away from the upright axis through the middle of the mass (`AXIS`, across and depth in metres) by the factor 1 + `WIDER[side]` * (1 - t) ** `POWER`, where t runs from 0 at the foot of the mass to 1 at its apex and `side` is the quadrant side of the vertex (towards negative across, positive across, depth). The apex, the height and the box of the tree stay; the same widening is written at 1:500, 1:200, 1:100 and 1:50, so the scales still agree. Openings are measured with gaps.py of the fable-trees lane (cells of 0.02 m); one decision (en, de) is added per scale. Only the vertices of the mass and the decision lists are rewritten in the text."""
import json
import os
import sys

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "🧰️fable-trees"))
import geo
from apply import dumps, span
from gaps import gaps

SCALES = ("500", "200", "100", "50")
AXIS = (0.05, 0.0)
WIDER = {"low": 1.0, "high": 0.75, "depth": 0.75}
POWER = 0.5
TEXT = {
    "en": "Top of the crown, closed in the plan by hand: around the top mass the plan showed the ground through openings of up to 0.51 m2 between the top and the ring of masses below it. The top mass is widened as a dome, its foot out to about 1.7 m from its middle and less towards the apex, which stays where it was; height and box of the tree are unchanged. The same widening is made at 1:500, 1:200, 1:100 and 1:50, so the scales agree with one another.",
    "de": "Wipfel der Krone, im Grundriss von Hand geschlossen: um die Wipfelmasse zeigte der Grundriss den Boden durch Öffnungen von bis zu 0,51 m2 zwischen dem Wipfel und dem Ring der Massen darunter. Die Wipfelmasse ist als Kuppel verbreitert, ihr Fuß bis etwa 1,7 m von ihrer Mitte und zum Scheitel hin weniger, der bleibt, wo er war; Höhe und Hülle des Baums sind unverändert. Dieselbe Verbreiterung gilt in 1:500, 1:200, 1:100 und 1:50, so stimmen die Maßstäbe miteinander überein.",
}


def widen(solid, frame, wider, power):
    """🎪 The mass widened as a dome about the upright axis `AXIS`."""
    assert "transform" not in solid
    world = [geo.to_world(frame, p) for p in solid["vertices"]]
    foot, apex = min(p[1] for p in world), max(p[1] for p in world)
    moved = []
    for x, y, z in world:
        t = (y - foot) / (apex - foot)
        dx, dz = x - AXIS[0], z - AXIS[1]
        fx = 1 + (wider["low"] if dx < 0 else wider["high"]) * (1 - t) ** power
        fz = 1 + wider["depth"] * (1 - t) ** power
        moved.append((AXIS[0] + dx * fx, y, AXIS[1] + dz * fz))
    solid["vertices"] = [[round(c, 5) for c in geo.to_local(frame, p)] for p in moved]
    return [(round(min(p[k] for p in moved), 3), round(max(p[k] for p in moved), 3)) for k in range(3)]


def main(source, target, *rest):
    text = open(source, encoding="utf-8").read()
    asset = json.loads(text)["asset"]
    frames = geo.rest_frames(asset)
    wider, power = dict(WIDER), POWER
    if rest:
        wider = dict(zip(("low", "high", "depth"), map(float, rest[1:4])))
        power = float(rest[4]) if len(rest) > 4 else POWER
    pieces = []
    for scale in SCALES:
        body = asset["volumes"][scale]["body"]
        index = next(i for i, s in enumerate(body) if s["id"] == "top")
        before = [(round(a, 4), round(x, 2), round(y, 2)) for a, x, y, _ in gaps(asset, scale, "plan", 0.02)]
        box = widen(body[index], frames[body[index]["bone"]], wider, power)
        after = [(round(a, 4), round(x, 2), round(y, 2)) for a, x, y, _ in gaps(asset, scale, "plan", 0.02)]
        every = [p for s in body if s["kind"] == "polyhedron" for p in (geo.to_world(frames[s["bone"]], v) for v in s["vertices"])]
        print(f"1:{scale} plan openings before {len(before)} (largest {max((g[0] for g in before), default=0)} m2), after {after}; top box {box}; crown box {[(round(min(p[k] for p in every), 3), round(max(p[k] for p in every), 3)) for k in range(3)]}")
        a, b = span(text, 0, ["asset", "volumes", scale, "body", index, "vertices"])
        pieces.append((a, b, dumps(body[index]["vertices"])))
        a, b = span(text, 0, ["asset", "volumes", scale, "decisions"])
        assert text[b - 1] == "]"
        pieces.append((b - 1, b - 1, "," + dumps(TEXT)))
        asset["volumes"][scale]["decisions"].append(TEXT)
    if rest:
        return
    for a, b, new in sorted(pieces, reverse=True):
        text = text[:a] + new + text[b:]
    assert json.loads(text)["asset"] == asset
    open(target, "w", encoding="utf-8").write(text)
    print(f"hawthorn: {len(pieces)} values written")


if __name__ == "__main__":
    main(*sys.argv[1:])
