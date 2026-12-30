"""🎚️ Retro: used mixing console in its open flight case, every scale drawn for itself.

Numbers are rest-pose metres (ahead, up, left); on the lid they are the frame of the shut lid (from the hinge, from the parting line to the top, left).

@see ../style-notes-retro.md
@see ../reports/used-mixing-console.md
"""
import math
import sys
from pathlib import Path
K = Path(__file__).resolve().parents[1]
T2 = next(K.parents[2].glob("*11/*30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES"))
sys.path.insert(0, str(next(T2.glob("*retro/retro_c_kit.py")).parent))
import retro_c_kit as kit, own
from retro_c_kit import Fig, decisions, arc
kit.STUDY = next(K.glob("*generated")) / "retro" / "study"
kit.CREATED = "2026-12-24"

SLUG, FOLDER = "used-mixing-console", "🔌️appliances/used-mixing-console"
SHELL, ALU, ZINC, RUBBER, FOAM, STEEL, CHEEK, KNOB, VINYL, SUPPLY, FACE, CABLE, TAPE = "case-laminate", "aluminium", "zinc-steel", "rubber", "pe-foam", "panel-steel", "cheek-abs", "knob-abs", "armrest-vinyl", "psu-steel", "psu-alu", "cable-rubber", "tape"
OR, MU, TE, BB, CR = "burnt-orange-flat", "mustard-flat", "teal-flat", "brown-black", "cream"
ENDS = (("r", -1), ("l", 1))
UPRIGHT = kit.quat([[0, 1, 0], [0, 0, 1], [1, 0, 0]])
NOTES = {"en": "Retro rendition drawn by hand for each scale on the rig of the used mixing console: a teal flight case with mustard closing profiles and bullet corners, its lid lined with mustard foam and burnt-orange wedges, in it a brown-black desk between burnt-orange cheeks with knobs graded from orange over mustard to cream. The black laminate is teal so that brown-black stays free for the desk, slots and cables.", "de": "Retro-Fassung, für jeden Massstab von Hand auf dem Rig des gebrauchten Mischpults gezeichnet: ein petrolfarbenes Flightcase mit senfgelben Schliessprofilen und Patronenecken, der Deckel mit senfgelbem Schaumstoff und gebranntorangen Keilen gefüttert, darin ein braunschwarzes Pult zwischen gebranntorangen Wangen mit Knöpfen im Verlauf von Orange über Senfgelb zu Creme. Das schwarze Laminat ist petrolfarben, damit Braunschwarz für Pult, Schlitze und Kabel frei bleibt."}


def origin(f, bone):
    return (0, 0, 0) if bone == "lid" else f.rest[bone]["o"]


def note(f, id, bone, local, near):
    """📍 Keeps the nearest rest point of a part per view for the paint order; `near` overrides single views (e, f, p)."""
    rows, o = f.basis(bone)
    world = [[o[i] + sum(p[k] * rows[k][i] for k in range(3)) for i in range(3)] for p in local]
    seen = {"e": -min(p[2] for p in world), "f": max(p[0] for p in world), "p": max(p[1] for p in world)}
    f.near[id] = tuple({**seen, **(near or {})}[k] for k in "efp")


def prism(f, id, bone, sweep, outline, a, b, ink, material, role="body", near=None, **kw):
    """🧱 A plate: its outline (ahead, up), (ahead, left) or (up, left) swept along "w", "v" or "u" from a to b."""
    o = origin(f, bone)
    i, j, k = {"w": (0, 1, 2), "v": (0, 2, 1), "u": (1, 2, 0)}[sweep]
    points = [(p - o[i], q - o[j]) for p, q in outline]
    a, b = a - o[k], b - o[k]
    lift = o[2] if sweep == "w" else 0
    f.shape(kit.VIEWS, {**f.base(id, bone, ink, 0, role, **kw), "kind": "poly", "points": kit.pts(points), "closed": True, "solid": {"kind": "extruded", "sweep": sweep, "z0": kit.r5(a + lift), "z1": kit.r5(b + lift)}})
    f.solid(id, "extrude", bone, ink, material, role, {"profile": kit.pts([(q, p) for p, q in points] if sweep == "v" else points), "plane": {"w": "xy", "v": "zx", "u": "yz"}[sweep], "from": kit.r5(a), "to": kit.r5(b)})
    spread = {"w": lambda p, q, t: (p, q, t), "v": lambda p, q, t: (p, t, q), "u": lambda p, q, t: (t, p, q)}[sweep]
    note(f, id, bone, [spread(p, q, t) for p, q in points for t in (a, b)], near)


def pin(f, id, bone, x, z, levels, ink, material, role="body", near=None, n=2, **kw):
    """🔘 A turned part standing upright on its bone: (height, radius) from the foot to the crown."""
    o = origin(f, bone)
    sections = [{"at": [kit.r5(x - o[0]), kit.r5(y - o[1]), kit.r5(z - o[2])], "rx": r, "ry": r, "rotation": UPRIGHT, **({"exponent": n} if n != 2 else {})} for y, r in levels]
    f._loft(id, bone, sections, ink, material, 0, role, kit.VIEWS, True, kw)
    note(f, id, bone, [(x - o[0] + p * r, y - o[1], z - o[2] + q * r) for y, r in levels for p, q in ((1, 0), (-1, 0), (0, 1), (0, -1))], near)


def coil(f, id, x, y, z, loop, r, n, ink=BB):
    """➰ A cable coil lying flat: a closed hose, every section upright across it."""
    sections = []
    for i in range(n + 1):
        c, s = math.cos(2 * math.pi * i / n), math.sin(2 * math.pi * i / n)
        sections.append(f.section("case", (x + loop * c, y, z + loop * s), r, r, 2, (0, 1, 0), (-c, 0, -s)))
    f._loft(id, "case", sections, ink, CABLE, 0, "body", kit.VIEWS, True, {})
    note(f, id, "case", [(x + p * (loop + r), y + r, z + q * (loop + r)) for p, q in ((1, 0), (-1, 0), (0, 1), (0, -1))], None)


def rope(f, id, bone, stations, ink, material, **kw):
    f.path(id, bone, stations, ink, material, 0, **kw)
    note(f, id, "case", [(x + p * r, y + p * r, z + p * r) for x, y, z, r in stations for p in (1, -1)], None)


def on(x):
    """📐 Height of the sloping panel of the desk."""
    return .227 - .15789 * (x + .17)


def deck(f, id, x0, x1, z0, z1, h, ink, material, layer, bone="console", role="body", pinch=0.0):
    """🎛️ A plate or cap lying on the sloping panel, h thick, its crown `pinch` shorter at both ends."""
    prism(f, id, bone, "w", [(x0, on(x0) - .001), (x1, on(x1) - .001), (x1 - pinch, on(x1 - pinch) + h), (x0 + pinch, on(x0 + pinch) + h)], z0, z1, ink, material, role, near=face(x1, layer))


