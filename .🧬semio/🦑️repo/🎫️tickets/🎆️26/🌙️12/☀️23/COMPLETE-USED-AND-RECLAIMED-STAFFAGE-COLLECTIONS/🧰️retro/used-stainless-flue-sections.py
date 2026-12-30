"""🎪 Retro: used stainless flue sections, six open tubes in teal, mustard and burnt orange with heat-tint rings and brown-black belts in notched brown-black yokes, beside them bracket, elbow and a hat-shaped rain cap; upright they stack to a striped mast. Every scale drawn for itself.

@see ../style-notes-retro.md
@see ../reports/used-stainless-flue-sections.md
"""
import math
import sys
from pathlib import Path
K = Path(__file__).resolve().parents[1]
T2 = next(K.parents[2].glob("*11/*30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES"))
sys.path.insert(0, str(next(T2.glob("*retro/retro_c_kit.py")).parent))
import retro_c_kit as kit, own
from retro_c_kit import Fig, arc, decisions, pts, r4, r5
kit.STUDY = next(K.glob("*generated")) / "retro" / "study"
kit.CREATED = "2026-12-24"

SLUG, FOLDER = "used-stainless-flue-sections", "🧱️components/used-stainless-flue-sections"
PA, FR, CO, TEE, BI, BO, CAP = "pallet", "frames", "console", "tee", "bend", "bend-out", "cap"
SHELL, LINER, TINT, BAND, WOOD, ROD, GHOST = "stainless-shell", "stainless-liner", "heat-tint", "stainless-band", "softwood", "galvanised-rod", "label-residue"
OR, MU, TE, BB, CR = "burnt-orange-flat", "mustard-flat", "teal-flat", "brown-black", "cream"
INK = {"pipe-1": (TE, OR, MU), "pipe-2": (MU, OR, TE), "pipe-3": (OR, MU, TE), "pipe-4": (TE, OR, MU), "pipe-5": (MU, OR, TE)}
NOTES = {"en": "Retro rendition drawn by hand for each scale on the rig of the used stainless flue sections: open tubes in teal, mustard and burnt orange with sooted brown-black liners, heat tint as rings in the two other inks, brown-black belts, cream label ghosts, notched brown-black yokes with mustard rods on a striped pallet, a boomerang bracket, a teal elbow and a burnt-orange hat as rain cap; stacked at the wall they make a mast of coloured fields.", "de": "Retro-Fassung, für jeden Massstab von Hand auf dem Rig der gebrauchten Edelstahl-Schornsteinelemente gezeichnet: offene Rohre in Petrol, Senfgelb und Gebranntorange mit verrussten braunschwarzen Innenrohren, Anlassfarben als Ringe in den beiden anderen Farben, braunschwarze Bänder, cremefarbene Etikettenschatten, ausgeklinkte braunschwarze Joche mit senfgelben Stangen auf einer gestreiften Palette, eine Bumerang-Konsole, ein Bogen in Petrol und ein gebranntoranger Hut als Regenhaube; an der Wand gestapelt ergeben sie einen Mast aus Farbfeldern."}


def quad(a0, b0, a1, b1):
    """▭ A rectangle between two hand-set corners."""
    return [(a0, b0), (a1, b0), (a1, b1), (a0, b1)]


def ringed(c, ro, ri, n):
    """🍩 An annulus about (c, 0) as one outline, its hole reached over a bridge."""
    outer, inner = arc(c, 0, ro, ro, n=n), arc(c, 0, ri, ri, n=n)
    return [*outer, outer[0], inner[0], *inner[:0:-1], inner[0]]


def cradle(edge, axis, half, n):
    """🌘 The three round notches of a yoke edge, (height, left) from right to left: `half` is the opening angle, a negative radius cuts from below."""
    r = .105 if axis > edge else -.105
    return [(axis - r * math.cos(math.radians(a)), z + .105 * math.sin(math.radians(a))) for z in (-.385, -.155, .075) for a in (-half + 2 * half * k / n for k in range(n + 1))]


