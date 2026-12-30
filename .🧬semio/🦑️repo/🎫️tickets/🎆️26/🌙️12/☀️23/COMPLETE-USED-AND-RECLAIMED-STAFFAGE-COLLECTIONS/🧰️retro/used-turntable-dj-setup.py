"""🎧️ Retro: used DJ turntable setup in its open coffin case, every scale drawn for itself.

Numbers are rest-pose metres (ahead, up, left); on the X stand they are the frame of each arm (along, across, left).

@see ../style-notes-retro.md
@see ../reports/used-turntable-dj-setup.md
"""
import sys
from pathlib import Path
K = Path(__file__).resolve().parents[1]
T2 = next(K.parents[2].glob("*11/*30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES"))
sys.path.insert(0, str(next(T2.glob("*retro/retro_c_kit.py")).parent))
import retro_c_kit as kit, own
from retro_c_kit import Fig, decisions, arc
kit.STUDY = next(K.glob("*generated")) / "retro" / "study"
kit.CREATED = "2026-12-24"

SLUG, FOLDER = "used-turntable-dj-setup", "🔌️appliances/used-turntable-dj-setup"
SHELL, ALU, ZINC, FOAM, DECK, BASE, PLATTER, FELT, ARM, STEEL, KNOB, CUP, LEATHER, CABLE, STAND, RUBBER, TAPE = "case-laminate", "alu-profile", "zinc-steel", "case-foam", "deck-alu", "deck-rubber", "platter-alu", "felt", "tonearm-alu", "mixer-steel", "knob-plastic", "phones-plastic", "leatherette", "cable-pvc", "stand-steel", "rubber", "gaffer-tape"
OR, MU, TE, BB, CR = "burnt-orange-flat", "mustard-flat", "teal-flat", "brown-black", "cream"
ENDS = (("l", -1), ("r", 1))
DECKS = (("l", -.6315), ("r", .1785))
NOTES = {"en": "Retro rendition drawn by hand for each scale on the rig of the used DJ turntable setup: a teal coffin case with mustard edge bands and ball corners, in it two cream decks with brown-black slipmats on mustard platters and burnt-orange tonearms, between them a brown-black mixer with teal headphones; the X stand on the lid is one brown-black and one burnt-orange arm. The black laminate is teal so that brown-black stays free for slipmats, mixer and slots.", "de": "Retro-Fassung, für jeden Massstab von Hand auf dem Rig des gebrauchten DJ-Setups gezeichnet: ein petrolfarbenes Coffin-Case mit senfgelben Kantenbändern und Kugelecken, darin zwei cremefarbene Plattenspieler mit braunschwarzen Slipmats auf senfgelben Tellern und gebranntorangen Tonarmen, dazwischen ein braunschwarzes Mischpult mit petrolfarbenem Kopfhörer; der X-Ständer auf dem Deckel hat einen braunschwarzen und einen gebranntorangen Arm. Das schwarze Laminat ist petrolfarben, damit Braunschwarz für Slipmats, Mischpult und Schlitze frei bleibt."}


def note(f, id, world, near=None):
    """📍 Keeps the nearest rest point of a part per view for the paint order; `near` overrides single views (e, f, p)."""
    seen = {"e": -min(p[2] for p in world), "f": max(p[0] for p in world), "p": max(p[1] for p in world)}
    f.near[id] = tuple({**seen, **(near or {})}[k] for k in "efp")


def chords(outline, along):
    """📏️ The one chord of an outline at every corner along its first (0) or second (1) axis, None when the outline doubles back."""
    out, m = [], len(outline)
    corners = sorted({p[along] for p in outline})
    stops = [t for a, b in zip(corners, corners[1:]) for t in (a, (a + b) / 2)] + [corners[-1]]
    for t in stops:
        crossings = []
        for p, q in zip(outline, outline[1:] + outline[:1]):
            low, high = sorted((p[along], q[along]))
            if low <= t <= high:
                crossings += [p[1 - along], q[1 - along]] if low == high else [p[1 - along] + (q[1 - along] - p[1 - along]) * (t - p[along]) / (q[along] - p[along])]
        if t not in corners:
            if len(crossings) > 2:
                return None
            continue
        out.append((t, min(crossings), max(crossings)))
    return out


def leaf(f, bone, sweep, outline, a, b):
    """🍃️ The drawing of a plate as a member (rectangle) or a loft of its chords: unlike an extruded outline both are ranked by their real nearest point in every view, so the lid covers the decks when it is shut."""
    place = {"w": lambda p, q, t: (p, q, t), "v": lambda p, q, t: (p, t, q), "u": lambda p, q, t: (t, p, q)}[sweep]
    if len(outline) == 4 and len({p for p, _ in outline}) == len({q for _, q in outline}) == 2 and f.rest[bone]["u"] == [1, 0, 0]:
        corners = [f.loc(bone, place(p, q, t)) for p, q in outline for t in (a, b)]
        low, high = ([side(c[i] for c in corners) for i in range(3)] for side in (min, max))
        middle = [kit.r5((l + h) / 2) for l, h in zip(low, high)]
        return {"kind": "member", "from": {"x": low[0], "y": middle[1], "z": middle[2]}, "to": {"x": high[0], "y": middle[1], "z": middle[2]}, "section": {"kind": "rect", "w": kit.r5(high[1] - low[1]), "h": kit.r5(high[2] - low[2])}}
    for along in (0, 1):
        rows = chords(outline, along)
        if rows is None:
            continue
        across, deep = place(*((0, 1) if along == 0 else (1, 0)), 0), place(0, 0, 1)
        put = (lambda t, c: place(t, c, (a + b) / 2)) if along == 0 else (lambda t, c: place(c, t, (a + b) / 2))
        return {"kind": "loft", "sections": [f.section(bone, put(t, (l + h) / 2), max((h - l) / 2, .0005), abs(b - a) / 2, 40, across, deep) for t, l, h in rows]}
    return None


def prism(f, id, bone, sweep, outline, a, b, ink, material, role="body", near=None, **kw):
    """🧱 A plate: its outline (ahead, up), (ahead, left) or (up, left) swept along "w", "v" or "u" from a to b; platters and tonearms stand upright, their own u points up and their v backwards."""
    x, y, z = f.rest[bone]["o"]
    upright = bone[:4] in ("plat", "arm-")
    own_sweep = {"w": "w", "v": "u", "u": "v"}[sweep] if upright else sweep
    points, low, high = {
        "w": lambda: ([(q - y, x - p) if upright else (p - x, q - y) for p, q in outline], a - z, b - z),
        "v": lambda: ([(x - p, q - z) if upright else (p - x, q - z) for p, q in outline], a - y, b - y),
        "u": lambda: ([(p - y, q - z) for p, q in outline], *((x - b, x - a) if upright else (a - x, b - x)))}[sweep]()
    lift = z if sweep == "w" else 0
    drawn = leaf(f, bone, sweep, outline, a, b) or {"kind": "poly", "points": kit.pts(points), "closed": True, "solid": {"kind": "extruded", "sweep": own_sweep, "z0": kit.r5(low + lift), "z1": kit.r5(high + lift)}}
    f.shape(kit.VIEWS, {**f.base(id, bone, ink, 0, role, **kw), **drawn})
    f.solid(id, "extrude", bone, ink, material, role, {"profile": kit.pts([(q, p) for p, q in points] if own_sweep == "v" else points), "plane": {"w": "xy", "v": "zx", "u": "yz"}[own_sweep], "from": kit.r5(low), "to": kit.r5(high)})
    spread = {"w": lambda p, q, t: (p, q, t), "v": lambda p, q, t: (p, t, q), "u": lambda p, q, t: (t, p, q)}[sweep]
    note(f, id, [spread(p, q, t) for p, q in outline for t in (a, b)], near)


