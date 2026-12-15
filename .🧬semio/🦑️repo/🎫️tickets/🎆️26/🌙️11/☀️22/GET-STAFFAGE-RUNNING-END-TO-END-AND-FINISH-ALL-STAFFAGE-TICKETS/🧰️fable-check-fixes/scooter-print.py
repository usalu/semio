"""🖨️ Redraws by hand what `mobility-scooter-user` cannot print at the ends of its declared scale ranges (rule family `range-end-*` of `validateRanges`), in the body solids, the thermal lists and the three drawings alike:
1:500 (1:350 to 1:1000): the 50 mm bumper becomes part of the nose, which is 12.5 mm longer for it; the backrest is 141 instead of 120 mm thick, towards the back, so that the drawing stays within the tolerance of the declared length.
1:200 (1:150 to 1:350): the four basket wires between the corner posts go; the seat base is 44 instead of 40 mm thick, downwards.
1:100 (1:75 to 1:150): the short basket sides carry two wires at 69 mm instead of three at 52 mm.
1:50 (1:20 to 1:75): the cap cuff is 2 mm wider on each side of the head.
Edits the text in place so that no other byte of the file changes, and refuses a file that already carries the change.
Usage: `python3 scooter-print.py <asset document json>`."""
import json
import math
import sys

from spans import children, drop, find, put, retext, span