def face(x, layer):
    return {"f": .4525 + .001 * layer + .001 * x, "p": .242 + .0005 * layer}


def knob(f, id, x, z, r, h, ink, layer=3):
    pin(f, id, "console", x, z, [(on(x) - .004, r), (on(x) + h * .35, r), (on(x) + h * .5, r * .8), (on(x) + h, r * .72)], ink, KNOB, "detail" if ink == CR else "body", near=face(x, layer))


def box(x0, x1, y0, y1, c=0.0):
    """✂️ A field with cut corners."""
    return [(x0 + c, y0), (x1 - c, y0), (x1, y0 + c), (x1, y1 - c), (x1 - c, y1), (x0 + c, y1), (x0, y1 - c), (x0, y0 + c)] if c else [(x0, y0), (x1, y0), (x1, y1), (x0, y1)]


def finish(f, drawn, modelled, notes=None):
    """🥞 Paints every view from far to near, then writes the scale."""
    for v, view in enumerate(kit.VIEWS):
        for i, shape in enumerate(f.views[view]):
            shape["z"] = round(5 + f.near[shape["id"]][v] + .00001 * i, 5)
    f.write(drawn, modelled, notes)


def figure(scale, pen):
    f = Fig(SLUG, FOLDER, scale, pen=pen)
    f.near = {}
    return f


INSIDE, WALL, LIP, UNDER = 1.10, {"p": 1.2}, {"f": -.5, "p": 1.3}, {"p": .95}