def pin(f, id, bone, x, z, levels, ink, material, role="body", near=None, n=2, **kw):
    """🔘 A turned part standing upright: (height, radius) from the foot to the crown."""
    f._loft(id, bone, [f.section(bone, (x, y, z), r, r, n, kit.Z, kit.X) for y, r in levels], ink, material, 0, role, kit.VIEWS, True, kw)
    note(f, id, [(x + p * r, y, z + q * r) for y, r in levels for p, q in ((1, 0), (-1, 0), (0, 1), (0, -1))], near)


def lathe(f, id, bone, profile, ink, material, role="body", **kw):
    """💿️ A part turned about the upright axis of its platter: (height over the deck, radius)."""
    x, y, z = f.rest[bone]["o"]
    f.turned(id, bone, profile, ink, material, 0, role, views=(), **kw)
    f._loft(id, bone, [f.section(bone, (x, y + u, z), r, r, 2, kit.Z, kit.X) for u, r in profile if r], ink, material, 0, role, kit.VIEWS, False, kw)
    note(f, id, [(x + p * r, y + u, z + q * r) for u, r in profile for p, q in ((1, 0), (0, -1))])


def rope(f, id, bone, stations, ink, material, near=None, **kw):
    f.path(id, bone, stations, ink, material, 0, **kw)
    note(f, id, [(x + p * r, y + p * r, z + p * r) for x, y, z, r in stations for p in (1, -1)], near)


def bead(f, id, bone, centre, r, ink, material):
    f.orb(id, bone, centre, (r, r, r), ink, material, 0)
    note(f, id, [tuple(c + s * r for c in centre) for s in (1, -1)])


def tip(f, arm, u, v=0.0):
    rows, o = f.basis(arm)
    return tuple(o[i] + u * rows[0][i] + v * rows[1][i] for i in range(2))


def strut(f, arm, outline, z0, z1, ink, part="tube"):
    """❌️ One flat piece of the X: its outline (along, across) in the frame of its arm."""
    f.slab(f"{arm}-{part}", arm, outline, z0, z1, ink, STAND, 0, world=False, views=())
    f.limb(f"{arm}-{part}", arm, [(u, 0, high, (z1 - z0) / 2, 40, (z0 + z1) / 2 - f.rest[arm]["o"][2]) for u, _, high in chords(outline, 0)], ink, STAND, 0, d3=False)
    note(f, f"{arm}-{part}", [(*tip(f, arm, u, v), z) for u, v in outline for z in (z0, z1)])


def cross(f, id, arm, u, z0, z1, r, ink, material):
    x, y = tip(f, arm, u)
    rope(f, id, arm, [(x, y, z0, r), (x, y, z1, r)], ink, material)


def box(x0, x1, y0, y1, c=0.0):
    """✂️ A field with cut corners."""
    return [(x0 + c, y0), (x1 - c, y0), (x1, y0 + c), (x1, y1 - c), (x1 - c, y1), (x0 + c, y1), (x0, y1 - c), (x0, y0 + c)] if c else [(x0, y0), (x1, y0), (x1, y1), (x0, y1)]


def ring(x, z, r1, r0, a0, a1, n):
    """🌙 A piece of a ring lying flat."""
    return arc(x, z, r1, r1, a0, a1, n) + arc(x, z, r0, r0, a1, a0, n)


def bow(z, a1, b1, a0, b0, n):
    """🎧️ The headband: half an oval ring behind the cups."""
    return arc(0, z, a1, b1, 0, 180, n) + arc(0, z, a0, b0, 180, 0, n)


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


