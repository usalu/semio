"""🛒️ Mobility scooter user: nothing of this lane stays. Lane fable-check-fixes had already redrawn the basket (1:500 one box, 1:200 floor, rims and posts, 1:100 two wires at 69 mm on each short side); this lane had dropped one of those two wires on top, and puts both back with the wording of that lane: body, thermal list and all three views of 1:100, decision texts of 1:100 and 1:200."""
import math

WIRES = {"basket-wire-0-1": ("basket-wire-0-2", [0.805614, 0.374, -0.15029], [0.801333, 0.619, -0.174]), "basket-wire-2-1": ("basket-wire-2-2", [0.874386, 0.374, 0.15029], [0.878667, 0.619, 0.174])}
SAID = (
    (("asset", "volumes", "100", "decisions", 0), " Each end face of the wire basket keeps its middle wire between the corner posts (104 mm apart); the long faces keep three.", " Jede Stirnseite des Drahtkorbs behält ihren mittleren Draht zwischen den Eckpfosten (104 mm Abstand); die Längsseiten behalten drei."),
    (("asset", "volumes", "200", "decisions", 0), " The end faces of the wire basket keep only their corner posts (209 mm apart); each long face keeps its middle wire.", " Die Stirnseiten des Drahtkorbs behalten nur ihre Eckpfosten (209 mm Abstand); jede Längsseite behält ihren mittleren Draht."),
    (("asset", "representations", "100", "decisions", "omitted"), " Two of the three wires of each end face of the basket: 52 mm apart they would stand 0.35 mm apart at 1:150 and run together in ink.", " Zwei der drei Drähte jeder Stirnseite des Korbs: mit 52 mm Abstand stünden sie in 1:150 0,35 mm auseinander und liefen in der Tinte zusammen."),
    (("asset", "representations", "200", "decisions", "omitted"), " The wire of each end face of the basket: 104 mm from the posts it would stand 0.30 mm from them at 1:350 and run together with them in ink.", " Der Draht jeder Stirnseite des Korbs: mit 104 mm Abstand zu den Pfosten stünde er in 1:350 0,30 mm neben ihnen und liefe mit ihnen in der Tinte zusammen."),
)


def sections(p0, p1, r):
    """🧵 The six loft sections that draw the capsule of a wire, as `🧰️fable-check-fixes/scooter-print.py` draws them."""
    d = [b - a for a, b in zip(p0, p1)]
    length = math.sqrt(sum(x * x for x in d))
    d = [x / length for x in d]
    q = [-d[1], d[0], 0, 1 + d[2]]
    norm = math.sqrt(sum(x * x for x in q))
    q = [0 if x == 0 else round(x / norm, 7) for x in q]
    rings = [(-math.cos(math.radians(15)) * r, math.sin(math.radians(15))), (-math.sqrt(0.5) * r, math.sqrt(0.5)), (0, 1), (length, 1), (length + math.sqrt(0.5) * r, math.sqrt(0.5)), (length + math.cos(math.radians(15)) * r, math.sin(math.radians(15)))]
    return [{"at": p0 if t == 0 else p1 if t == length else [round(a + x * t, 6) for a, x in zip(p0, d)], "rx": round(r * k, 6), "ry": round(r * k, 6), "rotation": q} for t, k in rings]


def apply(doc):
    for ident, (sibling, p0, p1) in WIRES.items():
        body = ("asset", "volumes", "100", "body")
        if not doc.has(body, ident):
            at = doc.solid(100, "body", sibling)
            doc.insert(at, {**doc.get(at), "id": ident, "p0": p0, "p1": p1}, "wire back", before=True)
        thermal = ("asset", "volumes", "100", "thermal")
        if not doc.has(thermal, f"th-{ident}"):
            doc.insert(doc.solid(100, "thermal", f"th-{sibling}"), {"id": f"th-{ident}", "of": ident, "region": "shell"}, "wire back", before=True)
        for view in ("elevation", "front", "plan"):
            if not doc.has(("asset", "representations", "100", "geometry", view), ident):
                at = doc.shape(100, view, sibling)
                shape = doc.get(at)
                doc.insert(at, {**shape, "id": ident, "sections": sections(p0, p1, shape["sections"][2]["rx"])}, "wire back", before=True)
    for path, en, de in SAID:
        text = doc.get(path)
        if en in text["en"]:
            doc.replace(path, {"en": text["en"].replace(en, ""), "de": text["de"].replace(de, "")}, "decision as lane fable-check-fixes wrote it")