def s50():
    f = figure(50, .13)
    prism(f, "tray-floor", "case", "v", box(-.47, .47, -.53, .53, .008), .012, .022, TE, SHELL)
    prism(f, "tray-front", "case", "u", box(.022, .142, -.53, .53), .458, .47, TE, SHELL)
    prism(f, "tray-rear", "case", "u", box(.022, .142, -.53, .53), -.47, -.458, TE, SHELL)
    prism(f, "rim-front", "case", "u", box(.12, .142, -.53, .53), .47, .473, MU, ALU)
    prism(f, "foam-plinth", "case", "v", box(-.17, .458, -.482, .482), .022, .062, MU, FOAM)
    for end, s in ENDS:
        a, b = sorted((s * .518, s * .53))
        prism(f, f"tray-end-{end}", "case", "w", box(-.458, .458, .022, .142), a, b, TE, SHELL)
        a, b = sorted((s * .53, s * .533))
        prism(f, f"rim-end-{end}", "case", "w", box(-.47, .47, .12, .142), a, b, MU, ALU)
        a, b = sorted((s * .53, s * .536))
        prism(f, f"handle-{end}", "case", "w", box(-.08, .08, .032, .118, .018), a, b, BB, ZINC)
        prism(f, f"latch-end-{end}", "case", "w", [(.262, .058), (.338, .058), (.35, .142), (.25, .142)], a, b, BB, ZINC)
        a, b = sorted((s * .536, s * .539))
        prism(f, f"handle-bar-{end}", "case", "w", [(-.06, .083), (-.05, .07), (.05, .07), (.06, .083), (.05, .09), (-.05, .09)], a, b, MU, ZINC)
        prism(f, f"latch-end-wing-{end}", "case", "w", [(.272, .085), (.3, .098), (.328, .085), (.328, .121), (.3, .108), (.272, .121)], a, b, MU, ZINC)
        a, b = sorted((s * .482, s * .518))
        prism(f, f"foam-end-{end}", "case", "w", box(-.178, .458, .022, .132), a, b, MU, FOAM)
        for name, x in (("rear", -.38), ("front", .38)):
            pin(f, f"foot-{name}-{end}", "case", x, s * .44, [(0, .017), (.012, .024)], BB, RUBBER)
        for name, m in (("rear", -1), ("front", 1)):
            pin(f, f"corner-{name}-{end}", "case", m * .4663, s * .5263, [(.004, .007), (.013, .0117), (.05, .0117), (.064, .005)], MU, ZINC)
    rope(f, "hinge-r", "case", [(-.471, .142, -.36, .009), (-.471, .142, -.24, .009)], BB, ZINC)
    rope(f, "hinge-l", "case", [(-.471, .142, .24, .009), (-.471, .142, .36, .009)], BB, ZINC)
    for end, z, ink in (("r", -.3, CR), ("l", .3, OR)):
        prism(f, f"latch-front-{end}", "case", "u", [(.058, z - .036), (.058, z + .036), (.142, z + .05), (.142, z - .05)], .47, .476, ink, ZINC, "detail")
        prism(f, f"latch-front-wing-{end}", "case", "u", [(.085, z - .028), (.098, z), (.085, z + .028), (.121, z + .028), (.108, z), (.121, z - .028)], .476, .479, BB, ZINC)
    prism(f, "front-tape", "case", "u", [(.066, -.125), (.066, .078), (.077, .092), (.083, .08), (.1, .1), (.1, -.118)], .47, .4725, CR, TAPE, "detail")
    prism(f, "front-dent", "case", "u", [(.022, .15), (.022, .25), (.031, .225), (.04, .195), (.03, .175)], .47, .4715, BB, SHELL)
    prism(f, "scuff-1", "case", "w", [(-.19, .038), (-.13, .096), (-.12, .096), (-.17, .036)], -.532, -.53, CR, SHELL, "texture")
    prism(f, "scuff-2", "case", "w", [(.12, .046), (.215, .062), (.215, .074), (.13, .056)], -.532, -.53, CR, SHELL, "texture")
    prism(f, "sticker-rest", "case", "w", [(-.34, .056), (-.262, .05), (-.236, .078), (-.252, .108), (-.34, .108)], -.532, -.53, OR, TAPE)

    prism(f, "desk", "console", "w", [(-.17, .062), (.45, .062), (.45, .125), (.4, .137), (-.17, .227)], -.45, .45, BB, STEEL)
    for end, s in ENDS:
        a, b = sorted((s * .45, s * .48))
        prism(f, f"cheek-{end}", "console", "w", [(-.156, .062), (.458, .062), (.458, .138), (.452, .143), (.4, .149), (-.168, .2405), (-.178, .236)], a, b, OR, CHEEK)
    prism(f, "armrest", "console", "w", [(.396, .128), (.452, .118), (.454, .132), (.446, .14), (.408, .143), (.396, .14)], -.45, .45, OR, VINYL, near={"p": .2415})
    prism(f, "armrest-worn", "console", "v", [(.41, -.05), (.438, -.03), (.442, .1), (.432, .19), (.414, .17), (.408, .06)], .139, .1445, CR, VINYL, "texture", near={"f": .4545, "p": .2418})
    for i in range(1, 12, 2):
        z = -.42 + .06 * i
        deck(f, f"strip-{i + 1}", -.158, .372, z - .027, z + .027, .002, TE, STEEL, 0)
    for i in range(12):
        z = -.42 + .06 * i
        for row, (x, ink) in enumerate(((-.13, OR), (-.075, OR), (-.02, MU), (.035, MU), (.09, CR))):
            if (row, i) == (3, 9):
                pin(f, "bare-shaft", "console", x, z, [(on(x) - .004, .008), (on(x) + .014, .0065)], CR, ZINC, "detail", near=face(x, 3))
            else:
                knob(f, f"knob-{row + 1}-{i + 1}", x, z, .021, .017, ink)
        deck(f, f"mute-{i + 1}", .138, .16, z - .013, z + .013, .007, OR, KNOB, 3)
        deck(f, f"slot-{i + 1}", .205, .37, z - .0055, z + .0055, .003, BB if i % 2 else TE, STEEL, 2)
    for i, z in ((0, -.42), (1, -.36), (5, -.12)):
        deck(f, f"wear-{i + 1}", .245, .335, z + .009, z + .021, .0028, CR, STEEL, 1, role="texture")
    for i, x in enumerate((.285, .302, .26, None, .274, .32, .29, .345, .266, .306, .338, .352)):
        z = -.42 + .06 * i
        if x is None:
            pin(f, "bare-stem", "console", .312, z, [(on(.312) - .004, .009), (on(.312) + .012, .007)], MU, ZINC, near=face(.312, 4))
        else:
            deck(f, f"cap-{i + 1}", x - .016, x + .016, z - .019, z + .019, .015, CR if i == 7 else MU, KNOB, 4, role="detail" if i == 7 else "body", pinch=.004)
    prism(f, "scribble", "console", "v", [(.376, -.447), (.376, .13), (.384, .118), (.388, .142), (.394, .126), (.394, -.447)], .1365, .1425, CR, TAPE, "detail", near=face(.39, 1))
    deck(f, "master-field", -.158, .392, .275, .447, .002, CR, STEEL, 0, role="detail")
    deck(f, "master-worn", .235, .372, .383, .439, .0028, MU, STEEL, 1, role="texture")
    for i, z in enumerate((.304, .361, .418)):
        knob(f, f"master-knob-{i + 1}", -.125, z, .021, .017, TE)
        knob(f, f"return-knob-{i + 1}", -.07, z, .021, .017, TE)
    knob(f, "monitor-knob", .015, .318, .036, .018, OR)
    knob(f, "phones-knob", .015, .404, .036, .018, OR)
    for i, (z, x) in enumerate(((.299, .292), (.343, .322))):
        deck(f, f"group-slot-{i + 1}", .205, .37, z - .0055, z + .0055, .004, BB, STEEL, 2)
        deck(f, f"group-cap-{i + 1}", x - .016, x + .016, z - .016, z + .016, .015, TE, KNOB, 4, pinch=.004)
    for name, z in (("r", .397), ("l", .425)):
        deck(f, f"master-slot-{name}", .235, .374, z - .005, z + .005, .004, BB, STEEL, 2)
        deck(f, f"master-cap-{name}", .341, .375, z - .0125, z + .0125, .016, OR, KNOB, 4, bone="master-faders", pinch=.004)

    prism(f, "supply", "psu", "v", box(-.44, -.22, -.5, -.186, .014), .022, .105, OR, SUPPLY)
    prism(f, "supply-face", "psu", "w", box(-.436, -.224, .026, .101, .01), -.186, -.18, CR, FACE, "detail")
    for i, z in enumerate((-.45, -.4, -.35, -.3)):
        prism(f, f"supply-vent-{i + 1}", "psu", "v", [(-.41, z - .009), (-.25, z - .004), (-.25, z + .004), (-.41, z + .009)], .105, .11, BB, SUPPLY)
    coil(f, "link-coil", -.325, .042, .06, .082, .019, 20)
    coil(f, "mains-coil", -.325, .038, .31, .068, .015, 20)
    prism(f, "link-tie", "case", "v", box(-.345, -.305, -.045, .001, .006), .058, .065, MU, TAPE)
    rope(f, "link-run", "case", [(-.215, .034, -.18, .008), (-.196, .034, -.08, .008), (-.196, .034, .3, .008), (-.178, .05, .4, .008)], BB, CABLE, slender=True)
    prism(f, "mains-plug", "case", "v", [(-.42, .425), (-.38, .425), (-.386, .478), (-.414, .478)], .022, .056, CR, CABLE, "detail")

    prism(f, "lid-top", "lid", "v", box(0, .94, -.53, .53, .008), .138, .15, TE, SHELL, near={"f": -.6, "p": 1.0})
    prism(f, "lid-front", "lid", "u", box(0, .138, -.53, .53), .928, .94, TE, SHELL, near=LIP)
    prism(f, "lid-rear", "lid", "u", box(0, .138, -.53, .53), 0, .012, TE, SHELL)
    prism(f, "lid-rim-front", "lid", "u", box(0, .022, -.53, .53), .94, .943, MU, ALU, near={"f": -.499, "p": 1.301})
    for end, s in ENDS:
        a, b = sorted((s * .518, s * .53))
        prism(f, f"lid-end-{end}", "lid", "w", box(.012, .928, 0, .138), a, b, TE, SHELL, near=WALL)
        a, b = sorted((s * .53, s * .533))
        prism(f, f"lid-rim-end-{end}", "lid", "w", box(0, .94, 0, .022), a, b, MU, ALU, near=WALL)
        a, b = sorted((s * .53, s * .536))
        prism(f, f"catch-end-{end}", "lid", "w", [(.72, 0), (.82, 0), (.808, .03), (.732, .03)], a, b, BB, ZINC, near=WALL)
        pin(f, f"lid-corner-rear-{end}", "lid", .0037, s * .5263, [(.086, .005), (.1, .0117), (.149, .0117), (.158, .007)], MU, ZINC, near=WALL)
    pin(f, "lid-corner-front-l", "lid", .9363, .5263, [(.086, .005), (.1, .0117), (.149, .0117), (.158, .007)], MU, ZINC, near={"f": -.498, "p": 1.31})
    prism(f, "lid-raw-corner", "lid", "v", [(.9425, -.5325), (.9425, -.488), (.925, -.5), (.9, -.5325)], .104, .1525, CR, SHELL, "detail", near={"f": -.498, "p": 1.31})
    prism(f, "lid-raw-hole", "lid", "w", arc(.921, .13, .009, .009, n=10), -.5345, -.5325, OR, ZINC, near={"p": 1.311})
    for end, z, ink in (("r", -.3, CR), ("l", .3, OR)):
        prism(f, f"catch-front-{end}", "lid", "u", [(0, z - .05), (0, z + .05), (.03, z + .038), (.03, z - .038)], .94, .946, ink, ZINC, "detail", near={"f": -.498, "p": 1.302})
    prism(f, "lid-foam", "lid", "v", box(.012, .928, -.518, .518), .112, .138, MU, FOAM, near={"f": -.56, "p": INSIDE})
    for i, u in enumerate((.165, .275, .385, .495, .605, .715, .825)):
        a, b = (.038, .014) if i % 2 else (.014, .038)
        prism(f, f"foam-wedge-{i + 1}", "lid", "v", [(u - a, -.486), (u + a, -.486), (u + b, .486), (u - b, .486)], .102, .112, OR, FOAM, near={"f": -.55, "p": INSIDE + .01})
    prism(f, "lid-pocket", "lid", "v", [(.59, -.2), (.8, -.2), (.8, .07), (.77, .1), (.59, .1)], .096, .102, CR, TAPE, "detail", near={"f": -.54, "p": INSIDE + .02})
    prism(f, "lid-pocket-note", "lid", "v", [(.66, -.15), (.82, -.165), (.826, -.04), (.666, -.025)], .092, .096, TE, TAPE, near={"f": -.53, "p": INSIDE + .03})
    prism(f, "end-label", "lid", "w", [(.47, .046), (.62, .046), (.632, .058), (.632, .104), (.47, .104)], -.532, -.53, CR, TAPE, "detail", near=WALL)
    prism(f, "end-label-line", "lid", "w", box(.49, .6, .068, .08), -.5335, -.532, BB, TAPE, "texture", near=WALL)
    prism(f, "lid-scuff", "lid", "w", [(.2, .05), (.315, .108), (.33, .108), (.225, .046)], -.532, -.53, CR, SHELL, "texture", near=WALL)
    prism(f, "lid-sticker", "lid", "v", arc(.36, .2, .1, .1, n=28), .15, .152, OR, TAPE, near=UNDER)
    prism(f, "lid-sticker-eye", "lid", "v", arc(.36, .2, .055, .055, n=24), .152, .1535, CR, TAPE, "texture", near={"p": .94})
    prism(f, "lid-sticker-ghost", "lid", "v", [(.52, -.34), (.7, -.3), (.672, -.09), (.52, -.12)], .15, .152, MU, SHELL, near=UNDER)
    prism(f, "lid-scratch", "lid", "v", [(.2, -.37), (.212, -.38), (.4, -.1), (.385, -.1)], .15, .152, CR, SHELL, "texture", near=UNDER)
    drawn = decisions(
        ("An open teal record-player of a case: mustard closing stripe and bullet corners, the lid behind like a stage backdrop of mustard foam with burnt-orange wedges, in front of it a brown-black desk between orange cheeks whose knobs run from orange over mustard to cream above a row of uneven mustard faders.", "Ein offener petrolfarbener Koffer wie ein Plattenspieler: senfgelber Schliessstreifen und Patronenecken, der Deckel dahinter wie ein Bühnenprospekt aus senfgelbem Schaumstoff mit gebranntorangen Keilen, davor ein braunschwarzes Pult zwischen orangen Wangen, dessen Knöpfe von Orange über Senfgelb zu Creme laufen, darunter eine Reihe ungleich stehender senfgelber Fader."),
        ("Outer box as in the realistic 1:50. Twelve strips of 60 mm stand for 24 channels of 30 mm, five knob rows for ten; knobs 42 mm (true 13), fader caps 32 x 38 mm (true 22 x 12), monitor knobs 72 mm (true 24), master caps 34 x 25 mm; walls 12 mm (true 10), closing profiles 22 mm high and 3 mm proud, corners 23 mm thick, coils 38 and 30 mm thick.", "Aussenmasse wie in der realistischen Fassung 1:50. Zwölf Züge zu 60 mm stehen für 24 Kanäle zu 30 mm, fünf Knopfreihen für zehn; Knöpfe 42 mm (wirklich 13), Faderkappen 32 x 38 mm (wirklich 22 x 12), Abhörknöpfe 72 mm (wirklich 24), Summenkappen 34 x 25 mm; Wände 12 mm (wirklich 10), Schliessprofile 22 mm hoch und 3 mm vorstehend, Ecken 23 mm dick, Ringe 38 und 30 mm dick."),
        ("Black laminate is teal, foam mustard, cheeks and armrest burnt orange; every second strip has a teal field. Traces of use: the missing lid corner as bare cream wood with a rusty hole, the bright replaced latch beside the rusted one, the fader stem without cap, the cream replacement cap, the bare shaft, the torn tape and scribble strip, worn tracks, dent, scuffs and sticker remains.", "Das schwarze Laminat ist petrolfarben, der Schaumstoff senfgelb, Wangen und Handauflage gebranntorange; jeder zweite Zug hat ein petrolfarbenes Feld. Gebrauchsspuren: die fehlende Deckelecke als blankes cremefarbenes Holz mit rostigem Loch, der helle ersetzte Verschluss neben dem verrosteten, der Faderschaft ohne Kappe, die cremefarbene Ersatzkappe, die blanke Achse, das eingerissene Klebeband und der Beschriftungsstreifen, Schleifspuren, Delle, Schrammen und Aufkleberreste."),
        ("Twelve channels and five knob rows, two group faders, half of the master knobs, the bottom edge profiles, rear connectors, screws, rivets and lettering.", "Zwölf Kanäle und fünf Knopfreihen, zwei Gruppenfader, die Hälfte der Summenknöpfe, die unteren Kantenprofile, rückseitige Buchsen, Schrauben, Nieten und Beschriftung."))
    modelled = decisions(
        ("The same case in the round, unlit solids: a hollow tray and a hollow lid of five plates each.", "Dasselbe Case als Körper, unbeleuchtete Volumen: eine hohle Wanne und ein hohler Deckel aus je fünf Platten."),
        ("Knobs are turned with a skirt and a waist, 17 mm high; fader caps are wedges of 15 mm; foam wedges 10 mm, fittings 6 mm, marks 2 mm proud.", "Knöpfe sind mit Kragen und Taille gedreht, 17 mm hoch; Faderkappen sind Keile von 15 mm; Schaumkeile 10 mm, Beschläge 6 mm, Spuren 2 mm vorstehend."),
        ("Lid and master caps move on their own bones; the slots are thin bars on the panel, not cuts.", "Deckel und Summenkappen bewegen sich an eigenen Knochen; die Schlitze sind dünne Leisten auf der Platte, keine Schnitte."),
        ("Everything the drawing omits; hands and table are loads and supports only.", "Alles, was die Zeichnung weglässt; Hände und Tisch sind nur Lasten und Auflager."))
    finish(f, drawn, modelled, NOTES)