def s50():
    f = figure(50, .13)
    prism(f, "case-floor", "case", "v", box(-.635, .635, -.5, -.06), .008, .018, TE, SHELL)
    prism(f, "case-foam", "case", "v", box(-.635, .635, -.5, -.06), .018, .028, OR, FOAM)
    prism(f, "case-front", "case", "w", box(-.645, .645, .008, .121), -.51, -.5, TE, SHELL)
    prism(f, "case-rear", "case", "w", box(-.645, .645, .008, .121), -.06, -.05, TE, SHELL)
    prism(f, "case-rim-front", "case", "w", box(-.647, .647, .121, .133), -.512, -.498, MU, ALU, "detail")
    prism(f, "case-rim-rear", "case", "w", box(-.647, .647, .121, .133), -.062, -.048, MU, ALU, "detail")
    prism(f, "lid-top", "lid", "v", box(-.645, .645, .05, .51), .105, .115, TE, SHELL)
    prism(f, "lid-lining", "lid", "v", box(-.635, .635, .06, .5), .085, .105, OR, FOAM)
    prism(f, "lid-front", "lid", "w", box(-.645, .645, .012, .105), .05, .06, TE, SHELL)
    prism(f, "lid-rear", "lid", "w", box(-.645, .645, .012, .105), .5, .51, TE, SHELL)
    prism(f, "lid-rim-front", "lid", "w", box(-.647, .647, 0, .012), .048, .062, MU, ALU, "detail")
    prism(f, "lid-rim-rear", "lid", "w", box(-.647, .647, 0, .012), .498, .512, MU, ALU, "detail")
    for end, s in ENDS:
        a, b = sorted((s * .635, s * .645))
        prism(f, f"case-end-{end}", "case", "u", box(.008, .121, -.5, -.06), a, b, TE, SHELL)
        prism(f, f"lid-end-{end}", "lid", "u", box(.012, .105, .06, .5), a, b, TE, SHELL)
        a, b = sorted((s * .633, s * .647))
        prism(f, f"case-rim-{end}", "case", "u", box(.121, .133, -.498, -.062), a, b, MU, ALU, "detail")
        prism(f, f"lid-rim-{end}", "lid", "u", box(0, .012, .062, .498), a, b, MU, ALU, "detail")
        a, b = sorted((s * .165, s * .175))
        prism(f, f"case-divider-{end}", "case", "u", box(.028, .125, -.5, -.14), a, b, TE, SHELL)
        a, b = sorted((s * .645, s * .651))
        prism(f, f"case-handle-{end}", "case", "u", box(.024, .114, -.36, -.2, .018), a, b, BB, ZINC)
        a, b = sorted((s * .651, s * .654))
        prism(f, f"case-grip-{end}", "case", "u", [(.076, -.345), (.062, -.33), (.062, -.23), (.076, -.215), (.09, -.23), (.09, -.33)], a, b, MU, ZINC)
        for side, z, y in (("front", -.498, .02), ("rear", -.062, .02)):
            bead(f, f"case-corner-{side}-{end}", "case", (s * .633, y, z), .02, OR if (side, end) == ("front", "l") else MU, ZINC)
        for side, z in (("front", .062), ("rear", .498)):
            bead(f, f"lid-corner-{side}-{end}", "lid", (s * .633, .103, z), .02, OR if (side, end) == ("rear", "r") else MU, ZINC)
        x = s * .4
        for side, z0, z1, w0, w1 in (("front", -.518, -.512, -.521, -.518), ("rear", -.048, -.042, -.042, -.039)):
            plate = CR if (side, end) == ("front", "r") else BB
            prism(f, f"case-latch-{side}-{end}", "case", "w", [(x - .036, .07), (x + .036, .07), (x + .052, .13), (x - .052, .13)], z0, z1, plate, ZINC, "detail" if plate == CR else "body")
            prism(f, f"case-wing-{side}-{end}", "case", "w", [(x - .03, .084), (x, .098), (x + .03, .084), (x + .03, .12), (x, .106), (x - .03, .12)], w0, w1, BB if plate == CR else MU, ZINC)
        for side, z0, z1 in (("front", .042, .048), ("rear", .512, .518)):
            prism(f, f"lid-latch-{side}-{end}", "lid", "w", [(x - .052, .003), (x + .052, .003), (x + .034, .05), (x - .034, .05)], z0, z1, BB, ZINC)
    prism(f, "case-sticker", "case", "w", [(-.27, .034), (-.17, .026), (-.142, .05), (-.158, .094), (-.262, .1)], -.5125, -.51, OR, TAPE)
    prism(f, "case-label", "case", "w", box(.18, .262, .042, .078), -.5125, -.51, CR, TAPE, "detail")
    prism(f, "case-scratch-1", "case", "w", [(-.56, .044), (-.47, .064), (-.462, .056), (-.55, .034)], -.512, -.51, CR, SHELL, "texture")
    prism(f, "case-scratch-2", "case", "w", [(.02, .022), (.14, .03), (.15, .04), (.03, .034)], -.512, -.51, CR, SHELL, "texture")
    prism(f, "case-dent", "case", "w", [(.03, .133), (.09, .133), (.068, .122), (.046, .124)], -.5135, -.512, BB, ALU)

    for end, x in DECKS:
        d, p, a = f"deck-{end}", f"platter-{end}", f"arm-{end}"
        prism(f, f"{d}-base", d, "v", box(x, x + .453, -.4965, -.1435, .012), .028, .095, BB, BASE)
        prism(f, f"{d}-cabinet", d, "v", box(x, x + .453, -.4965, -.1435, .012), .095, .133, CR, DECK, "detail")
        prism(f, f"{d}-bare-paint", d, "v", [(x + .006, -.491), (x + .058, -.491), (x + .066, -.474), (x + .05, -.457), (x + .008, -.461)], .133, .134, MU, DECK, "texture")
        prism(f, f"{d}-start", d, "v", box(x + .012, x + .046, -.486, -.466, .003), .134, .139, OR, KNOB)
        pin(f, f"{d}-dial", d, x + .038, -.4345, [(.133, .021), (.145, .021), (.149, .015)], TE, DECK)
        pin(f, f"{d}-light", d, x + .36, -.4625, [(.133, .0095), (.158, .0075), (.163, .005)], MU, DECK)
        prism(f, f"{d}-pitch-slot", d, "v", box(x + .417, x + .43, -.43, -.27), .133, .1345, BB, DECK)
        z = -.39 if end == "l" else -.352
        prism(f, f"{d}-pitch-cap", d, "v", box(x + .409, x + .438, z - .011, z + .011, .004), .1345, .144, OR, KNOB)
        for i, h in enumerate((.075, .335)):
            prism(f, f"{d}-hinge-{i + 1}", d, "v", box(x + h, x + h + .034, -.159, -.146), .133, .1345, BB, DECK)
        lathe(f, f"{p}-disc", p, [(0, 0), (0, .166), (.005, .166), (.013, .1605), (.016, .1605), (.016, 0)], MU, PLATTER)
        lathe(f, f"{p}-mat", p, [(.016, 0), (.016, .147), (.019, .147), (.019, 0)], BB, FELT)
        lathe(f, f"{p}-spindle", p, [(.0215, 0), (.0215, .008), (.029, .006), (.031, 0)], CR, PLATTER, "detail")
        pin(f, f"{d}-arm-base", d, x + .386, -.2095, [(.133, .036), (.138, .036), (.142, .032)], TE, DECK)
        pin(f, f"{d}-arm-tower", d, x + .386, -.2095, [(.142, .023), (.166, .021), (.177, .015)], BB, ARM)
        pin(f, f"{d}-arm-rest", d, x + .386, -.31, [(.133, .009), (.15, .006), (.18, .006)], BB, ARM)
        pin(f, f"{a}-housing", a, x + .386, -.2095, [(.177, .013), (.194, .013), (.199, .009)], MU, ARM)
        rope(f, f"{a}-tube", a, [(x + .386, .188, -.136, .006), (x + .386, .188, -.2095, .008), (x + .388, .188, -.275, .0075), (x + .396, .188, -.32, .007), (x + .395, .188, -.36, .0065), (x + .387, .188, -.4, .006), (x + .383, .188, -.428, .0055)], OR, ARM, slender=True, near={"p": .1965})
        rope(f, f"{a}-weight", a, [(x + .386, .188, -.181, .012), (x + .386, .188, -.174, .016), (x + .386, .188, -.148, .016), (x + .386, .188, -.141, .011)], BB, ARM)
        prism(f, f"{a}-headshell", a, "v", [(x + .377, -.418), (x + .389, -.418), (x + .392, -.462), (x + .386, -.4695), (x + .371, -.4695), (x + .37, -.462)], .181, .191, TE, ARM)
        prism(f, f"{a}-cartridge", a, "u", [(.181, -.441), (.181, -.463), (.16, -.459), (.154, -.452), (.166, -.441)], x + .373, x + .389, BB, KNOB)
    prism(f, "deck-r-scratch", "deck-r", "v", [(.34, -.49), (.47, -.484), (.475, -.477), (.35, -.482)], .133, .134, MU, DECK, "texture")
    pin(f, "deck-l-adapter", "deck-l", -.5945, -.1785, [(.133, .02), (.138, .02), (.142, .012)], MU, PLATTER)
    pin(f, "deck-r-seat", "deck-r", .2145, -.1785, [(.133, .02), (.1345, .02)], BB, DECK)
    prism(f, "platter-l-print", "platter-l", "v", ring(-.4455, -.3105, .117, .1, 25, 255, 22), .152, .153, MU, FELT)
    lathe(f, "platter-l-label", "platter-l", [(.019, 0), (.019, .052), (.0215, .052), (.0215, 0)], OR, FELT)
    prism(f, "platter-l-rub", "platter-l", "v", ring(-.4455, -.3105, .083, .071, 120, 205, 9), .152, .153, CR, FELT, "texture")
    prism(f, "platter-r-print-1", "platter-r", "v", ring(.3645, -.3105, .12, .104, -70, 45, 12), .152, .153, OR, FELT)
    prism(f, "platter-r-print-2", "platter-r", "v", ring(.3645, -.3105, .094, .078, 110, 260, 14), .152, .153, MU, FELT)
    lathe(f, "platter-r-label", "platter-r", [(.019, 0), (.019, .052), (.0215, .052), (.0215, 0)], TE, FELT)
    prism(f, "platter-l-polish", "platter-l", "v", ring(-.4455, -.3105, .16, .149, 200, 262, 8), .149, .15, CR, PLATTER, "texture")
    prism(f, "platter-r-polish", "platter-r", "v", ring(.3645, -.3105, .16, .149, 285, 340, 8), .149, .15, CR, PLATTER, "texture")

    prism(f, "mixer-chassis", "mixer", "v", box(-.16, .16, -.4965, -.1265), .028, .132, BB, STEEL)
    for i, x in enumerate((-.095, -.035, .025)):
        prism(f, f"mixer-strip-{i + 1}", "mixer", "v", box(x - .024, x + .024, -.436, -.23, .004), .132, .1335, TE, STEEL)
        prism(f, f"mixer-slot-{i + 1}", "mixer", "v", box(x - .005, x + .005, -.431, -.376), .1335, .135, BB, STEEL)
        z = (-.396, -.42, -.405)[i]
        prism(f, f"mixer-fader-{i + 1}", "mixer", "v", box(x - .015, x + .015, z - .009, z + .009, .003), .135, .146, MU, KNOB)
        for row, (z, ink) in enumerate(((-.25, CR), (-.285, OR), (-.32, OR), (-.355, MU))):
            if (i, row) == (2, 2):
                pin(f, "mixer-bare-shaft", "mixer", x, z, [(.1335, .0065), (.144, .005)], CR, ZINC, "detail")
            else:
                pin(f, f"mixer-knob-{i + 1}-{row + 1}", "mixer", x, z, [(.1335, .0145), (.14, .0145), (.149, .0105)], ink, KNOB, "detail" if ink == CR else "body")
    prism(f, "mixer-master", "mixer", "v", box(.074, .146, -.34, -.23, .006), .132, .1335, MU, STEEL)
    for i, z in enumerate((-.25, -.285, -.32)):
        pin(f, f"mixer-master-knob-{i + 1}", "mixer", .11, z, [(.1335, .0145), (.14, .0145), (.149, .0105)], OR, KNOB)
    for i, z in enumerate((-.372, -.41)):
        prism(f, f"mixer-cue-{i + 1}", "mixer", "v", box(.084, .136, z - .011, z + .011, .004), .132, .137, OR if i else TE, KNOB)
    prism(f, "mixer-tape", "mixer", "v", [(-.12, -.453), (.04, -.451), (.048, -.445), (.044, -.439), (-.12, -.44)], .1335, .135, CR, TAPE, "detail")
    prism(f, "mixer-worn", "mixer", "v", [(-.09, -.484), (-.03, -.49), (.09, -.487), (.112, -.472), (.08, -.459), (-.07, -.461)], .132, .133, OR, STEEL)
    prism(f, "mixer-cross-slot", "mixer", "v", box(-.055, .078, -.4765, -.4685), .133, .1345, BB, STEEL)
    pin(f, "mixer-crossfader", "mixer", .012, -.4725, [(.1345, .0145), (.146, .0125), (.149, .008)], CR, KNOB, "detail")

    for end, s in ENDS:
        x = s * .075
        pin(f, f"phones-pad-{end}", "phones", x, -.175, [(.132, .038), (.136, .043), (.147, .043), (.15, .039)], CR if end == "r" else MU, LEATHER, "detail" if end == "r" else "body")
        pin(f, f"phones-shell-{end}", "phones", x, -.175, [(.15, .04), (.16, .038), (.169, .029), (.171, .012)], TE, CUP)
        bead(f, f"phones-yoke-{end}", "phones", (x, .161, -.175), .012, OR, CUP)
    prism(f, "phones-band", "phones", "v", bow(-.166, .082, .102, .068, .084, 16), .15, .17, MU, LEATHER)
    rope(f, "phones-lead", "phones", [(-.112, .137, -.19, .005), (-.138, .137, -.225, .005), (-.147, .137, -.3, .005), (-.142, .137, -.39, .005), (-.148, .137, -.475, .005)], OR, CABLE, slender=True)
    rope(f, "case-lead-l", "case", [(-.55, .034, -.1, .006), (-.3, .034, -.082, .006), (-.02, .034, -.092, .006)], BB, CABLE, slender=True)
    rope(f, "case-lead-r", "case", [(.02, .034, -.092, .006), (.3, .034, -.104, .006), (.55, .034, -.082, .006)], BB, CABLE, slender=True)

    prism(f, "lid-tape", "lid", "v", [(.3, .1), (.515, .098), (.52, .112), (.514, .148), (.304, .147), (.31, .124)], .115, .1165, MU, TAPE)
    prism(f, "lid-sticker", "lid", "v", [(.05, .37), (.12, .352), (.165, .38), (.148, .43), (.112, .422), (.09, .45), (.045, .432)], .115, .1165, OR, TAPE)
    prism(f, "lid-ghost", "lid", "v", arc(-.18, .16, .055, .055, n=22), .115, .116, MU, SHELL, "texture")
    prism(f, "lid-ghost-core", "lid", "v", arc(-.178, .163, .041, .041, n=20), .116, .117, TE, SHELL, "texture")
    prism(f, "lid-scratch-1", "lid", "v", [(-.59, .1), (-.42, .134), (-.35, .128), (-.35, .117), (-.42, .122), (-.585, .088)], .115, .116, CR, SHELL, "texture")
    prism(f, "lid-scratch-2", "lid", "v", [(-.3, .448), (-.16, .47), (.0, .462), (.0, .473), (-.16, .482), (-.3, .46)], .115, .116, CR, SHELL, "texture")
    prism(f, "lid-end-label", "lid", "u", box(.04, .076, .19, .29), .645, .6475, CR, TAPE, "detail")

    half = [(-.48, -.01), (-.05, -.0165), (.05, -.0165), (.48, -.01), (.48, .01), (.05, .0165), (-.05, .0165), (-.48, .01)]
    strut(f, "x-a", half, .25, .275, BB)
    strut(f, "x-b", half, .285, .31, OR)
    rope(f, "stand-axle", "stand", [(0, .18217, .236, .007), (0, .18217, .324, .007)], MU, STAND)
    rope(f, "stand-disc", "stand", [(0, .18217, .31, .05), (0, .18217, .322, .05)], MU, STAND)
    rope(f, "stand-knob", "stand", [(0, .18217, .225, .01), (0, .18217, .234, .0145), (0, .18217, .25, .0145)], TE, KNOB)
    for arm, ink in (("x-a", BB), ("x-b", OR)):
        cross(f, f"{arm}-foot", arm, -.48, .1, .46, .0125, ink, STAND)
        cross(f, f"{arm}-rest", arm, .48, .1, .46, .0125, ink, STAND)
        for end, a, b in (("r", .095, .132), ("l", .428, .465)):
            cross(f, f"{arm}-cap-{end}", arm, -.48, a, b, .017, MU if arm == "x-a" else BB, RUBBER)
        for end, a, b in (("r", .118, .222), ("l", .338, .442)):
            cross(f, f"{arm}-sleeve-{end}", arm, .48, a, b, .016, MU if arm == "x-a" else BB, RUBBER)
    drawn = decisions(
        ("A record sleeve of five inks: two brown-black slipmats on mustard platters in cream decks, orange tonearms, a dark mixer between them, the teal coffin with mustard bands around it, the X stand in two inks on the lid behind.", "Eine Plattenhülle in fünf Farben: zwei braunschwarze Slipmats auf senfgelben Tellern in cremefarbenen Plattenspielern, orange Tonarme, dazwischen ein dunkles Mischpult, darum das petrolfarbene Coffin-Case mit senfgelben Bändern, dahinter auf dem Deckel der zweifarbige X-Ständer."),
        ("Outer box as in the realistic 1:50. Knobs 29 mm (true 16), tonearm tube 11 to 16 mm (true 10) with its S-bend, headband 14 to 18 mm (true 8), leads 10 to 12 mm (true 5 to 8); the arms of the stand swell from 20 mm at the tips to 33 mm at the pivot (true 25).", "Aussenmasse wie in der realistischen Fassung 1:50. Knöpfe 29 mm (wirklich 16), Tonarmrohr 11 bis 16 mm (wirklich 10) mit seinem S-Bogen, Bügel 14 bis 18 mm (wirklich 8), Leitungen 10 bis 12 mm (wirklich 5 bis 8); die Arme des Ständers schwellen von 20 mm an den Enden auf 33 mm am Drehpunkt (wirklich 25)."),
        ("Traces of use as cut paper: rubbed print and polished stretch on the platters, bare paint at the start buttons, the empty adapter seat and hinge sockets, the bare shaft of the missing knob, the cream replacement knob on the worn crossfader, tape and torn stickers, a replaced cream latch, two rusted ball corners, a dent in the edge band.", "Gebrauchsspuren als Papierschnitt: abgeriebener Aufdruck und blank polierter Abschnitt auf den Tellern, blanke Stellen an den Starttasten, leerer Adaptersitz und leere Scharniertaschen, die blanke Achse des fehlenden Knopfs, der cremefarbene Ersatzknopf am abgenutzten Crossfader, Klebeband und zerrissene Aufkleber, ein ersetzter cremefarbener Verschluss, zwei verrostete Kugelecken, eine Delle im Kantenband."),
        ("Strobe dots, lettering, feet of the decks, cue levers, level meter, screws, records.", "Stroboskoppunkte, Beschriftung, Füsse der Plattenspieler, Lifthebel, Pegelanzeige, Schrauben, Schallplatten."))
    modelled = decisions(
        ("The print cut out in the round, unlit solids; base and lid are hollow boxes of plates, the cable channel behind the decks is open down to the orange foam.", "Der Druck als Körper ausgeschnitten, unbeleuchtete Volumen; Unterteil und Deckel sind hohle Kästen aus Platten, der Kabelkanal hinter den Plattenspielern ist bis auf den orangen Schaumstoff offen."),
        ("Same numbers as the drawing; printed marks stand 1 to 2.5 mm proud, fittings 6 mm.", "Gleiche Zahlen wie die Zeichnung; gedruckte Spuren stehen 1 bis 2,5 mm vor, Beschläge 6 mm."),
        ("Platters with their print, tonearms, lid and both arms of the stand move on their own bones.", "Teller mit Aufdruck, Tonarme, Deckel und beide Arme des Ständers bewegen sich an eigenen Knochen."),
        ("Everything the drawing of this scale omits.", "Alles, was die Zeichnung dieses Massstabs weglässt."))
    finish(f, drawn, modelled, NOTES)