VIEWS = ("elevation", "front", "plan")
CUFF = 0.08859 / 0.08659
WIRES = {
    "basket-wire-0-1": ([0.805614, 0.374, -0.15029], [0.801333, 0.619, -0.174]),
    "basket-wire-0-2": ([0.874386, 0.374, -0.15029], [0.878667, 0.619, -0.174]),
    "basket-wire-2-1": ([0.874386, 0.374, 0.15029], [0.878667, 0.619, 0.174]),
    "basket-wire-2-2": ([0.805614, 0.374, 0.15029], [0.801333, 0.619, 0.174]),
}
REMOVED = {"500": ["bumper"], "200": ["basket-wire-0-1", "basket-wire-1-1", "basket-wire-2-1", "basket-wire-3-1"], "100": ["basket-wire-0-3", "basket-wire-2-3"]}
SOLIDS = {
    "500": {"front-nose": {"size.0": "0.2925", "transform.translation.0": "0.94625"}, "backrest": {"size.0": "0.141", "transform.translation.0": "-0.15197", "transform.translation.1": "0.66032"}},
    "200": {"seat-base": {"size.1": "0.044", "transform.translation.1": "0.343"}},
}
SHAPES = {
    ("500", "elevation"): {"front-nose": {"points.1.0": "1.0925", "points.2.0": "1.0925"}, "backrest": {"points.0.0": "-0.27914", "points.0.1": "0.91954", "points.1.0": "-0.16271", "points.1.1": "0.37177"}},
    ("500", "front"): {"backrest": {"points.0.1": "0.49677", "points.1.1": "0.49677"}},
    ("500", "plan"): {"front-nose": {"points.1.0": "1.0925", "points.2.0": "1.0925"}, "backrest": {"points.0.0": "-0.27914", "points.3.0": "-0.27914"}},
    ("200", "elevation"): {"seat-base": {"points.0.1": "0.321", "points.1.1": "0.321"}},
    ("200", "front"): {"seat-base": {"points.0.1": "0.446", "points.1.1": "0.446"}},
}
TEXTS = [
    ("representations.500.decisions.silhouette.en", "nose with fender block and bumper", "nose with fender block (the bumper is part of the nose)"),
    ("representations.500.decisions.silhouette.de", "Bugnase mit Kotflügelblock und Stoßfänger", "Bugnase mit Kotflügelblock (der Stoßfänger ist Teil der Bugnase)"),
    ("representations.500.decisions.merged.en", "fenders into a 75 mm block;", "fenders into a 75 mm block; the 50 mm bumper into the nose, which is 12.5 mm longer for it;"),
    ("representations.500.decisions.merged.de", "Kotflügel zu einem 75-mm-Block;", "Kotflügel zu einem 75-mm-Block; der 50-mm-Stoßfänger in die Bugnase, die dafür 12,5 mm länger ist;"),
    ("representations.500.decisions.thinElements.en", "the backrest is 120 mm thick and 360 mm wide (within the trunk in the front view) so that it prints at 0.24 mm.", "the backrest is 141 mm thick and 360 mm wide (within the trunk in the front view) so that what the rider leaves visible of it in the plan still prints at 1:1000."),
    ("representations.500.decisions.thinElements.de", "die Lehne ist 120 mm dick und 360 mm breit (in der Vorderansicht innerhalb des Rumpfs), damit sie mit 0,24 mm druckt.", "die Lehne ist 141 mm dick und 360 mm breit (in der Vorderansicht innerhalb des Rumpfs), damit das, was der Fahrer im Grundriss von ihr sichtbar lässt, auch bei 1:1000 noch druckt."),
    ("volumes.500.decisions.0.en", "nose, fender block, bumper, one seat block, cushion, a 120 x 560 x 360 mm backrest", "nose with the bumper merged into it, fender block, one seat block, cushion, a 141 x 560 x 360 mm backrest"),
    ("volumes.500.decisions.0.de", "Bugnase, Kotflügelblock, Stoßfänger, ein Sitzblock, Polster, eine Lehne von 120 x 560 x 360 mm", "Bugnase mit dem darin aufgegangenen Stoßfänger, Kotflügelblock, ein Sitzblock, Polster, eine Lehne von 141 x 560 x 360 mm"),
    ("representations.200.decisions.silhouette.en", "handlebar, console and basket.", "handlebar, console and basket (floor, rims and corner posts; no wires between the posts)."),
    ("representations.200.decisions.silhouette.de", "Lenker, Pult und Korb.", "Lenker, Pult und Korb (Boden, Ränder und Eckpfosten; keine Drähte zwischen den Pfosten)."),
    ("volumes.200.decisions.0.en", "posts and handlebar at 32 mm.", "posts and handlebar at 32 mm; the seat base 44 mm thick; the basket as floor, rims and corner posts."),
    ("volumes.200.decisions.0.de", "Stützen und Lenker mit 32 mm.", "Stützen und Lenker mit 32 mm; das Sitzunterteil 44 mm dick; der Korb als Boden, Ränder und Eckpfosten."),
    ("representations.100.decisions.omitted.en", "basket wires", "the basket wires that would stand closer than 65 mm (two remain on each short side, three on each long side)"),
    ("representations.100.decisions.omitted.de", "Korbdrähte", "die Korbdrähte, die enger als 65 mm stünden (je zwei bleiben an den kurzen, je drei an den langen Seiten)"),
]


def sections(p0, p1, r):
    """🧵 The six loft sections that draw the capsule of a wire: the shaft between its ends and a rounded cap of two rings beyond each."""
    d = [b - a for a, b in zip(p0, p1)]
    length = math.sqrt(sum(x * x for x in d))
    d = [x / length for x in d]
    q = [-d[1], d[0], 0, 1 + d[2]]
    norm = math.sqrt(sum(x * x for x in q))
    q = [0 if x == 0 else round(x / norm, 7) for x in q]
    rings = [(-math.cos(math.radians(15)) * r, math.sin(math.radians(15))), (-math.sqrt(0.5) * r, math.sqrt(0.5)), (0, 1), (length, 1), (length + math.sqrt(0.5) * r, math.sqrt(0.5)), (length + math.cos(math.radians(15)) * r, math.sin(math.radians(15)))]
    return [{"at": p0 if t == 0 else p1 if t == length else [round(a + x * t, 6) for a, x in zip(p0, d)], "rx": round(r * k, 6), "ry": round(r * k, 6), "rotation": q} for t, k in rings]