class Yard(Fig):
    """🧰️ The board with the parts of a flue: every one stated in the frame of its bone, so it stands upright as well as it lies."""

    def rank(self, bone, us, vs, ws):
        """🧭 Paint order from the nearest corner of a part: side elevation from -z, front from +x, plan from above."""
        (u, v, _), o = self.basis(bone)
        x = [o[0] + a * u[0] + b * v[0] for a in us for b in vs]
        y = [o[1] + a * u[1] + b * v[1] for a in us for b in vs]
        return (r4(2 - o[2] - min(ws)), r4(max(x)), r4(max(y)))

    def swept(self, id, bone, outline, sweep, a, b, ink, z, role):
        lateral = self.rest[bone]["o"][2] if sweep == "w" else 0
        self.shape(kit.VIEWS, {**self.base(id, bone, ink, z, role), "kind": "poly", "points": pts(outline, r4), "closed": True, "solid": {"kind": "extruded", "sweep": sweep, "z0": r5(a + lateral), "z1": r5(b + lateral)}})

    def tube(self, id, bone, a0, a1, ri, ro, ink, material, n=32, at=None, role="body"):
        """🧻 An open (ri > 0) or filled round part along its bone, or along the bone normal at `at`."""
        c = at or 0
        z = self.rank(bone, (a0, a1), (-ro, ro), (-ro,)) if at is None else self.rank(bone, (c - ro, c + ro), (a0, a1), (-ro,))
        self.swept(id, bone, ringed(c, ro, ri, n) if ri else arc(c, 0, ro, ro, n=n), "u" if at is None else "v", a0, a1, ink, z, role)
        loop = [(a0, ri), (a1, ri), (a1, ro), (a0, ro), (a0, ri)] if ri else [(a0, 0), (a0, ro), (a1, ro), (a1, 0)]
        self.solid(id, "revolve", bone, ink, material, "body", {"profile": pts(loop), "axis": [1, 0, 0] if at is None else [0, 1, 0], "origin": [r5(c), 0, 0]})

    def lid(self, id, bone, outline, v0, v1, ink, material, role="body"):
        """🪧 A plate with an (along, left) outline, pushed along the bone normal."""
        self.swept(id, bone, outline, "v", v0, v1, ink, self.rank(bone, [p[0] for p in outline], (v0, v1), [p[1] for p in outline]), role)
        self.solid(id, "extrude", bone, ink, material, "body", {"profile": pts([(w, u) for u, w in outline]), "plane": "zx", "from": r5(v0), "to": r5(v1)})

    def side(self, id, bone, outline, w0, w1, ink, material, role="body"):
        """🪃 A plate with an (along, normal) outline, pushed to the left."""
        self.swept(id, bone, outline, "w", w0, w1, ink, self.rank(bone, [p[0] for p in outline], [p[1] for p in outline], (w0,)), role)
        self.solid(id, "extrude", bone, ink, material, "body", {"profile": pts(outline), "plane": "xy", "from": r5(w0), "to": r5(w1)})

    def cross(self, id, bone, outline, u0, u1, ink, material, role="body"):
        """🍞 A cross-section (normal, left), pushed along the bone."""
        self.swept(id, bone, outline, "u", u0, u1, ink, self.rank(bone, (u0, u1), [p[0] for p in outline], [p[1] for p in outline]), role)
        self.solid(id, "extrude", bone, ink, material, "body", {"profile": pts(outline), "plane": "yz", "from": r5(u0), "to": r5(u1)})

    def hat(self, id, outline, ink, material, bore=0):
        """🎩 A turned part of the rain cap, open when it has a bore."""
        r = max(q for _, q in outline)
        z = self.rank(CAP, (outline[0][0], outline[-1][0]), (-r, r), (-r,))
        closed = [(outline[0][0], 0), *outline, (outline[-1][0], 0)]
        self.turned(id, CAP, closed, ink, material, z, d3=not bore)
        if bore:
            self.turned(id, CAP, [*outline, (outline[-1][0], bore), (outline[0][0], bore)], ink, material, z, views=())

    def knee(self, id, turns, r, ink, start=.08, end=None):
        """💪 The elbow through hand-set turns in degrees about a centre 0.21 m beside the leg; `start` below 0.08 takes the leg along, `end` the outgoing leg."""
        spots = [(start, 0, 0)] if start < .08 else []
        spots += [(.08 + .21 * math.sin(math.radians(t)), .21 - .21 * math.cos(math.radians(t)), t) for t in turns]
        spots += [(spots[-1][0] + end * math.cos(math.pi / 4), spots[-1][1] + end * math.sin(math.pi / 4), 45)] if end else []
        o = self.rest[BI]["o"]
        out = [self.section(BI, (o[0] - v, o[1] + u, o[2]), r, r, 2, kit.Z, (math.cos(math.radians(t)), math.sin(math.radians(t)), 0)) for u, v, t in spots]
        self._loft(id, BI, out, ink, SHELL, (r4(2 - o[2] + r), r4(o[0] + r), r4(o[1] + spots[-1][0] + .07)), "body", kit.VIEWS, True, {})


def cheeks(f, ri, n, top):
    """😊 The two saddle cheeks that let the branch of the tee sit on its run."""
    a = math.degrees(math.asin(ri / .105))
    for name, turn in (("right", 180), ("left", 0)):
        f.lid(f"tee-cheek-{name}", TEE, arc(.25, 0, .105, .105, a + turn, 180 - a + turn, n), 0, top, OR, SHELL)