def s100():
    f = figure(100, .1)
    prism(f, "tray-floor", "case", "v", box(-.47, .47, -.53, .53), 0, .022, TE, SHELL)
    prism(f, "tray-front", "case", "u", box(.022, .142, -.53, .53), .448, .47, TE, SHELL)
    prism(f, "tray-rear", "case", "u", box(.022, .142, -.53, .53), -.47, -.448, TE, SHELL)
    prism(f, "rim-front", "case", "u", box(.112, .142, -.53, .53), .47, .474, MU, ALU)
    prism(f, "foam-plinth", "case", "v", box(-.17, .448, -.478, .478), .022, .062, MU, FOAM)
    for end, s in ENDS:
        a, b = sorted((s * .508, s * .53))
        prism(f, f"tray-end-{end}", "case", "w", box(-.448, .448, .022, .142), a, b, TE, SHELL)
        a, b = sorted((s * .53, s * .534))
        prism(f, f"rim-end-{end}", "case", "w", box(-.47, .47, .112, .142), a, b, MU, ALU)
        a, b = sorted((s * .53, s * .538))
        prism(f, f"handle-{end}", "case", "w", box(-.09, .09, .03, .106, .02), a, b, BB, ZINC)
        prism(f, f"latch-end-{end}", "case", "w", [(.262, .05), (.338, .05), (.354, .142), (.246, .142)], a, b, BB, ZINC)
        a, b = sorted((s * .478, s * .508))
        prism(f, f"foam-end-{end}", "case", "w", box(-.178, .448, .022, .132), a, b, MU, FOAM)
        for name, m in (("rear", -1), ("front", 1)):
            pin(f, f"corner-{name}-{end}", "case", m * .4604, s * .5204, [(0, .013), (.012, .0176), (.058, .0176), (.078, .008)], MU, ZINC)
    for end, z, ink in (("r", -.3, CR), ("l", .3, OR)):
        prism(f, f"latch-front-{end}", "case", "u", [(.05, z - .04), (.05, z + .04), (.142, z + .058), (.142, z - .058)], .47, .478, ink, ZINC, "detail")
    prism(f, "front-tape", "case", "u", [(.058, -.13), (.058, .07), (.08, .1), (.096, .085), (.096, -.13)], .47, .474, CR, TAPE, "detail")
    prism(f, "scuff", "case", "w", [(-.2, .03), (-.14, .098), (-.112, .098), (-.16, .03)], -.533, -.53, CR, SHELL, "texture")
    prism(f, "sticker-rest", "case", "w", [(-.35, .042), (-.265, .042), (-.24, .07), (-.262, .1), (-.35, .1)], -.533, -.53, OR, TAPE)

    prism(f, "desk", "console", "w", [(-.17, .062), (.45, .062), (.45, .125), (.4, .137), (-.17, .227)], -.44, .44, BB, STEEL)
    for end, s in ENDS:
        a, b = sorted((s * .44, s * .478))
        prism(f, f"cheek-{end}", "console", "w", [(-.146, .062), (.456, .062), (.456, .14), (.4, .15), (-.166, .2405), (-.178, .234)], a, b, OR, CHEEK)
    prism(f, "armrest", "console", "w", [(.39, .125), (.453, .115), (.453, .139), (.402, .1455), (.39, .143)], -.44, .44, OR, VINYL, near={"p": .2415})
    prism(f, "armrest-worn", "console", "v", [(.402, -.06), (.44, -.03), (.44, .16), (.404, .19)], .1385, .1465, CR, VINYL, "texture", near={"f": .4545, "p": .2418})
    for i in range(1, 8, 2):
        z = -.395 + .09 * i
        deck(f, f"strip-{i + 1}", -.16, .345, z - .041, z + .041, .003, TE, STEEL, 0)
    for i in range(8):
        z = -.395 + .09 * i
        for row, (x, ink) in enumerate(((-.118, OR), (-.034, MU), (.05, CR))):
            if (row, i) == (1, 6):
                pin(f, "bare-shaft", "console", x, z, [(on(x) - .004, .015), (on(x) + .015, .015)], CR, ZINC, "detail", near=face(x, 3))
            else:
                knob(f, f"knob-{row + 1}-{i + 1}", x, z, .033, .018, ink)
        deck(f, f"slot-{i + 1}", .125, .342, z - .01, z + .01, .005, BB if i % 2 else TE, STEEL, 2)
    for i, x in enumerate((.225, .27, None, .19, .285, .3, .215, .255)):
        z = -.395 + .09 * i
        if x is None:
            pin(f, "bare-stem", "console", .245, z, [(on(.245) - .004, .016), (on(.245) + .014, .016)], CR, ZINC, "detail", near=face(.245, 4))
        else:
            deck(f, f"cap-{i + 1}", x - .024, x + .024, z - .03, z + .03, .018, CR if i == 4 else MU, KNOB, 4, role="detail" if i == 4 else "body", pinch=.006)
    prism(f, "scribble", "console", "v", [(.354, -.436), (.354, .09), (.37, .125), (.384, .1), (.384, -.436)], .139, .1475, CR, TAPE, "detail", near=face(.38, 1))
    deck(f, "master-field", -.16, .382, .29, .436, .003, CR, STEEL, 0, role="detail")
    for i, z in enumerate((.327, .4)):
        knob(f, f"master-knob-{i + 1}", -.118, z, .03, .018, TE)
    knob(f, "monitor-knob", .015, .363, .054, .018, OR)
    deck(f, "group-slot", .125, .36, .315, .335, .005, BB, STEEL, 2)
    deck(f, "group-cap", .216, .264, .302, .348, .018, TE, KNOB, 4, pinch=.006)
    deck(f, "master-slot", .2, .376, .398, .42, .005, BB, STEEL, 2)
    deck(f, "master-cap", .328, .378, .381, .436, .019, OR, KNOB, 4, bone="master-faders", pinch=.006)

    prism(f, "supply", "psu", "v", box(-.44, -.22, -.5, -.18, .02), .022, .102, OR, SUPPLY)
    for i, z in enumerate((-.42, -.34, -.26)):
        prism(f, f"supply-vent-{i + 1}", "psu", "v", [(-.41, z - .018), (-.25, z - .01), (-.25, z + .01), (-.41, z + .018)], .102, .11, BB, SUPPLY)
    coil(f, "link-coil", -.32, .046, .05, .08, .024, 16)
    coil(f, "mains-coil", -.32, .042, .31, .072, .02, 16)
    rope(f, "link-run", "case", [(-.215, .034, -.18, .01), (-.194, .034, -.06, .01), (-.194, .034, .38, .01)], BB, CABLE, slender=True)

    prism(f, "lid-top", "lid", "v", box(0, .94, -.53, .53), .13, .15, TE, SHELL, near={"f": -.6, "p": 1.0})
    prism(f, "lid-front", "lid", "u", box(0, .13, -.53, .53), .918, .94, TE, SHELL, near=LIP)
    prism(f, "lid-rear", "lid", "u", box(0, .13, -.53, .53), 0, .022, TE, SHELL)
    prism(f, "lid-rim-front", "lid", "u", box(0, .03, -.53, .53), .94, .944, MU, ALU, near={"f": -.499, "p": 1.301})
    for end, s in ENDS:
        a, b = sorted((s * .508, s * .53))
        prism(f, f"lid-end-{end}", "lid", "w", box(.022, .918, 0, .13), a, b, TE, SHELL, near=WALL)
        a, b = sorted((s * .53, s * .534))
        prism(f, f"lid-rim-end-{end}", "lid", "w", box(0, .94, 0, .03), a, b, MU, ALU, near=WALL)
        pin(f, f"lid-corner-rear-{end}", "lid", .0096, s * .5204, [(.072, .008), (.09, .0176), (.146, .0176), (.158, .013)], MU, ZINC, near=WALL)
    pin(f, "lid-corner-front-l", "lid", .9304, .5204, [(.072, .008), (.09, .0176), (.146, .0176), (.158, .013)], MU, ZINC, near={"f": -.498, "p": 1.31})
    prism(f, "lid-raw-corner", "lid", "v", [(.944, -.534), (.944, -.47), (.915, -.49), (.876, -.534)], .092, .154, CR, SHELL, "detail", near={"f": -.498, "p": 1.31})
    for end, z, ink in (("r", -.3, CR), ("l", .3, OR)):
        prism(f, f"catch-front-{end}", "lid", "u", [(0, z - .058), (0, z + .058), (.04, z + .044), (.04, z - .044)], .94, .948, ink, ZINC, "detail", near={"f": -.498, "p": 1.302})
    prism(f, "lid-foam", "lid", "v", box(.022, .918, -.508, .508), .112, .13, MU, FOAM, near={"f": -.56, "p": INSIDE})
    for i, u in enumerate((.2, .355, .51, .665, .82)):
        a, b = (.05, .02) if i % 2 else (.02, .05)
        prism(f, f"foam-wedge-{i + 1}", "lid", "v", [(u - a, -.47), (u + a, -.47), (u + b, .47), (u - b, .47)], .102, .112, OR, FOAM, near={"f": -.55, "p": INSIDE + .01})
    prism(f, "lid-pocket", "lid", "v", [(.57, -.21), (.79, -.21), (.79, .06), (.74, .11), (.57, .11)], .094, .102, CR, TAPE, "detail", near={"f": -.54, "p": INSIDE + .02})
    prism(f, "end-label", "lid", "w", [(.47, .048), (.62, .048), (.64, .066), (.64, .108), (.47, .108)], -.534, -.53, CR, TAPE, "detail", near=WALL)
    prism(f, "lid-sticker", "lid", "v", arc(.38, .19, .12, .12, n=22), .15, .154, OR, TAPE, near=UNDER)
    prism(f, "lid-sticker-ghost", "lid", "v", [(.5, -.35), (.71, -.31), (.68, -.08), (.5, -.11)], .15, .154, MU, SHELL, near=UNDER)
    drawn = decisions(
        ("Poster of the open case: teal shells with a mustard stripe, five orange wedges on mustard foam in the lid, a dark desk with three knob rows in orange, mustard and cream and one uneven row of fader wedges.", "Plakat des offenen Case: petrolfarbene Schalen mit senfgelbem Streifen, fünf orange Keile auf senfgelbem Schaumstoff im Deckel, ein dunkles Pult mit drei Knopfreihen in Orange, Senfgelb und Creme und einer ungleichen Reihe von Faderkeilen."),
        ("Eight strips of 90 mm with knobs of 66 mm and fader caps of 48 x 60 mm; walls 22 mm (true 10), closing profiles 30 mm high, corners 35 mm thick, coils 48 and 40 mm, slots and link cable 20 mm, pen 0.1 mm.", "Acht Züge zu 90 mm mit Knöpfen von 66 mm und Faderkappen von 48 x 60 mm; Wände 22 mm (wirklich 10), Schliessprofile 30 mm hoch, Ecken 35 mm dick, Ringe 48 und 40 mm, Schlitze und Verbindungskabel 20 mm, Stift 0,1 mm."),
        ("Against 1:50: the floor takes the feet in and reaches the ground, latches and handles are plain plates, one monitor knob and one group fader stand for two, the two master caps are one bar. Kept traces: bare lid corner, bright and rusted latch, fader stem without cap, cream replacement cap, bare shaft, torn tape and scribble strip, one scuff, sticker remains.", "Gegenüber 1:50: der Boden nimmt die Füsse auf und reicht bis zum Grund, Verschlüsse und Griffe sind schlichte Platten, ein Abhörknopf und ein Gruppenfader stehen für zwei, die zwei Summenkappen sind ein Balken. Erhaltene Spuren: blanke Deckelecke, heller und verrosteter Verschluss, Faderschaft ohne Kappe, cremefarbene Ersatzkappe, blanke Achse, eingerissenes Klebeband und Beschriftungsstreifen, eine Schramme, Aufkleberreste."),
        ("Mute buttons, latch wings, handle bars, hinges, end catches, mains plug, cable tie, front panel of the supply, worn tracks, dent, pocket note, scratch.", "Stummschalttasten, Verschlussflügel, Griffbügel, Scharniere, seitliche Fangplatten, Netzstecker, Kabelbinder, Netzteilfront, Schleifspuren, Delle, Zettel in der Tasche, Kratzer."))
    modelled = decisions(
        ("The poster in the round, unlit solids; tray and lid stay hollow.", "Das Plakat als Körper, unbeleuchtete Volumen; Wanne und Deckel bleiben hohl."),
        ("Knobs 18 mm high with a skirt, fader wedges 18 mm, foam wedges 10 mm, fittings 8 mm, marks 3 to 4 mm proud.", "Knöpfe 18 mm hoch mit Kragen, Faderkeile 18 mm, Schaumkeile 10 mm, Beschläge 8 mm, Spuren 3 bis 4 mm vorstehend."),
        ("Lid and master bar move on their own bones; the coils are closed hoses.", "Deckel und Summenbalken bewegen sich an eigenen Knochen; die Ringe sind geschlossene Schläuche."),
        ("Everything the drawing of this scale omits.", "Alles, was die Zeichnung dieses Massstabs weglässt."))
    finish(f, drawn, modelled)