def s100():
    f = figure(100, .1)
    prism(f, "case-floor", "case", "v", box(-.625, .625, -.49, -.07), 0, .018, TE, SHELL)
    prism(f, "case-foam", "case", "v", box(-.625, .625, -.49, -.07), .018, .03, OR, FOAM)
    prism(f, "case-front", "case", "w", box(-.645, .645, 0, .109), -.51, -.49, TE, SHELL)
    prism(f, "case-rear", "case", "w", box(-.645, .645, 0, .109), -.07, -.05, TE, SHELL)
    prism(f, "case-rim-front", "case", "w", box(-.647, .647, .109, .133), -.512, -.49, MU, ALU)
    prism(f, "case-rim-rear", "case", "w", box(-.647, .647, .109, .133), -.07, -.048, MU, ALU)
    prism(f, "lid-top", "lid", "v", box(-.645, .645, .05, .51), .097, .115, TE, SHELL)
    prism(f, "lid-lining", "lid", "v", box(-.625, .625, .07, .49), .075, .097, OR, FOAM)
    prism(f, "lid-front", "lid", "w", box(-.645, .645, .024, .097), .05, .07, TE, SHELL)
    prism(f, "lid-rear", "lid", "w", box(-.645, .645, .024, .097), .49, .51, TE, SHELL)
    prism(f, "lid-rim-front", "lid", "w", box(-.647, .647, 0, .024), .048, .07, MU, ALU)
    prism(f, "lid-rim-rear", "lid", "w", box(-.647, .647, 0, .024), .49, .512, MU, ALU)
    for end, s in ENDS:
        a, b = sorted((s * .625, s * .645))
        prism(f, f"case-end-{end}", "case", "u", box(0, .109, -.49, -.07), a, b, TE, SHELL)
        prism(f, f"lid-end-{end}", "lid", "u", box(.024, .097, .07, .49), a, b, TE, SHELL)
        a, b = sorted((s * .625, s * .647))
        prism(f, f"case-rim-{end}", "case", "u", box(.109, .133, -.49, -.07), a, b, MU, ALU)
        prism(f, f"lid-rim-{end}", "lid", "u", box(0, .024, .07, .49), a, b, MU, ALU)
        a, b = sorted((s * .647, s * .653))
        prism(f, f"case-handle-{end}", "case", "u", box(.022, .1, -.365, -.195, .02), a, b, BB, ZINC)
        for side, z in (("front", -.494), ("rear", -.066)):
            bead(f, f"case-corner-{side}-{end}", "case", (s * .629, .024, z), .024, OR if (side, end) == ("front", "l") else MU, ZINC)
        for side, z in (("front", .066), ("rear", .494)):
            bead(f, f"lid-corner-{side}-{end}", "lid", (s * .629, .095, z), .024, OR if (side, end) == ("rear", "r") else MU, ZINC)
        x = s * .4
        for side, z0, z1 in (("front", -.518, -.512), ("rear", -.048, -.042)):
            plate = CR if (side, end) == ("front", "r") else BB
            prism(f, f"case-latch-{side}-{end}", "case", "w", [(x - .04, .064), (x + .04, .064), (x + .062, .13), (x - .062, .13)], z0, z1, plate, ZINC, "detail" if plate == CR else "body")
        for side, z0, z1 in (("front", .042, .048), ("rear", .512, .518)):
            prism(f, f"lid-latch-{side}-{end}", "lid", "w", [(x - .062, .003), (x + .062, .003), (x + .04, .056), (x - .04, .056)], z0, z1, BB, ZINC)
    prism(f, "case-sticker", "case", "w", [(-.29, .03), (-.17, .022), (-.13, .05), (-.152, .092), (-.28, .096)], -.513, -.51, OR, TAPE)
    prism(f, "case-label", "case", "w", box(.12, .22, .036, .076), -.513, -.51, CR, TAPE, "detail")

    for end, x in DECKS:
        d, p, a = f"deck-{end}", f"platter-{end}", f"arm-{end}"
        prism(f, f"{d}-cabinet", d, "v", box(x + .0065, x + .453 - (.0065 if end == "r" else 0), -.49, -.1435), .03, .133, CR, DECK)
        prism(f, f"{d}-start", d, "v", box(x + .012, x + .052, -.484, -.45, .006), .133, .142, OR, KNOB)
        prism(f, f"{d}-pitch-slot", d, "v", box(x + .414, x + .438, -.45, -.27), .133, .136, BB, DECK)
        z = -.4 if end == "l" else -.35
        prism(f, f"{d}-pitch-cap", d, "v", box(x + .408, x + .444, z - .016, z + .016), .136, .147, OR, KNOB)
        lathe(f, f"{p}-disc", p, [(0, 0), (0, .166), (.006, .166), (.014, .16), (.017, .16), (.017, 0)], MU, PLATTER)
        lathe(f, f"{p}-mat", p, [(.017, 0), (.017, .14), (.021, .14), (.021, 0)], BB, FELT)
        pin(f, f"{d}-arm-base", d, x + .386, -.2095, [(.133, .038), (.145, .034)], TE, DECK)
        pin(f, f"{d}-arm-tower", d, x + .386, -.2095, [(.145, .022), (.177, .018)], BB, ARM)
        rope(f, f"{a}-tube", a, [(x + .386, .188, -.136, .009), (x + .386, .188, -.21, .011), (x + .388, .188, -.28, .0105), (x + .394, .188, -.33, .01), (x + .388, .188, -.39, .01), (x + .384, .188, -.425, .01)], OR, ARM, slender=True, near={"p": .1965})
        rope(f, f"{a}-weight", a, [(x + .386, .188, -.186, .018), (x + .386, .188, -.142, .018)], BB, ARM)
        prism(f, f"{a}-headshell", a, "v", [(x + .374, -.415), (x + .394, -.415), (x + .4, -.4695), (x + .368, -.4695)], .162, .19, TE, ARM)
    pin(f, "deck-l-adapter", "deck-l", -.5925, -.1785, [(.133, .023), (.143, .017)], MU, PLATTER)
    pin(f, "deck-r-seat", "deck-r", .2165, -.1785, [(.133, .023), (.136, .023)], BB, DECK)
    prism(f, "platter-l-print", "platter-l", "v", ring(-.4455, -.3105, .112, .082, 30, 230, 14), .154, .156, MU, FELT)
    lathe(f, "platter-l-label", "platter-l", [(.021, 0), (.021, .05), (.024, .05), (.024, 0)], OR, FELT)
    prism(f, "platter-r-print", "platter-r", "v", ring(.3645, -.3105, .112, .082, 130, 270, 10), .154, .156, OR, FELT)
    lathe(f, "platter-r-label", "platter-r", [(.021, 0), (.021, .05), (.024, .05), (.024, 0)], TE, FELT)

    prism(f, "mixer-chassis", "mixer", "v", box(-.172, .172, -.49, -.1265), .03, .132, BB, STEEL)
    for i, x in enumerate((-.105, -.035, .035)):
        prism(f, f"mixer-strip-{i + 1}", "mixer", "v", box(x - .029, x + .029, -.428, -.236), .132, .134, TE, STEEL)
        z = (-.386, -.408, -.394)[i]
        prism(f, f"mixer-fader-{i + 1}", "mixer", "v", box(x - .02, x + .02, z - .015, z + .015), .134, .146, MU, KNOB)
        pin(f, f"mixer-knob-{i + 1}-1", "mixer", x, -.264, [(.134, .021), (.15, .016)], CR, KNOB, "detail")
        if i == 2:
            pin(f, "mixer-bare-shaft", "mixer", x, -.326, [(.134, .015), (.137, .015)], BB, ZINC)
        else:
            pin(f, f"mixer-knob-{i + 1}-2", "mixer", x, -.326, [(.134, .021), (.15, .016)], OR, KNOB)
    prism(f, "mixer-master", "mixer", "v", box(.084, .152, -.428, -.236), .132, .134, MU, STEEL)
    for i, z in enumerate((-.266, -.326, -.39)):
        pin(f, f"mixer-master-knob-{i + 1}", "mixer", .118, z, [(.134, .021), (.15, .016)], OR, KNOB)
    prism(f, "mixer-worn", "mixer", "v", [(-.1, -.478), (.0, -.484), (.12, -.478), (.128, -.456), (.02, -.446), (-.11, -.452)], .132, .134, OR, STEEL)
    pin(f, "mixer-crossfader", "mixer", .012, -.4645, [(.134, .019), (.15, .014)], CR, KNOB, "detail")

    for end, s in ENDS:
        pin(f, f"phones-cup-{end}", "phones", s * .075, -.18, [(.132, .044), (.155, .044), (.171, .03)], TE, CUP)
    prism(f, "phones-band", "phones", "v", bow(-.17, .086, .1, .062, .074, 12), .148, .1725, MU, LEATHER)
    rope(f, "case-lead", "case", [(-.55, .04, -.112, .01), (-.2, .04, -.1, .01), (.2, .04, -.114, .01), (.55, .04, -.1, .01)], BB, CABLE, slender=True)

    prism(f, "lid-tape", "lid", "v", [(.29, .095), (.52, .092), (.53, .115), (.52, .152), (.295, .15)], .115, .118, MU, TAPE)
    prism(f, "lid-sticker", "lid", "v", [(.04, .37), (.12, .345), (.175, .38), (.15, .435), (.09, .455), (.035, .43)], .115, .118, OR, TAPE)
    prism(f, "lid-scratch", "lid", "v", [(-.57, .1), (-.4, .145), (-.3, .14), (-.3, .11), (-.4, .115)], .115, .117, CR, SHELL, "texture")

    half = [(-.48, -.011), (-.06, -.02), (.06, -.02), (.48, -.011), (.48, .011), (.06, .02), (-.06, .02), (-.48, .011)]
    strut(f, "x-a", half, .25, .278, BB)
    strut(f, "x-b", half, .282, .31, OR)
    rope(f, "stand-disc", "stand", [(0, .18217, .31, .05), (0, .18217, .325, .05)], MU, STAND)
    rope(f, "stand-knob", "stand", [(0, .18217, .23, .018), (0, .18217, .25, .021)], MU, KNOB)
    for arm, ink in (("x-a", BB), ("x-b", OR)):
        cross(f, f"{arm}-foot", arm, -.48, .1, .46, .017, ink, STAND)
        cross(f, f"{arm}-rest", arm, .48, .1, .46, .016, ink, STAND)
        for end, a, b in (("r", .097, .19), ("l", .37, .463)):
            cross(f, f"{arm}-sleeve-{end}", arm, .48, a, b, .0185, MU if arm == "x-a" else BB, RUBBER)
    drawn = decisions(
        ("Poster of the same set: slipmats, orange arms and the two-ink X carry it, the mixer keeps three strips.", "Plakat desselben Sets: Slipmats, orange Arme und das zweifarbige X tragen das Bild, das Mischpult behält drei Züge."),
        ("Outer box as in the realistic 1:100. Walls 20 mm (true 10), edge bands 24 mm high (true 12), knobs 42 mm (true 16), tonearm tube 18 to 22 mm (true 10), headshell 32 mm (true 18), headband 24 to 26 mm (true 8), ball corners 48 mm (true 40), cable 20 mm.", "Aussenmasse wie in der realistischen Fassung 1:100. Wände 20 mm (wirklich 10), Kantenbänder 24 mm hoch (wirklich 12), Knöpfe 42 mm (wirklich 16), Tonarmrohr 18 bis 22 mm (wirklich 10), Headshell 32 mm (wirklich 18), Bügel 24 bis 26 mm (wirklich 8), Kugelecken 48 mm (wirklich 40), Kabel 20 mm."),
        ("Against 1:50: two knobs per channel stand for four, one ring piece per slipmat for the rubbed print, one cable for two leads, cups without pads, the dividers go into the wider mixer. Kept traces: missing knob, cream crossfader knob on its worn patch, empty adapter seat, cream latch, two rusted corners, tape, stickers, one scratch.", "Gegenüber 1:50: zwei Knöpfe je Kanal stehen für vier, ein Ringstück je Slipmat für den abgeriebenen Aufdruck, ein Kabel für zwei Leitungen, Muscheln ohne Polster, die Trennwände gehen im breiteren Mischpult auf. Erhaltene Spuren: fehlender Knopf, cremefarbener Crossfader-Knopf auf seiner abgenutzten Stelle, leerer Adaptersitz, cremefarbener Verschluss, zwei verrostete Ecken, Klebeband, Aufkleber, ein Kratzer."),
        ("Butterfly wings, handle bars, dials, target lights, arm rests, spindles, hinge sockets, polished stretches, fader slots, cue buttons, label tape, headphone lead, foot caps, dent.", "Verschlussflügel, Griffbügel, Drehschalter, Nadellichter, Armstützen, Tellerachsen, Scharniertaschen, polierte Abschnitte, Faderschlitze, Vorhörtasten, Beschriftungsband, Kopfhörerkabel, Fusskappen, Delle."))
    modelled = decisions(
        ("The poster in the round, unlit solids; base, cable channel and lid stay hollow.", "Das Plakat als Körper, unbeleuchtete Volumen; Unterteil, Kabelkanal und Deckel bleiben hohl."),
        ("Knobs 16 mm and caps 12 mm high, printed marks 2 to 3 mm proud, fittings 6 mm.", "Knöpfe 16 mm und Kappen 12 mm hoch, gedruckte Spuren 2 bis 3 mm vorstehend, Beschläge 6 mm."),
        ("Platters with their print, tonearms, lid and both arms of the stand move on their own bones.", "Teller mit Aufdruck, Tonarme, Deckel und beide Arme des Ständers bewegen sich an eigenen Knochen."),
        ("Everything the drawing of this scale omits.", "Alles, was die Zeichnung dieses Massstabs weglässt."))
    finish(f, drawn, modelled)