def s50():
    f = Yard(SLUG, FOLDER, 50, pen=.18)
    for i, w in enumerate((-.5, -.05, .4), 1):
        f.lid(f"skid-{i}", PA, quad(0, w, 1.2, w + .1), 0, .022, OR, WOOD)
        for j, u in enumerate((0, .5275, 1.055), 1):
            f.side(f"block-{j}{i}", PA, [(u, .022), (u + .145, .022), (u + .137, .1), (u + .008, .1)], w, w + .1, BB, WOOD)
    for j, u in enumerate((0, .5275, 1.055), 1):
        f.lid(f"cross-board-{j}", PA, quad(u, -.5, u + .145, .5), .1, .122, BB, WOOD)
    for i, (w, ink) in enumerate(zip((-.5, -.35, -.2, -.05, .1, .25), (OR, MU, OR, MU, OR, CR)), 1):
        f.lid(f"deck-board-{i}", PA, quad(0, w, 1.2, w + .1), .122, .144, ink, WOOD)
    f.lid("deck-board-7", PA, [(0, .4), (1.2, .4), (1.2, .45), (1.178, .462), (1.184, .48), (1.15, .5), (0, .5)], .122, .144, OR, WOOD)
    low = [(.156, -.5), (.236, -.5), (.244, -.492), *cradle(.244, .299, 58.4, 12), (.244, .192), (.236, .2), (.156, .2), (.144, .188), (.144, -.488)]
    top = [(.354, .192), *cradle(.354, .299, 58.4, 12)[::-1], (.354, -.492), (.362, -.5), (.486, -.5), (.494, -.492), *cradle(.494, .559, 51.7, 12), (.494, .192), (.486, .2), (.362, .2)]
    for i, u in enumerate((.28, .63, .98), 1):
        f.cross(f"yoke-low-{i}", FR, low, u - .03, u + .03, BB, WOOD)
        f.cross(f"yoke-top-{i}", FR, top, u - .03, u + .03, BB, WOOD)
        for j, w in enumerate((-.27, -.04), 1):
            f.lid(f"rod-{i}{j}", FR, arc(u, w, .0075, .0075, n=8), .144, .51, MU, ROD)
    for p, (ink, warm, cool) in INK.items():
        f.tube(f"{p}-liner", p, -.06, .937, .061, .0745, BB, LINER)
        f.tube(f"{p}-crimp", p, -.038, -.026, .068, .0775, CR, LINER, role="detail")
        f.tube(f"{p}-shell", p, 0, .94, .0745, .105, ink, SHELL)
        for tag, a, b, tint in (("foot-hot", 0, .046, warm), ("foot-straw", .06, .074, cool), ("top-hot", .835, .925, warm), ("top-straw", .806, .82, cool)):
            f.tube(f"{p}-{tag}", p, a, b, .1, .108, tint, TINT)
        f.tube(f"{p}-band", p, .925, .955, .1045, .113, BB, BAND)
        f.lid(f"{p}-clasp", p, quad(.92, -.012, .96, .012), .112, .123, CR, BAND, role="detail")
        f.lid(f"{p}-seam", p, quad(.094, -.005, .786, .005), .1, .1085, CR, SHELL, role="texture")
        f.views["front"][-1]["z"] = .1
    f.side("pipe-1-label", "pipe-1", [(.355, -.042), (.5, -.042), (.507, -.02), (.507, .014), (.488, .022), (.494, .042), (.38, .042), (.355, .02)], -.109, -.092, CR, GHOST)
    f.side("pipe-1-print", "pipe-1", [(.375, -.02), (.455, -.02), (.455, -.006), (.375, -.006)], -.1125, -.104, BB, GHOST, role="texture")
    f.side("pipe-3-label", "pipe-3", [(.36, -.04), (.474, -.04), (.5, -.018), (.5, .04), (.41, .04), (.402, .026), (.36, .03)], -.109, -.092, CR, GHOST)
    f.side("pipe-3-print", "pipe-3", [(.38, .002), (.44, .002), (.44, .015), (.38, .015)], -.1125, -.104, BB, GHOST, role="texture")
    f.tube("tee-liner", TEE, -.06, .497, .061, .0745, BB, LINER)
    f.tube("tee-crimp", TEE, -.038, -.026, .068, .0775, CR, LINER, role="detail")
    f.tube("tee-shell", TEE, 0, .5, .0745, .105, OR, SHELL)
    for tag, a, b, tint in (("foot-hot", 0, .046, MU), ("foot-straw", .06, .074, TE), ("top-hot", .405, .485, MU), ("top-straw", .378, .392, TE)):
        f.tube(f"tee-{tag}", TEE, a, b, .1, .108, tint, TINT)
    f.tube("tee-band", TEE, .485, .515, .1045, .113, BB, BAND)
    f.lid("tee-clasp", TEE, quad(.48, -.012, .52, .012), .112, .123, CR, BAND, role="detail")
    cheeks(f, .0745, 12, .078)
    f.tube("branch-floor", TEE, .106, .115, 0, .0745, BB, LINER, at=.25)
    f.tube("branch-shell", TEE, .0756, .255, .0745, .105, OR, SHELL, at=.25)
    f.tube("branch-straw", TEE, .142, .156, .1, .108, TE, TINT, at=.25)
    f.tube("branch-hot", TEE, .17, .24, .1, .108, MU, TINT, at=.25)
    f.tube("branch-liner", TEE, .115, .295, .061, .0745, BB, LINER, at=.25)
    f.tube("branch-band", TEE, .24, .27, .1045, .113, BB, BAND, at=.25)
    f.tube("branch-crimp", TEE, .275, .286, .068, .0785, CR, LINER, at=.25, role="detail")
    f.lid("branch-clasp", TEE, quad(.362, -.012, .373, .012), .235, .275, CR, BAND, role="detail")
    f.tube("bend-floor", BI, .022, .032, 0, .0745, BB, LINER)
    f.tube("bend-leg", BI, 0, .08, .0745, .105, TE, SHELL)
    f.tube("bend-hot", BI, 0, .046, .1, .108, OR, TINT)
    f.tube("bend-straw", BI, .06, .074, .1, .108, MU, TINT)
    f.knee("bend-knee", (0, 7.5, 15, 22.5, 30, 37.5, 45), .105, TE)
    f.tube("bend-out-floor", BO, .002, .012, 0, .0745, BB, LINER)
    f.tube("bend-out-shell", BO, 0, .08, .0745, .105, TE, SHELL)
    f.tube("bend-out-liner", BO, .012, .14, .061, .0745, BB, LINER)
    f.tube("bend-out-crimp", BO, .104, .116, .068, .0775, CR, LINER, role="detail")
    f.tube("cap-liner", CAP, -.06, .195, .061, .0745, BB, LINER)
    f.tube("cap-crimp", CAP, -.038, -.026, .068, .0775, CR, LINER, role="detail")
    f.tube("cap-collar", CAP, 0, .16, .0745, .105, TE, SHELL)
    f.tube("cap-straw", CAP, .054, .068, .1, .108, MU, TINT)
    f.tube("cap-hot", CAP, .082, .15, .1, .108, OR, TINT)
    f.hat("cap-cone", [(.16, .105), (.166, .1035), (.196, .083), (.2, .08)], MU, SHELL, bore=.07)
    for i, a in enumerate((90, 210, 330), 1):
        c, s = math.cos(math.radians(a)), math.sin(math.radians(a))
        f.cross(f"cap-strap-{i}", CAP, [(r * c - q * s, r * s + q * c) for r, q in ((.082, -.015), (.094, -.015), (.094, .015), (.082, .015))], .18, .268, BB, BAND)
    f.hat("hood-shadow", [(.262, .118), (.275, .132)], BB, SHELL)
    f.hat("hood-brim", [(.273, .146), (.277, .15), (.284, .149), (.29, .138)], OR, SHELL)
    f.hat("hood-ring", [(.289, .141), (.301, .117)], MU, TINT)
    f.hat("hood-crown", [(.3, .114), (.312, .087), (.324, .055), (.334, .024), (.34, .006)], OR, SHELL)
    f.lid("console-plate", CO, [(-.155, -.13), (.114, -.13), (.13, -.114), (.13, .114), (.114, .13), (-.155, .13)], -.01, 0, OR, SHELL)
    for name, w in (("right", -.13), ("left", .12)):
        f.side(f"console-arm-{name}", CO, [(-.155, -.01), (.13, -.01), (.13, -.034), (.075, -.056), (.015, -.095), (-.045, -.155), (-.09, -.225), (-.112, -.3), (-.155, -.3)], w, w + .01, TE, SHELL)
    f.tube("console-floor", CO, 0, .01, 0, .0745, BB, LINER, at=0.0)
    f.tube("console-stub", CO, 0, .06, .0745, .105, MU, SHELL, at=0.0)
    f.tube("console-band", CO, .045, .075, .1, .113, BB, BAND, at=0.0)
    f.tube("console-drain", CO, -.055, -.01, 0, .014, BB, SHELL, n=12, at=0.0)
    for tag, ink in (("clamp-1", OR), ("clamp-2", MU)):
        f.tube(f"{tag}-ring", tag, 0, .04, .1045, .113, BB, BAND, at=0.0)
        f.lid(f"{tag}-plate", tag, quad(-.155, -.1, -.145, .1), 0, .04, ink, BAND)
        for name, w in (("right", -.06), ("left", .06)):
            f.lid(f"{tag}-bar-{name}", tag, quad(-.145, w - .005, -.09, w + .005), 0, .04, BB, BAND)
    drawn = decisions(
        ("Poster of a dismantled mast: six open rings in teal, mustard and burnt orange lie in dark yokes; each tube wears a dark belt and two pairs of heat rings, a broad hot one and a narrow straw one. Beside them a boomerang bracket, a teal elbow and an orange hat.", "Plakat eines zerlegten Mastes: Sechs offene Ringe in Petrol, Senfgelb und Gebranntorange liegen in dunklen Jochen; jedes Rohr trägt ein dunkles Band und zwei Paar Anlassringe, einen breiten heissen und einen schmalen strohgelben. Daneben eine Bumerang-Konsole, ein Bogen in Petrol und ein oranger Hut."),
        ("Envelope 1.20 x 1.00 x 0.85 m as built. Sooted liners of 0.5 mm are 13.5 mm thick, heat rings stand 3 mm proud, belts are 8.5 mm, console sheets 10 mm instead of 3 mm, rods 15 mm instead of 12 mm, the weld seam 10 mm wide. Pipes follow each other in the inks teal, mustard, orange, so that no two neighbours match, lying or stacked.", "Hüllmass 1,20 x 1,00 x 0,85 m wie gebaut. Verrusste Innenrohre von 0,5 mm sind 13,5 mm dick, Anlassringe stehen 3 mm vor, Bänder messen 8,5 mm, Konsolenbleche 10 mm statt 3 mm, Stangen 15 mm statt 12 mm, die Schweissnaht ist 10 mm breit. Die Rohre folgen sich in Petrol, Senfgelb, Orange, so dass weder liegend noch gestapelt zwei Nachbarn gleich sind."),
        ("Heat tint is two hard rings instead of a gradient; label ghosts are torn cream plates with one dark bar of print; the conical hood is a hat with brim, ring and crown; the arms of the bracket are cut as boomerangs; one deck board is a pale replacement, one has a broken corner.", "Anlassfarbe sind zwei harte Ringe statt eines Verlaufs; Etikettenschatten sind eingerissene cremefarbene Schilder mit einem dunklen Druckbalken; die Kegelhaube ist ein Hut mit Krempe, Ring und Krone; die Konsolenarme sind als Bumerang geschnitten; ein Deckbrett ist ein heller Ersatz, eines hat eine gebrochene Ecke."),
        ("Mineral wool, end rings, nuts of the rods, rivets, wall flanges, seams of tee and bend.", "Mineralwolle, Endringe, Muttern der Stangen, Nieten, Wandflansche, Nähte von T-Stück und Bogen."))
    modelled = decisions(
        ("Open tubes in unlit spot colours, dark inside from end to end.", "Offene Rohre in unbeleuchteten Volltonfarben, innen durchgehend dunkel."),
        ("Same numbers as the drawing; rings, belts, clasps and labels stand 3 to 18 mm proud of the shells.", "Gleiche Zahlen wie die Zeichnung; Ringe, Bänder, Verschlüsse und Etiketten stehen 3 bis 18 mm vor den Mänteln."),
        ("Tubes are turned walls; yokes are extruded with round notches; the elbow is a loft of seven sections between two open legs.", "Rohre sind gedrehte Wände; Joche sind mit runden Ausklinkungen extrudiert; der Bogen ist ein Loft aus sieben Schnitten zwischen zwei offenen Schenkeln."),
        ("Everything the drawing omits; branch, elbow and stub end on a dark floor inside instead of running through.", "Alles, was die Zeichnung weglässt; Abzweig, Bogen und Stutzen enden innen auf einem dunklen Boden, statt durchzulaufen."))
    f.write(drawn, modelled, NOTES)