def edit(text, path, name, values):
    """✏️ The text with the values at the given paths inside the element `name` of the list at `path` replaced."""
    s, e = find(text, path, name)
    raw = text[s:e]
    for sub, literal in values.items():
        raw = put(raw, sub, literal)
    return text[:s] + raw + text[e:]


def remove(text, path, names):
    """🗑️ The text without the elements of the list at `path` whose id (or the solid they are the surface of) is one of `names`."""
    for name in names:
        start, _ = span(text, path)
        s, e = next((s, e) for _, s, e in children(text, start) if json.loads(text[s:e]).get("of", json.loads(text[s:e])["id"]) == name)
        text = drop(text, s, e)
    return text


file = sys.argv[1]
whole = open(file, encoding="utf8").read()
at = span(whole, "asset")[0]
text = whole[at:]
before = json.loads(whole)["asset"]
assert any(solid["id"] == "bumper" for solid in before["volumes"]["500"]["body"]), "already redrawn"
for scale, names in REMOVED.items():
    for path in [f"volumes.{scale}.body", f"volumes.{scale}.thermal", *(f"representations.{scale}.geometry.{view}" for view in VIEWS)]:
        text = remove(text, path, names)
for scale, solids in SOLIDS.items():
    for name, values in solids.items():
        text = edit(text, f"volumes.{scale}.body", name, values)
for (scale, view), shapes in SHAPES.items():
    for name, values in shapes.items():
        text = edit(text, f"representations.{scale}.geometry.{view}", name, values)
for name, (p0, p1) in WIRES.items():
    solid = next(solid for solid in before["volumes"]["100"]["body"] if solid["id"] == name)
    text = edit(text, "volumes.100.body", name, {f"{end}.{axis}": repr(point[axis]) for end, point in (("p0", p0), ("p1", p1)) for axis in range(3)})
    rings = sections(p0, p1, solid["r0"])
    values = {f"sections.{i}.{key}": repr(ring[key]) for i, ring in enumerate(rings) for key in ("rx", "ry")}
    values.update({f"sections.{i}.at.{axis}": repr(ring["at"][axis]) for i, ring in enumerate(rings) for axis in range(3)})
    values.update({f"sections.{i}.rotation.{axis}": repr(ring["rotation"][axis]) for i, ring in enumerate(rings) for axis in range(4)})
    for view in VIEWS:
        text = edit(text, f"representations.100.geometry.{view}", name, values)
cuff = next(solid for solid in before["volumes"]["50"]["body"] if solid["id"] == "cap-cuff")
text = edit(text, "volumes.50.body", "cap-cuff", {f"sections.{i}.rx": repr(round(section["rx"] * CUFF, 5)) for i, section in enumerate(cuff["sections"])})
for view, axis in (("front", 0), ("plan", 1)):
    shape = next(shape for shape in before["representations"]["50"]["geometry"][view] if shape["id"] == "cap-cuff")
    text = edit(text, f"representations.50.geometry.{view}", "cap-cuff", {f"points.{i}.{axis}": repr(round(point[axis] * CUFF, 5)) for i, point in enumerate(shape["points"])})
for path, old, new in TEXTS:
    text = retext(text, path, old, new)
after = json.loads(whole[:at] + text)["asset"]
assert {k: v for k, v in after.items() if k not in ("volumes", "representations")} == {k: v for k, v in before.items() if k not in ("volumes", "representations")}
for scale in ("50", "100", "200", "500"):
    assert after["volumes"][scale]["structure"] == before["volumes"][scale]["structure"]
    print(scale, "solids", len(before["volumes"][scale]["body"]), "->", len(after["volumes"][scale]["body"]), "thermal", len(before["volumes"][scale]["thermal"]), "->", len(after["volumes"][scale]["thermal"]), "shapes", [len(before["representations"][scale]["geometry"][view]) for view in VIEWS], "->", [len(after["representations"][scale]["geometry"][view]) for view in VIEWS])
open(file, "w", encoding="utf8").write(whole[:at] + text)