def s200():
    f = figure(200, .1)
    prism(f, "tray-floor", "case", "v", box(-.47, .47, -.53, .53), 0, .03, TE, SHELL)
    prism(f, "tray-front", "case", "u", box(.03, .142, -.53, .53), .434, .47, TE, SHELL)
    prism(f, "tray-rear", "case", "u", box(.03, .142, -.53, .53), -.47, -.434, TE, SHELL)
    prism(f, "rim-front", "case", "u", box(.1, .142, -.53, .53), .47, .476, MU, ALU)
    for end, s in ENDS:
        a, b = sorted((s * .494, s * .53))
        prism(f, f"tray-end-{end}", "case", "w", box(-.434, .434, .03, .142), a, b, TE, SHELL)
        a, b = sorted((s * .53, s * .536))
        prism(f, f"rim-end-{end}", "case", "w", box(-.47, .47, .1, .142), a, b, MU, ALU)
        prism(f, f"handle-{end}", "case", "w", [(-.1, .024), (.1, .024), (.12, .1), (-.12, .1)], a, b, BB, ZINC)
    for end, z, ink in (("r", -.3, CR), ("l", .3, OR)):
        prism(f, f"latch-front-{end}", "case", "u", [(.036, z - .056), (.036, z + .056), (.142, z + .076), (.142, z - .076)], .47, .479, ink, ZINC, "detail")

    prism(f, "desk", "console", "w", [(-.17, .03), (.434, .03), (.434, .1316), (-.17, .227)], -.43, .43, BB, STEEL)
    for end, s in ENDS:
        a, b = sorted((s * .43, s * .48))
        prism(f, f"cheek-{end}", "console", "w", [(-.13, .03), (.434, .03), (.434, .144), (-.16, .238), (-.17, .232)], a, b, OR, CHEEK)
    deck(f, "armrest", .374, .432, -.43, .43, .008, OR, VINYL, 0)
    for i in (1, 3):
        z = -.35 + .165 * i
        deck(f, f"strip-{i + 1}", -.165, .36, z - .078, z + .078, .005, TE, STEEL, 0)
    for i, x in enumerate((.25, .19, .285, .225)):
        z = -.35 + .165 * i
        knob(f, f"knob-1-{i + 1}", -.095, z, .052, .02, OR)
        knob(f, f"knob-2-{i + 1}", .035, z, .052, .02, CR if i == 3 else MU)
        deck(f, f"slot-{i + 1}", .115, .355, z - .019, z + .019, .009, BB if i % 2 else TE, STEEL, 2)
        deck(f, f"cap-{i + 1}", x - .034, x + .034, z - .052, z + .052, .024, CR if i == 2 else MU, KNOB, 4, role="detail" if i == 2 else "body", pinch=.008)
    deck(f, "master-field", -.165, .36, .245, .425, .005, CR, STEEL, 0, role="detail")
    knob(f, "monitor-knob", -.075, .335, .068, .02, TE)
    deck(f, "master-slot", .1, .355, .317, .353, .009, BB, STEEL, 2)
    deck(f, "master-cap", .3, .37, .275, .395, .025, OR, KNOB, 4, bone="master-faders", pinch=.008)

    prism(f, "supply", "psu", "v", box(-.434, -.215, -.494, -.19), .03, .11, OR, SUPPLY)
    prism(f, "supply-vent", "psu", "v", [(-.405, -.39), (-.245, -.365), (-.245, -.315), (-.405, -.29)], .11, .116, BB, SUPPLY)
    coil(f, "cable-coil", -.31, .062, .12, .085, .032, 14)

    prism(f, "lid-top", "lid", "v", box(0, .94, -.53, .53), .124, .15, TE, SHELL, near={"f": -.6, "p": 1.0})
    prism(f, "lid-front", "lid", "u", box(0, .124, -.53, .53), .904, .94, TE, SHELL, near=LIP)
    prism(f, "lid-rear", "lid", "u", box(0, .124, -.53, .53), 0, .036, TE, SHELL)
    prism(f, "lid-rim-front", "lid", "u", box(0, .042, -.53, .53), .94, .946, MU, ALU, near={"f": -.499, "p": 1.301})
    for end, s in ENDS:
        a, b = sorted((s * .494, s * .53))
        prism(f, f"lid-end-{end}", "lid", "w", box(.036, .904, 0, .124), a, b, TE, SHELL, near=WALL)
        a, b = sorted((s * .53, s * .536))
        prism(f, f"lid-rim-end-{end}", "lid", "w", box(0, .94, 0, .042), a, b, MU, ALU, near=WALL)
    prism(f, "lid-raw-corner", "lid", "v", [(.946, -.536), (.946, -.43), (.89, -.46), (.83, -.536)], .076, .156, CR, SHELL, "detail", near={"f": -.498, "p": 1.31})
    prism(f, "lid-foam", "lid", "v", box(.036, .904, -.494, .494), .11, .124, MU, FOAM, near={"f": -.56, "p": INSIDE})
    for i, u in enumerate((.27, .5, .73)):
        a, b = (.078, .032) if i % 2 else (.032, .078)
        prism(f, f"foam-wedge-{i + 1}", "lid", "v", [(u - a, -.45), (u + a, -.45), (u + b, .45), (u - b, .45)], .1, .11, OR, FOAM, near={"f": -.55, "p": INSIDE + .01})
    prism(f, "lid-sticker", "lid", "v", arc(.42, .13, .16, .16, n=16), .15, .156, OR, TAPE, near=UNDER)
    drawn = decisions(
        ("Stencil: a teal L with a mustard stripe, three orange wedges on mustard in the lid, a dark wedge of a desk with two rows of discs and four fader blocks.", "Schablone: ein petrolfarbenes L mit senfgelbem Streifen, drei orange Keile auf Senfgelb im Deckel, ein dunkler Pultkeil mit zwei Reihen Scheiben und vier Faderblöcken."),
        ("Four strips of 165 mm with knobs of 104 mm and caps of 68 x 104 mm; walls 36 mm (true 10), closing profiles 42 mm high, cheeks 50 mm (true 30), slots 38 mm, coil 64 mm thick, latches 112 to 152 mm wide.", "Vier Züge zu 165 mm mit Knöpfen von 104 mm und Kappen von 68 x 104 mm; Wände 36 mm (wirklich 10), Schliessprofile 42 mm hoch, Wangen 50 mm (wirklich 30), Schlitze 38 mm, Kabelring 64 mm dick, Verschlüsse 112 bis 152 mm breit."),
        ("Against 1:100: the desk reaches down to the floor and takes the foam in, one coil stands for all cables, one vent for the supply, one knob, slot and cap for the master section. Kept traces: bare lid corner, bright and rusted latch, cream replacement cap, one odd knob, the sticker.", "Gegenüber 1:100: das Pult reicht bis zum Boden und nimmt den Schaumstoff auf, ein Ring steht für alle Kabel, ein Schlitz für das Netzteil, ein Knopf, ein Schlitz und eine Kappe für die Summensektion. Erhaltene Spuren: blanke Deckelecke, heller und verrosteter Verschluss, cremefarbene Ersatzkappe, ein fremder Knopf, der Aufkleber."),
        ("Bullet corners, end latches, catches, tapes, label, pocket, scribble strip, scuffs, bare shaft and stem, group fader, link cable.", "Patronenecken, seitliche Verschlüsse, Fangplatten, Klebebänder, Etikett, Tasche, Beschriftungsstreifen, Schrammen, blanke Achse und blanker Schaft, Gruppenfader, Verbindungskabel."))
    modelled = decisions(
        ("The stencil in the round, unlit solids; tray and lid stay hollow.", "Die Schablone als Körper, unbeleuchtete Volumen; Wanne und Deckel bleiben hohl."),
        ("Knobs 20 mm high, fader blocks 24 mm, foam wedges 10 mm, marks and fittings 6 to 9 mm proud.", "Knöpfe 20 mm hoch, Faderblöcke 24 mm, Schaumkeile 10 mm, Spuren und Beschläge 6 bis 9 mm vorstehend."),
        ("Lid and master cap move on their own bones.", "Deckel und Summenkappe bewegen sich an eigenen Knochen."),
        ("Everything the drawing of this scale omits.", "Alles, was die Zeichnung dieses Massstabs weglässt."))
    finish(f, drawn, modelled)