def s100():
    f = Yard(SLUG, FOLDER, 100, pen=.13)
    for i, w in enumerate((-.5, -.06, .38), 1):
        f.lid(f"skid-{i}", PA, quad(0, w, 1.2, w + .12), 0, .024, OR, WOOD)
        for j, u in enumerate((0, .52, 1.04), 1):
            f.side(f"block-{j}{i}", PA, [(u, .024), (u + .16, .024), (u + .148, .122), (u + .012, .122)], w, w + .12, BB, WOOD)
    for i, (w, ink) in enumerate(zip((-.5, -.29, -.08, .13, .34), (OR, MU, OR, CR, OR)), 1):
        f.lid(f"deck-board-{i}", PA, quad(0, w, 1.2, w + .16), .12, .144, ink, WOOD)
    low = [(.144, -.5), (.244, -.5), *cradle(.244, .299, 58.4, 6), (.244, .2), (.144, .2)]
    top = [(.354, .2), *cradle(.354, .299, 58.4, 6)[::-1], (.354, -.5), (.494, -.5), *cradle(.494, .559, 51.7, 6), (.494, .2)]
    for i, u in enumerate((.28, .63, .98), 1):
        f.cross(f"yoke-low-{i}", FR, low, u - .032, u + .032, BB, WOOD)
        f.cross(f"yoke-top-{i}", FR, top, u - .032, u + .032, BB, WOOD)
        for j, w in enumerate((-.27, -.04), 1):
            f.lid(f"rod-{i}{j}", FR, arc(u, w, .01, .01, n=6), .144, .505, MU, ROD)
    for p, (ink, warm, _) in INK.items():
        f.tube(f"{p}-liner", p, -.06, .934, .052, .073, BB, LINER, 22)
        f.tube(f"{p}-shell", p, 0, .94, .073, .105, ink, SHELL, 22)
        f.tube(f"{p}-foot", p, 0, .06, .09, .109, warm, TINT, 22)
        f.tube(f"{p}-top", p, .785, .89, .09, .109, warm, TINT, 22)
        f.tube(f"{p}-band", p, .89, .926, .098, .115, BB, BAND, 22)
    f.side("pipe-1-label", "pipe-1", [(.35, -.045), (.515, -.045), (.515, .02), (.49, .045), (.35, .045)], -.111, -.09, CR, GHOST)
    f.side("pipe-3-label", "pipe-3", [(.38, -.045), (.51, -.045), (.51, .045), (.35, .045), (.35, -.015)], -.111, -.09, CR, GHOST)
    f.tube("tee-liner", TEE, -.06, .494, .052, .073, BB, LINER, 22)
    f.tube("tee-shell", TEE, 0, .5, .073, .105, OR, SHELL, 22)
    f.tube("tee-foot", TEE, 0, .06, .09, .109, MU, TINT, 22)
    f.tube("tee-top", TEE, .355, .45, .09, .109, MU, TINT, 22)
    f.tube("tee-band", TEE, .45, .486, .098, .115, BB, BAND, 22)
    cheeks(f, .073, 8, .076)
    f.tube("branch-floor", TEE, .106, .124, 0, .073, BB, LINER, 22, at=.25)
    f.tube("branch-shell", TEE, .074, .255, .073, .105, OR, SHELL, 22, at=.25)
    f.tube("branch-hot", TEE, .13, .205, .09, .109, MU, TINT, 22, at=.25)
    f.tube("branch-liner", TEE, .124, .295, .052, .073, BB, LINER, 22, at=.25)
    f.tube("branch-band", TEE, .205, .241, .098, .115, BB, BAND, 22, at=.25)
    f.tube("bend-leg", BI, 0, .08, .073, .105, TE, SHELL, 22)
    f.tube("bend-floor", BI, .03, .05, 0, .073, BB, LINER, 22)
    f.tube("bend-hot", BI, 0, .06, .09, .109, OR, TINT, 22)
    f.knee("bend-knee", (0, 11, 22, 33, 45), .105, TE)
    f.tube("bend-out-floor", BO, 0, .018, 0, .073, BB, LINER, 22)
    f.tube("bend-out-shell", BO, 0, .08, .073, .105, TE, SHELL, 22)
    f.tube("bend-out-liner", BO, .018, .14, .052, .073, BB, LINER, 22)
    f.tube("cap-liner", CAP, -.06, .194, .052, .073, BB, LINER, 22)
    f.tube("cap-collar", CAP, 0, .16, .073, .105, TE, SHELL, 22)
    f.tube("cap-hot", CAP, .07, .145, .09, .109, OR, TINT, 22)
    f.hat("cap-cone", [(.16, .105), (.2, .082)], MU, SHELL, bore=.062)
    for i, a in enumerate((90, 210, 330), 1):
        c, s = math.cos(math.radians(a)), math.sin(math.radians(a))
        f.cross(f"cap-strap-{i}", CAP, [(r * c - q * s, r * s + q * c) for r, q in ((.075, -.016), (.095, -.016), (.095, .016), (.075, .016))], .18, .268, BB, BAND)
    f.hat("hood-brim", [(.264, .13), (.272, .15), (.284, .148), (.291, .134)], OR, SHELL)
    f.hat("hood-ring", [(.29, .137), (.307, .1)], MU, TINT)
    f.hat("hood-crown", [(.306, .096), (.322, .06), (.34, .008)], OR, SHELL)
    f.lid("console-plate", CO, quad(-.155, -.13, .13, .13), -.02, 0, OR, SHELL)
    for name, w in (("right", -.13), ("left", .11)):
        f.side(f"console-arm-{name}", CO, [(-.155, -.02), (.13, -.02), (.13, -.045), (.03, -.095), (-.055, -.185), (-.1, -.3), (-.155, -.3)], w, w + .02, TE, SHELL)
    f.tube("console-floor", CO, 0, .016, 0, .073, BB, LINER, 22, at=0.0)
    f.tube("console-stub", CO, 0, .06, .073, .105, MU, SHELL, 22, at=0.0)
    f.tube("console-band", CO, .012, .047, .094, .114, BB, BAND, 22, at=0.0)
    for tag, ink in (("clamp-1", OR), ("clamp-2", MU)):
        f.tube(f"{tag}-ring", tag, 0, .04, .1, .12, BB, BAND, 22, at=0.0)
        f.lid(f"{tag}-plate", tag, [(-.155, -.1), (-.135, -.1), (-.135, -.075), (-.09, -.075), (-.09, -.05), (-.135, -.05), (-.135, .05), (-.09, .05), (-.09, .075), (-.135, .075), (-.135, .1), (-.155, .1)], 0, .04, ink, BAND)
    drawn = decisions(
        ("Coarser print of the lying mast: each tube is one field of colour between one broad heat ring at either end and one dark belt; labels are two cream patches, the hood keeps its ring.", "Gröberer Druck des liegenden Mastes: Jedes Rohr ist ein Farbfeld zwischen je einem breiten Anlassring an beiden Enden und einem dunklen Band; die Etiketten sind zwei cremefarbene Flecken, die Haube behält ihren Ring."),
        ("Envelope as built. Walls are 32 mm of colour over 21 mm of soot, belts 36 mm wide, 10 mm proud and set back 14 mm from the rim, heat rings 60 to 105 mm wide, labels 165 x 90 mm instead of 140 x 70 mm, console sheets and clamps 20 mm, rods 20 mm.", "Hüllmass wie gebaut. Wände sind 32 mm Farbe über 21 mm Russ, Bänder 36 mm breit, 10 mm vorstehend und 14 mm hinter dem Rand, Anlassringe 60 bis 105 mm breit, Etiketten 165 x 90 mm statt 140 x 70 mm, Konsolenbleche und Wandhalter 20 mm, Stangen 20 mm."),
        ("Five deck boards of 160 mm for seven of 100 mm, laid straight on the blocks; one heat ring per end instead of two; plate and bars of a clamp are one comb-shaped plate; notches have six chords.", "Fünf Deckbretter von 160 mm für sieben von 100 mm, direkt auf den Klötzen; ein Anlassring je Ende statt zwei; Platte und Stäbe eines Wandhalters sind eine kammförmige Platte; Ausklinkungen haben sechs Sehnen."),
        ("Clasps, crimps of the spigots, weld seams, print on the labels, condensate drain, cross boards, broken board corner, shadow plate under the hood.", "Verschlüsse, Sicken der Einsteckenden, Schweissnähte, Druck auf den Etiketten, Kondensatablauf, Querbretter, gebrochene Brettecke, Schattenplatte unter der Haube."))
    modelled = decisions(
        ("The coarser print in the round; every tube stays open and dark inside.", "Der gröbere Druck als Körper; jedes Rohr bleibt offen und innen dunkel."),
        ("Same numbers as the drawing; belts stand 10 mm, heat rings 4 mm proud.", "Gleiche Zahlen wie die Zeichnung; Bänder stehen 10 mm, Anlassringe 4 mm vor."),
        ("Tubes are turned walls, the elbow a loft of five sections, the hood three stacked cones.", "Rohre sind gedrehte Wände, der Bogen ein Loft aus fünf Schnitten, die Haube drei gestapelte Kegel."),
        ("Everything the drawing of this scale omits; branch, elbow and stub end on a dark floor.", "Alles, was die Zeichnung dieses Massstabs weglässt; Abzweig, Bogen und Stutzen enden auf einem dunklen Boden."))
    f.write(drawn, modelled)