def s200():
    f = figure(200, .1)
    prism(f, "case-floor", "case", "v", box(-.609, .609, -.474, -.086), 0, .036, OR, FOAM)
    prism(f, "case-front", "case", "w", box(-.645, .645, 0, .091), -.51, -.474, TE, SHELL)
    prism(f, "case-rear", "case", "w", box(-.645, .645, 0, .091), -.086, -.05, TE, SHELL)
    prism(f, "case-rim-front", "case", "w", box(-.645, .645, .091, .133), -.51, -.474, MU, ALU)
    prism(f, "case-rim-rear", "case", "w", box(-.645, .645, .091, .133), -.086, -.05, MU, ALU)
    prism(f, "lid-top", "lid", "v", box(-.645, .645, .05, .51), .08, .115, TE, SHELL)
    prism(f, "lid-front", "lid", "w", box(-.645, .645, .036, .08), .05, .086, TE, SHELL)
    prism(f, "lid-rear", "lid", "w", box(-.645, .645, .036, .08), .474, .51, TE, SHELL)
    prism(f, "lid-lining", "lid", "v", box(-.609, .609, .086, .474), .062, .08, OR, FOAM)
    prism(f, "lid-rim-front", "lid", "w", box(-.645, .645, 0, .036), .05, .086, MU, ALU)
    prism(f, "lid-rim-rear", "lid", "w", box(-.645, .645, 0, .036), .474, .51, MU, ALU)
    for end, s in ENDS:
        a, b = sorted((s * .609, s * .645))
        prism(f, f"case-end-{end}", "case", "u", box(0, .091, -.474, -.086), a, b, TE, SHELL)
        prism(f, f"case-rim-{end}", "case", "u", box(.091, .133, -.474, -.086), a, b, MU, ALU)
        prism(f, f"lid-end-{end}", "lid", "u", box(.036, .08, .086, .474), a, b, TE, SHELL)
        prism(f, f"lid-rim-{end}", "lid", "u", box(0, .036, .086, .474), a, b, MU, ALU)
        x = s * .4
        prism(f, f"case-latch-{end}", "case", "w", [(x - .05, .055), (x + .05, .055), (x + .08, .133), (x - .08, .133)], -.516, -.51, CR if end == "r" else BB, ZINC)
        prism(f, f"case-handle-{end}", "case", "u", box(.018, .078, -.37, -.19), *sorted((s * .645, s * .651)), BB, ZINC)

    for end, x in DECKS:
        d, p, a = f"deck-{end}", f"platter-{end}", f"arm-{end}"
        x0, x1 = {"l": (-.609, -.178), "r": (.178, .609)}[end]
        prism(f, f"{d}-cabinet", d, "v", box(x0, x1, -.474, -.145), .036, .133, CR, DECK)
        lathe(f, f"{p}-disc", p, [(0, 0), (0, .164), (.02, .158), (.02, 0)], MU, PLATTER)
        lathe(f, f"{p}-mat", p, [(.02, 0), (.02, .122), (.026, .122), (.026, 0)], BB, FELT)
        lathe(f, f"{p}-label", p, [(.026, 0), (.026, .045), (.031, .045), (.031, 0)], OR if end == "l" else TE, FELT)
        pin(f, f"{d}-arm-tower", d, x + .386, -.2095, [(.133, .042), (.172, .03)], TE, ARM)
        prism(f, f"{a}-tube", a, "v", [(x + .362, -.138), (x + .41, -.138), (x + .408, -.225), (x + .404, -.4), (x + .409, -.4695), (x + .363, -.4695), (x + .368, -.4), (x + .364, -.225)], .172, .198, OR, ARM)
    prism(f, "platter-l-print", "platter-l", "v", ring(-.4455, -.3105, .122, .078, 60, 170, 7), .159, .163, MU, FELT)
    prism(f, "platter-r-print", "platter-r", "v", ring(.3645, -.3105, .122, .078, 150, 240, 6), .159, .163, OR, FELT)

    prism(f, "mixer-chassis", "mixer", "v", box(-.178, .178, -.474, -.13), .036, .132, BB, STEEL)
    prism(f, "mixer-field", "mixer", "v", box(-.142, .058, -.38, -.248), .132, .136, TE, STEEL)
    for i, x in enumerate((-.09, .006)):
        pin(f, f"mixer-knob-{i + 1}", "mixer", x, -.314, [(.136, .032), (.152, .026)], MU, KNOB)
    prism(f, "mixer-master", "mixer", "v", box(.09, .146, -.38, -.248), .132, .144, OR, KNOB)
    pin(f, "mixer-crossfader", "mixer", .012, -.428, [(.132, .03), (.152, .024)], CR, KNOB)

    for end, s in ENDS:
        pin(f, f"phones-cup-{end}", "phones", s * .078, -.185, [(.132, .046), (.158, .046), (.17, .034)], TE, CUP)
    prism(f, "phones-band", "phones", "v", bow(-.176, .096, .104, .058, .066, 7), .146, .1725, MU, LEATHER)

    prism(f, "lid-tape", "lid", "v", [(.27, .09), (.53, .086), (.53, .152), (.28, .15)], .115, .12, MU, TAPE)
    prism(f, "lid-sticker", "lid", "v", [(.02, .39), (.12, .35), (.19, .39), (.14, .46), (.03, .455)], .115, .12, OR, TAPE)

    half = [(-.478, -.0165), (0, -.027), (.478, -.0165), (.478, .0165), (0, .027), (-.478, .0165)]
    strut(f, "x-a", half, .24, .278, BB)
    strut(f, "x-b", half, .282, .32, OR)
    rope(f, "stand-hub", "stand", [(0, .18217, .228, .036), (0, .18217, .332, .036)], MU, STAND)
    for arm, ink in (("x-a", BB), ("x-b", OR)):
        cross(f, f"{arm}-foot", arm, -.475, .1, .46, .019, ink, STAND)
        cross(f, f"{arm}-rest", arm, .475, .1, .46, .02, ink, STAND)
    drawn = decisions(
        ("Stencil: two targets of mustard, black and a coloured label in cream squares, an orange bar beside each, the dark mixer between them, the X in two inks behind.", "Schablone: zwei Zielscheiben aus Senfgelb, Schwarz und farbigem Etikett in cremefarbenen Quadraten, daneben je ein oranger Balken, dazwischen das dunkle Mischpult, dahinter das zweifarbige X."),
        ("Outer box as in the realistic 1:200. Walls and edge bands 36 mm wide (true 10 to 12), bands 36 to 42 mm high (true 12), tonearms 36 to 48 mm wide (true 10 to 31), knobs 64 mm (true 16), headband 38 mm (true 8), platter rim showing 42 mm (true 18), stand arms 33 to 54 mm (true 25), cross bars 38 to 40 mm (true 25).", "Aussenmasse wie in der realistischen Fassung 1:200. Wände und Kantenbänder 36 mm breit (wirklich 10 bis 12), Bänder 36 bis 42 mm hoch (wirklich 12), Tonarme 36 bis 48 mm breit (wirklich 10 bis 31), Knöpfe 64 mm (wirklich 16), Bügel 38 mm (wirklich 8), sichtbarer Tellerrand 42 mm (wirklich 18), Arme des Ständers 33 bis 54 mm (wirklich 25), Querrohre 38 bis 40 mm (wirklich 25)."),
        ("Against 1:100: tube, weight and headshell are one bar, floor and foam one plate, two knobs on one field stand for three channels, one block for the master section. Kept traces: worn-off half of the slipmat print, cream crossfader knob, cream latch, tape and torn sticker on the lid.", "Gegenüber 1:100: Rohr, Gewicht und Headshell sind ein Balken, Boden und Schaumstoff eine Platte, zwei Knöpfe auf einem Feld stehen für drei Kanäle, ein Block für die Summensektion. Erhaltene Spuren: zur Hälfte abgeriebener Aufdruck der Slipmats, cremefarbener Crossfader-Knopf, cremefarbener Verschluss, Klebeband und zerrissener Aufkleber auf dem Deckel."),
        ("Ball corners, latches of the lid and of the rear side, start buttons, pitch faders, adapter and its seat, channel faders, missing knob, cable, sleeves, labels, scratches.", "Kugelecken, Verschlüsse des Deckels und der Rückseite, Starttasten, Pitchfader, Adapter und sein Sitz, Kanalfader, fehlender Knopf, Kabel, Hülsen, Etiketten, Kratzer."))
    modelled = decisions(
        ("The stencil in the round, unlit solids; base, cable channel and lid stay hollow.", "Die Schablone als Körper, unbeleuchtete Volumen; Unterteil, Kabelkanal und Deckel bleiben hohl."),
        ("Platters 20 mm, slipmats 6 mm, tonearm bars 26 mm, knobs 16 to 20 mm high, marks 4 to 6 mm proud.", "Teller 20 mm, Slipmats 6 mm, Tonarmbalken 26 mm, Knöpfe 16 bis 20 mm hoch, Spuren 4 bis 6 mm vorstehend."),
        ("Platters with their print, tonearms, lid and both arms of the stand move on their own bones.", "Teller mit Aufdruck, Tonarme, Deckel und beide Arme des Ständers bewegen sich an eigenen Knochen."),
        ("Everything the drawing of this scale omits.", "Alles, was die Zeichnung dieses Massstabs weglässt."))
    finish(f, drawn, modelled)