def s500():
    f = figure(500, .1)
    prism(f, "tray-floor", "case", "v", box(-.47, .47, -.53, .53), 0, .04, TE, SHELL)
    prism(f, "tray-front", "case", "u", box(.04, .142, -.53, .53), .4, .47, TE, SHELL)
    prism(f, "tray-rear", "case", "u", box(.04, .142, -.53, .53), -.47, -.4, TE, SHELL)
    prism(f, "rim-front", "case", "u", box(.066, .142, -.53, .53), .47, .476, MU, ALU)
    for end, s in ENDS:
        a, b = sorted((s * .53, s * .536))
        prism(f, f"rim-end-{end}", "case", "w", box(-.47, .47, .066, .142), a, b, MU, ALU)
        a, b = sorted((s * .46, s * .53))
        prism(f, f"tray-end-{end}", "case", "w", box(-.4, .4, .04, .142), a, b, TE, SHELL)
        a, b = sorted((s * .37, s * .46))
        prism(f, f"cheek-{end}", "console", "w", [(-.17, .04), (.4, .04), (.4, .155), (-.17, .24)], a, b, OR, CHEEK)
    prism(f, "desk", "console", "w", [(-.17, .04), (.4, .04), (.4, .137), (-.17, .227)], -.37, .37, BB, STEEL)
    for i, (z, ink) in enumerate(((-.235, MU), (0, MU), (.235, OR))):
        knob(f, f"knob-{i + 1}", -.06, z, .085, .024, ink)
    deck(f, "cap-1", .16, .28, -.31, -.16, .03, MU, KNOB, 4, pinch=.01)
    deck(f, "cap-2", .22, .34, -.075, .075, .03, CR, KNOB, 4, role="detail", pinch=.01)
    deck(f, "master-cap", .25, .37, .16, .31, .03, OR, KNOB, 4, bone="master-faders", pinch=.01)
    prism(f, "supply", "psu", "v", box(-.4, -.21, -.46, -.12), .04, .112, OR, SUPPLY)

    prism(f, "lid-top", "lid", "v", box(0, .94, -.53, .53), .12, .15, TE, SHELL, near={"f": -.6, "p": 1.0})
    prism(f, "lid-front", "lid", "u", box(0, .12, -.53, .53), .86, .94, TE, SHELL, near=LIP)
    prism(f, "lid-rear", "lid", "u", box(0, .12, -.53, .53), 0, .08, TE, SHELL)
    for end, s in ENDS:
        a, b = sorted((s * .45, s * .53))
        prism(f, f"lid-end-{end}", "lid", "w", box(.08, .86, 0, .12), a, b, TE, SHELL, near=WALL)
    prism(f, "lid-foam", "lid", "v", box(.08, .86, -.45, .45), .108, .12, MU, FOAM, near={"f": -.56, "p": INSIDE})
    prism(f, "foam-wedge-1", "lid", "v", [(.27, -.4), (.37, -.4), (.45, .4), (.27, .4)], .098, .108, OR, FOAM, near={"f": -.55, "p": INSIDE + .01})
    prism(f, "foam-wedge-2", "lid", "v", [(.56, -.4), (.76, -.4), (.76, .4), (.66, .4)], .098, .108, OR, FOAM, near={"f": -.55, "p": INSIDE + .01})
    drawn = decisions(
        ("Pictogram: a teal L with a mustard stripe, two orange wedges on mustard in its back, a dark desk with three discs and three blocks in its lap.", "Piktogramm: ein petrolfarbenes L mit senfgelbem Streifen, zwei orange Keile auf Senfgelb im Rücken, ein dunkles Pult mit drei Scheiben und drei Blöcken im Schoss."),
        ("Outer box as in the realistic 1:500. Tray walls 70 mm and lid walls 80 mm (true 10), cheeks 90 mm (true 30), closing profile of the tray 76 mm (true 30), knobs 170 mm, fader blocks 120 x 150 mm, supply 190 x 340 mm.", "Aussenmasse wie in der realistischen Fassung 1:500. Wannenwände 70 mm und Deckelwände 80 mm (wirklich 10), Wangen 90 mm (wirklich 30), Schliessprofil der Wanne 76 mm (wirklich 30), Knöpfe 170 mm, Faderblöcke 120 x 150 mm, Netzteil 190 x 340 mm."),
        ("Against 1:200: one disc and one block stand for eight channels, the orange block is the master fader and still moves; the cream block keeps the replacement cap as the one trace of use.", "Gegenüber 1:200: eine Scheibe und ein Block stehen für acht Kanäle, der orange Block ist der Summenfader und bewegt sich weiterhin; der cremefarbene Block bewahrt die Ersatzkappe als einzige Gebrauchsspur."),
        ("Closing profile of the lid, latches, handles, armrest, slots, strips, master field, cables, bare lid corner, sticker.", "Schliessprofil des Deckels, Verschlüsse, Griffe, Handauflage, Schlitze, Züge, Summenfeld, Kabel, blanke Deckelecke, Aufkleber."))
    modelled = decisions(
        ("The pictogram in the round, unlit solids; tray and lid stay hollow.", "Das Piktogramm als Körper, unbeleuchtete Volumen; Wanne und Deckel bleiben hohl."),
        ("Discs 24 mm and blocks 30 mm high, foam wedges 10 mm proud.", "Scheiben 24 mm und Blöcke 30 mm hoch, Schaumkeile 10 mm vorstehend."),
        ("Lid and master block move on their own bones.", "Deckel und Summenblock bewegen sich an eigenen Knochen."),
        ("Everything the drawing of this scale omits.", "Alles, was die Zeichnung dieses Massstabs weglässt."))
    finish(f, drawn, modelled)


if __name__ == "__main__":
    for scale in (s50, s100, s200, s500):
        scale()