def s200():
    f = Yard(SLUG, FOLDER, 200, pen=.1)
    for i, w in enumerate((-.5, -.07, .36), 1):
        f.lid(f"runner-{i}", PA, quad(0, w, 1.2, w + .14), 0, .1, BB, WOOD)
    for i, (w0, w1, ink) in enumerate(((-.5, -.22, OR), (-.16, .16, MU), (.22, .5, OR)), 1):
        f.lid(f"deck-{i}", PA, quad(0, w0, 1.2, w1), .1, .144, ink, WOOD)
    low = [(.144, -.5), (.244, -.5), *cradle(.244, .299, 58.4, 4), (.244, .2), (.144, .2)]
    top = [(.354, .2), *cradle(.354, .299, 58.4, 4)[::-1], (.354, -.5), (.494, -.5), *cradle(.494, .559, 51.7, 4), (.494, .2)]
    for i, u in enumerate((.28, .63, .98), 1):
        f.cross(f"yoke-low-{i}", FR, low, u - .036, u + .036, BB, WOOD)
        f.cross(f"yoke-top-{i}", FR, top, u - .036, u + .036, BB, WOOD)
        for j, w in enumerate((-.27, -.04), 1):
            f.lid(f"rod-{i}{j}", FR, quad(u - .015, w - .015, u + .015, w + .015), .144, .494, MU, ROD)
    for p, (ink, warm, _) in INK.items():
        f.tube(f"{p}-liner", p, -.06, .928, .039, .069, BB, LINER, 16)
        f.tube(f"{p}-shell", p, 0, .94, .069, .105, ink, SHELL, 16)
        f.tube(f"{p}-top", p, .77, .872, .078, .111, warm, TINT, 16)
        f.tube(f"{p}-band", p, .872, .927, .086, .119, BB, BAND, 16)
    f.side("pipe-1-label", "pipe-1", [(.4, -.055), (.56, -.055), (.56, .055), (.4, .055)], -.112, -.08, CR, GHOST)
    f.tube("tee-liner", TEE, -.06, .488, .039, .069, BB, LINER, 16)
    f.tube("tee-shell", TEE, 0, .5, .069, .105, OR, SHELL, 16)
    f.tube("tee-band", TEE, .432, .487, .086, .119, BB, BAND, 16)
    cheeks(f, .069, 6, .074)
    f.tube("branch-floor", TEE, .104, .135, 0, .069, BB, LINER, 16, at=.25)
    f.tube("branch-shell", TEE, .072, .24, .069, .105, OR, SHELL, 16, at=.25)
    f.tube("branch-hot", TEE, .15, .21, .078, .111, MU, TINT, 16, at=.25)
    f.tube("branch-liner", TEE, .135, .295, .036, .077, BB, LINER, 16, at=.25)
    f.knee("bend-knee", (0, 15, 30, 45), .105, TE, start=0)
    f.tube("bend-out-floor", BO, -.004, .03, 0, .069, BB, LINER, 16)
    f.tube("bend-out-shell", BO, 0, .085, .069, .105, TE, SHELL, 16)
    f.tube("bend-out-liner", BO, .03, .14, .036, .077, BB, LINER, 16)
    f.tube("cap-collar", CAP, 0, .165, 0, .105, TE, SHELL, 16)
    f.tube("cap-neck", CAP, -.06, .245, 0, .075, BB, LINER, 16)
    f.hat("hood-brim", [(.24, .138), (.25, .15), (.29, .136)], OR, SHELL)
    f.hat("hood-crown", [(.288, .126), (.34, .016)], MU, SHELL)
    f.lid("console-plate", CO, quad(-.155, -.13, .13, .13), -.036, 0, OR, SHELL)
    for name, w in (("right", -.13), ("left", .094)):
        f.side(f"console-arm-{name}", CO, [(-.155, -.036), (.13, -.036), (-.05, -.16), (-.1, -.3), (-.155, -.3)], w, w + .036, TE, SHELL)
    f.tube("console-stub", CO, 0, .06, .069, .105, BB, SHELL, 16, at=0.0)
    for tag, ink in (("clamp-1", OR), ("clamp-2", MU)):
        f.tube(f"{tag}-ring", tag, 0, .04, .095, .131, BB, BAND, 16, at=0.0)
        f.lid(f"{tag}-plate", tag, quad(-.155, -.1, -.112, .1), 0, .04, ink, BAND)
    drawn = decisions(
        ("Stencil: six open rings on notched dark yokes, one hot ring and one dark belt at the head of each tube, the stub of the tee above, bracket, elbow and hat beside the stack.", "Schablone: sechs offene Ringe auf ausgeklinkten dunklen Jochen, ein heisser Ring und ein dunkles Band am Kopf jedes Rohrs, darüber der Stummel des T-Stücks, neben dem Stapel Konsole, Bogen und Hut."),
        ("Envelope as built. Walls are 36 mm of colour over 30 mm of soot, so the bore is 78 mm instead of 150 mm; belts are 55 mm wide, 14 mm proud and set back 13 mm from the rim, console sheets 36 mm, clamp rings 36 mm, the one label 160 x 110 mm; the rods are square mustard bars of 30 mm instead of 12 mm round.", "Hüllmass wie gebaut. Wände sind 36 mm Farbe über 30 mm Russ, die Bohrung misst darum 78 mm statt 150 mm; Bänder sind 55 mm breit, stehen 14 mm vor und sitzen 13 mm hinter dem Rand, Konsolenbleche 36 mm, Schellenringe 36 mm, das eine Etikett 160 x 110 mm; die Stangen sind senfgelbe Vierkantstäbe von 30 mm statt 12 mm rund."),
        ("Three deck planks on three runners for boards, blocks and skids; one heat ring per tube; one label of two; collar and neck of the cap are filled; the hood is an orange brim under a mustard crown.", "Drei Deckplanken auf drei Kufen für Bretter, Klötze und Kufenbretter; ein Anlassring je Rohr; ein Etikett von zweien; Kragen und Hals der Haube sind voll; der Hut ist eine orange Krempe unter einer senfgelben Krone."),
        ("Straps of the hood, foot rings, cone of the cap, belts of branch and console, replacement board.", "Haubenstege, Fussringe, Kegel der Haube, Bänder von Abzweig und Konsole, Ersatzbrett."))
    modelled = decisions(
        ("The stencil in the round, tubes, branch and elbow open at their mouths.", "Die Schablone als Körper, Rohre, Abzweig und Bogen an ihren Mündungen offen."),
        ("Same numbers as the drawing.", "Gleiche Zahlen wie die Zeichnung."),
        ("Tubes have 16 chords, notches four; the elbow is a loft of five sections with its leg.", "Rohre haben 16 Sehnen, Ausklinkungen vier; der Bogen ist mit seinem Schenkel ein Loft aus fünf Schnitten."),
        ("Everything the drawing of this scale omits; the foot of the elbow is closed.", "Alles, was die Zeichnung dieses Massstabs weglässt; der Fuss des Bogens ist geschlossen."))
    f.write(drawn, modelled)