def s500():
    f = figure(500, .1)
    prism(f, "case-floor", "case", "v", box(-.6, .6, -.47, -.1), 0, .075, OR, FOAM)
    prism(f, "case-front", "case", "w", box(-.65, .65, 0, .073), -.515, -.47, TE, SHELL)
    prism(f, "case-rear", "case", "w", box(-.65, .65, 0, .073), -.1, -.045, TE, SHELL)
    prism(f, "case-rim-front", "case", "w", box(-.65, .65, .073, .133), -.515, -.47, MU, ALU)
    prism(f, "case-rim-rear", "case", "w", box(-.65, .65, .073, .133), -.1, -.045, MU, ALU)
    prism(f, "lid-top", "lid", "v", box(-.65, .65, .045, .515), .06, .115, TE, SHELL)
    prism(f, "lid-front", "lid", "w", box(-.65, .65, 0, .06), .045, .115, TE, SHELL)
    prism(f, "lid-rear", "lid", "w", box(-.65, .65, 0, .06), .445, .515, TE, SHELL)
    for end, s in ENDS:
        a, b = sorted((s * .6, s * .65))
        prism(f, f"case-end-{end}", "case", "u", box(0, .073, -.47, -.1), a, b, TE, SHELL)
        prism(f, f"case-rim-{end}", "case", "u", box(.073, .133, -.47, -.1), a, b, MU, ALU)
        a, b = sorted((s * .57, s * .65))
        prism(f, f"lid-end-{end}", "lid", "u", box(0, .06, .115, .445), a, b, TE, SHELL)
    for end, x0, x1, arm in (("l", -.6, -.17, -.2455), ("r", .17, .6, .5645)):
        d, p, a = f"deck-{end}", f"platter-{end}", f"arm-{end}"
        prism(f, f"{d}-cabinet", d, "v", box(x0, x1, -.47, -.17), .075, .133, CR, DECK)
        lathe(f, f"{p}-disc", p, [(0, 0), (0, .164), (.03, .15), (.03, 0)], BB, FELT)
        lathe(f, f"{p}-label", p, [(.03, 0), (.03, .062), (.037, .062), (.037, 0)], MU, FELT)
        prism(f, f"{a}-tube", a, "v", [(arm - .042, -.14), (arm + .042, -.14), (arm + .03, -.4695), (arm - .03, -.4695)], .134, .195, OR, ARM)
    prism(f, "mixer-chassis", "mixer", "v", box(-.17, .17, -.47, -.17), .075, .132, TE, STEEL)
    prism(f, "mixer-field", "mixer", "v", box(-.1, .1, -.42, -.3), .132, .146, CR, KNOB)
    prism(f, "phones-block", "phones", "v", [(-.12, -.235), (.12, -.235), (.12, -.15), (.05, -.085), (-.05, -.085), (-.12, -.15)], .132, .172, OR, CUP)
    half = [(-.44, -.021), (0, -.04), (.44, -.021), (.44, .021), (0, .04), (-.44, .021)]
    strut(f, "x-a", half, .2, .28, BB)
    strut(f, "x-b", half, .28, .36, OR)
    for arm, ink in (("x-a", BB), ("x-b", OR)):
        strut(f, arm, box(-.48, -.4, -.017, .017), .1, .46, ink, "foot")
        strut(f, arm, box(.4, .48, -.024, .024), .1, .46, ink, "rest")
    drawn = decisions(
        ("Pictogram: two dark discs with mustard labels and orange bars in a mustard frame, behind them a teal slab with an X in two inks.", "Piktogramm: zwei dunkle Scheiben mit senfgelben Etiketten und orangen Balken in einem senfgelben Rahmen, dahinter eine petrolfarbene Platte mit einem zweifarbigen X."),
        ("Outer box as in the realistic 1:500, which widens the case by 8 mm all round; here 5 mm. Walls 45 to 80 mm (true 10), edge band 60 mm high (true 12), tonearms 60 to 84 mm wide (true 10 to 31), labels 124 mm (true 100), stand arms 80 mm deep and 42 to 80 mm across (true 25), cross bars 80 mm wide, the top bars 48 mm and the foot bars 34 mm thick (true 25 with 34 mm caps), so that the folded stand lies on the floor and not in it.", "Aussenmasse wie in der realistischen Fassung 1:500, die das Case ringsum um 8 mm verbreitert; hier 5 mm. Wände 45 bis 80 mm (wirklich 10), Kantenband 60 mm hoch (wirklich 12), Tonarme 60 bis 84 mm breit (wirklich 10 bis 31), Etiketten 124 mm (wirklich 100), Arme des Ständers 80 mm tief und 42 bis 80 mm stark (wirklich 25), Querrohre 80 mm breit, die oberen 48 mm und die Fussrohre 34 mm dick (wirklich 25 mit 34-mm-Kappen), damit der gefaltete Ständer auf dem Boden liegt und nicht darin."),
        ("Against 1:200: slipmat and platter are one disc, the mixer is one teal block with one cream field, the headphones one orange block. The mixer is teal here so that the two dark discs stand alone.", "Gegenüber 1:200: Slipmat und Teller sind eine Scheibe, das Mischpult ist ein petrolfarbener Block mit einem cremefarbenen Feld, der Kopfhörer ein oranger Block. Das Mischpult ist hier petrolfarben, damit die zwei dunklen Scheiben für sich stehen."),
        ("All traces of use, latches, handles, edge band and lining of the lid, tonearm towers, knobs, hub of the stand.", "Alle Gebrauchsspuren, Verschlüsse, Griffe, Kantenband und Futter des Deckels, Tonarmtürme, Knöpfe, Nabe des Ständers."))
    modelled = decisions(
        ("The pictogram in the round, unlit solids; the base keeps its open cable channel and the lid its hollow underside.", "Das Piktogramm als Körper, unbeleuchtete Volumen; das Unterteil behält seinen offenen Kabelkanal, der Deckel seine hohle Unterseite."),
        ("Discs 30 mm, tonearm bars 61 mm and headphones 40 mm high; floor of the case 75 mm, top of the lid 55 mm thick.", "Scheiben 30 mm, Tonarmbalken 61 mm und Kopfhörer 40 mm hoch; Boden des Case 75 mm, Deckelplatte 55 mm dick."),
        ("Platters, tonearms, lid and both arms of the stand move on their own bones.", "Teller, Tonarme, Deckel und beide Arme des Ständers bewegen sich an eigenen Knochen."),
        ("Everything the drawing of this scale omits.", "Alles, was die Zeichnung dieses Massstabs weglässt."))
    finish(f, drawn, modelled)


if __name__ == "__main__":
    for scale in (s50, s100, s200, s500):
        scale()