def s500():
    f = Yard(SLUG, FOLDER, 500, pen=.1)
    f.lid("pallet-slab", PA, quad(0, -.5, 1.2, .5), 0, .144, OR, WOOD)
    for i, u in enumerate((.25, .63, 1.01), 1):
        f.cross(f"yoke-{i}", FR, quad(.144, -.5, .494, .2), u - .045, u + .045, BB, WOOD)
    for p, (ink, _, _) in INK.items():
        f.tube(f"{p}-core", p, -.06, .955, 0, .06, BB, LINER, 10)
        f.tube(f"{p}-bar", p, 0, .94, 0, .11, ink, SHELL, 12)
    f.tube("tee-core", TEE, -.06, .515, 0, .06, BB, LINER, 10)
    f.tube("tee-bar", TEE, 0, .5, 0, .11, OR, SHELL, 12)
    f.tube("branch-bar", TEE, 0, .28, 0, .11, OR, SHELL, 12, at=.25)
    f.tube("branch-core", TEE, .2, .295, 0, .06, BB, LINER, 10, at=.25)
    f.knee("bend-bar", (0, 22, 45), .11, TE, start=0, end=.125)
    f.tube("bend-core", BO, .03, .14, 0, .06, BB, LINER, 10)
    f.tube("cap-post", CAP, -.06, .23, 0, .105, TE, SHELL, 12)
    f.hat("cap-hood", [(.22, .15), (.265, .15), (.34, .03)], MU, SHELL)
    f.side("console-wedge", CO, [(-.155, .06), (.13, .06), (.13, -.075), (-.06, -.15), (-.08, -.3), (-.155, -.3)], -.13, .13, BB, SHELL)
    for tag in ("clamp-1", "clamp-2"):
        f.lid(f"{tag}-block", tag, quad(-.17, -.1, -.08, .1), 0, .08, BB, BAND)
    drawn = decisions(
        ("Pictogram: bars in teal, mustard and orange across three dark posts, dark dots as openings, a mustard hat beside them; upright a mast in coloured fields.", "Piktogramm: Balken in Petrol, Senfgelb und Orange quer über drei dunklen Pfosten, dunkle Punkte als Öffnungen, daneben ein senfgelber Hut; aufgerichtet ein Mast aus Farbfeldern."),
        ("Envelope as built. Bars are 220 mm thick instead of 210 mm, openings are dots of 120 mm, yokes 90 mm wide instead of 60 mm, clamps 90 x 200 x 80 mm blocks.", "Hüllmass wie gebaut. Balken sind 220 mm dick statt 210 mm, Öffnungen Punkte von 120 mm, Joche 90 mm breit statt 60 mm, Wandhalter Klötze von 90 x 200 x 80 mm."),
        ("Tubes are filled bars; lower and upper yoke are one board; the pallet is one slab; console and stub are one wedge.", "Rohre sind volle Balken; unteres und oberes Joch sind ein Brett; die Palette ist eine Platte; Konsole und Stutzen sind ein Keil."),
        ("Heat rings, belts, labels, notches, rods, boards and gaps of the pallet, neck of the cap.", "Anlassringe, Bänder, Etiketten, Ausklinkungen, Stangen, Bretter und Lücken der Palette, Hals der Haube."))
    modelled = decisions(
        ("The pictogram in the round; every element that moves alone keeps its own figure.", "Das Piktogramm als Körper; jedes allein bewegte Element behält seine eigene Figur."),
        ("Same numbers as the drawing; the dark openings are cores that stand 15 mm out of the bars, 60 mm at the spigots.", "Gleiche Zahlen wie die Zeichnung; die dunklen Öffnungen sind Kerne, die 15 mm aus den Balken ragen, 60 mm an den Einsteckenden."),
        ("Bars have twelve chords, the elbow is a loft of four sections.", "Balken haben zwölf Sehnen, der Bogen ist ein Loft aus vier Schnitten."),
        ("Everything the drawing of this scale omits; nothing is hollow.", "Alles, was die Zeichnung dieses Massstabs weglässt; nichts ist hohl."))
    f.write(drawn, modelled)


s50()
s100()
s200()
s500()
