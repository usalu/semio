"""📐️ Retro: used rectangular duct stack, a totem of three open ducts in teal and burnt orange between mustard flange frames, crowned by a trapezoid reducer and a dark-throated bend, every scale drawn for itself.

@see ../style-notes-retro.md
@see ../reports/used-rectangular-duct-stack.md
"""
import sys
from pathlib import Path
K = Path(__file__).resolve().parents[1]
T2 = next(K.parents[2].glob("*11/*30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES"))
sys.path.insert(0, str(next(T2.glob("*retro/retro_c_kit.py")).parent))
import retro_c_kit as kit, own
from retro_c_kit import Fig, arc, decisions, pts, r4, r5
kit.STUDY = next(K.glob("*generated")) / "retro" / "study"
kit.CREATED = "2026-12-24"

SLUG, FOLDER = "used-rectangular-duct-stack", "🧱️components/used-rectangular-duct-stack"
PA, TA, TB, D1, D2, D3, RE, BE = "pallet", "trapeze-a", "trapeze-b", "duct-1", "duct-2", "duct-3", "reducer", "bend"
SHEET, ZINC, WOOD, SEAL = "galvanised-steel", "zinc-plated-steel", "softwood", "sealant"
OR, MU, TE, BB, CR = "burnt-orange-flat", "mustard-flat", "teal-flat", "brown-black", "cream"
NOTES = {"en": "Retro rendition drawn by hand for each scale on the rig of the used duct stack: three open sheet-metal ducts in teal, burnt orange and teal between mustard flange frames, cream folds crossing every panel, a dark lining that shows the ducts are hollow, on top a trapezoid reducer and a quarter bend with bright vane edges in its dark throat, brown-black trapeze hangers and a mustard and burnt-orange pallet.", "de": "Retro-Fassung, für jeden Massstab von Hand auf dem Rig des gebrauchten Luftkanalstapels gezeichnet: drei offene Blechkanäle in Petrol, Gebranntorange und Petrol zwischen senfgelben Flanschrahmen, cremefarbene Kreuzkantungen auf jeder Fläche, eine dunkle Innenhaut, die die Kanäle hohl zeigt, darauf ein trapezförmiger Übergang und ein Viertelbogen mit hellen Leitblechkanten im dunklen Schlund, braunschwarze Trapezabhängungen und eine Palette in Senfgelb und Gebranntorange."}


def order(near, ahead, up):
    """🧭️ Paint order of a part: the side elevation is seen from -z, the front from +x, the plan from above."""
    return (2 - near, ahead, up)


def quad(a0, b0, a1, b1):
    """▭ The four corners of a rectangle."""
    return [(a0, b0), (a1, b0), (a1, b1), (a0, b1)]


def loops(outer, inner):
    """🖼️ A rectangle with a rectangular opening as path data."""
    line = lambda points: "M" + " L".join(f"{r4(a)} {r4(b)}" for a, b in points) + " Z"
    return line(outer) + " " + line(inner[::-1])


def crease(a0, b0, a1, b1, d):
    """✖️ The crossed fold of a pressed panel as one twelve-cornered outline, its bands d high at the ends."""
    am, bm, t = (a0 + a1) / 2, (b0 + b1) / 2, (a1 - a0) * (b1 - b0 - 2 * d) / (2 * (b1 - b0 - d))
    return [(a0, b0), (am, bm - d / 2), (a1, b0), (a1, b0 + d), (a1 - t, bm), (a1, b1 - d), (a1, b1), (am, bm + d / 2), (a0, b1), (a0, b1 - d), (a0 + t, bm), (a0, b0 + d)]


def elbow(ro, ri, ahead, across, n):
    """🥐️ The plan outline of a quarter ring about the bend centre (1.42, -0.25) with its two straight collars."""
    return [(ahead, -.25 + ro)] + arc(1.42, -.25, ro, ro, 90, 180, n) + [(1.42 - ro, across), (1.42 - ri, across)] + arc(1.42, -.25, ri, ri, 180, 90, max(3, n // 2)) + [(ahead, -.25 + ri)]


def corner(a, b, sa, sb, leg, wide):
    """📐️ A pressed corner piece: an L with its outer corner at (a, b)."""
    return [(a, b), (a + sa * leg, b), (a + sa * leg, b + sb * wide), (a + sa * wide, b + sb * wide), (a + sa * wide, b + sb * leg), (a, b + sb * leg)]


def hood(half, low, high, t):
    """🕳️ The dark skin on the two flanks and the ceiling of a duct; the floor keeps the ink of the sheet, so the opening shows its depth."""
    return [(-half, low), (-half, high), (half, high), (half, low), (half - t, low), (half - t, high - t), (t - half, high - t), (t - half, low)]


class Sheet(Fig):
    """🧰️ The drawing board with the four cuts of sheet-metal work: box, lid, frame across the duct and frame beside it."""

    def box(self, id, bone, x0, x1, y0, y1, z0, z1, ink, material, z=None, **kw):
        self.slab(id, bone, quad(x0, y0, x1, y1), z0, z1, ink, material, z or order(z0, x1, y1), **kw)

    def lid(self, id, bone, outline, y0, y1, ink, material, z=None, **kw):
        """🪧️ A level plate with a world (ahead, left) outline."""
        o = self.rest[bone]["o"]
        self.board(id, bone, [(x - o[0], w - o[2]) for x, w in outline], y0 - o[1], y1 - o[1], ink, material, z or order(min(w for _, w in outline), max(x for x, _ in outline), y1), **kw)

    def face(self, id, bone, outline, x0, x1, ink, material, z=None, hole=None, role="body"):
        """🖼️ An upright plate across the duct with a world (left, up) outline and an optional opening."""
        o, w, h = self.rest[bone]["o"], [a for a, _ in outline], [b for _, b in outline]
        base = self.base(id, bone, ink, z or order(min(w), x1, max(h)), role)
        front = {"kind": "path", "d": loops(outline, hole)} if hole else {"kind": "poly", "points": pts(outline, r4), "closed": True}
        self.shape(("elevation",), {**base, "kind": "poly", "points": pts(quad(x0 - o[0], min(h) - o[1], x1 - o[0], max(h) - o[1]), r4), "closed": True})
        self.shape(("front",), {**base, **front})
        self.shape(("plan",), {**base, "kind": "poly", "points": pts(quad(x0, min(w), x1, max(w)), r4), "closed": True})
        turned = lambda points: pts([(b - o[1], a) for a, b in points])
        self.solid(id, "extrude", bone, ink, material, role, {"profile": turned(outline), "plane": "yz", "from": r5(x0 - o[0]), "to": r5(x1 - o[0]), **({"holes": [turned(hole)]} if hole else {})})

    def side(self, id, bone, outline, hole, z0, z1, ink, material, z=None):
        """🪟️ An upright frame beside the duct with a world (ahead, up) outline and its opening."""
        o, x, h = self.rest[bone]["o"], [a for a, _ in outline], [b for _, b in outline]
        base = self.base(id, bone, ink, z or order(z0, max(x), max(h)))
        local = lambda points: [(a - o[0], b - o[1]) for a, b in points]
        self.shape(("elevation",), {**base, "kind": "path", "d": loops(local(outline), local(hole))})
        self.shape(("front",), {**base, "kind": "poly", "points": pts(quad(z0, min(h), z1, max(h)), r4), "closed": True})
        self.shape(("plan",), {**base, "kind": "poly", "points": pts(quad(min(x), z0, max(x), z1), r4), "closed": True})
        self.solid(id, "extrude", bone, ink, material, "body", {"profile": pts(local(outline)), "plane": "xy", "from": r5(z0), "to": r5(z1), "holes": [pts(local(hole))]})


def s50():
    f = Sheet(SLUG, FOLDER, 50)
    for i, (a, b, ink) in enumerate([(-.4, -.255, MU), (-.21375, -.11375, OR), (-.0725, .0725, MU), (.11375, .21375, OR)]):
        f.box(f"deck-{i}", PA, .15, 1.35, .122, .144, a, b, ink, WOOD)
    f.lid("deck-4", PA, [(.15, .255), (1.35, .255), (1.35, .296), (1.304, .327), (1.322, .352), (1.27, .4), (.15, .4)], .122, .144, MU, WOOD)
    f.lid("deck-4-break", PA, [(1.35, .296), (1.304, .327), (1.322, .352), (1.27, .4), (1.248, .4), (1.298, .352), (1.278, .322), (1.35, .276)], .144, .146, CR, WOOD)
    for i, x in enumerate([.15, .6775, 1.205]):
        f.box(f"cross-{i}", PA, x, x + .145, .1, .122, -.4, .4, OR, WOOD, order(-.4, x + .144, .122))
        for tag, a, b in [("right", -.4, -.3), ("mid", -.0725, .0725), ("left", .3, .4)]:
            f.slab(f"block-{i}-{tag}", PA, [(x + .014, .022), (x + .131, .022), (x + .145, .04), (x + .145, .1), (x, .1), (x, .04)], a, b, MU, WOOD, order(a + .001, x + .14, .1))
    for tag, a, b in [("right", -.4, -.3), ("mid", -.0725, .0725), ("left", .3, .4)]:
        f.slab(f"skid-{tag}", PA, [(.15, .01), (.162, 0), (1.338, 0), (1.35, .01), (1.35, .022), (.15, .022)], a, b, OR, WOOD, order(a, 1.35, .022))
    for bone, x in [(TA, .4), (TB, 1.1)]:
        f.slab(f"{bone}-rail", bone, [(x - .0205, .144), (x - .0125, .144), (x - .0125, .149), (x - .0155, .149), (x - .0155, .16), (x + .0155, .16), (x + .0155, .149), (x + .0125, .149), (x + .0125, .144), (x + .0205, .144), (x + .0205, .165), (x - .0205, .165)], -.4, .4, BB, ZINC, order(-.4, x + .02, .165))
        for tag, w in [("right", -.36), ("left", .36)]:
            f.path(f"{bone}-rod-{tag}", bone, [(x, .15, w, .0065), (x, .38, w, .006), (x, .593, w, .0055)], BB, ZINC, order(w - .006, x + .006, .593))
            f.path(f"{bone}-rod-{tag}-cut", bone, [(x, .593, w, .0065), (x, .615, w, .005)], OR, ZINC, order(w - .0065, x + .0065, .615))
            f.lid(f"{bone}-nut-{tag}", bone, arc(x, w, .0125, .0125, n=6), .165, .177, MU, ZINC, order(w - .02, x + .0125, .177))
    for bone, y, ink in [(D1, .165, TE), (D2, .525, OR), (D3, .885, TE)]:
        f.face(f"{bone}-shell", bone, quad(-.3, y, .3, y + .3), .003, 1.497, ink, SHEET, hole=quad(-.292, y + .008, .292, y + .292))
        f.face(f"{bone}-lining", bone, hood(.292, y + .008, y + .292, .004), .003, 1.497, BB, SHEET)
        f.slab(f"{bone}-crease-right", bone, crease(.012, y, 1.488, y + .3, .011), -.302, -.3, CR, SHEET, order(-.302, 1.48, y + .3))
        f.slab(f"{bone}-crease-left", bone, crease(.012, y, 1.488, y + .3, .011), .3, .302, CR, SHEET, order(.3, 1.48, y + .3))
        f.lid(f"{bone}-crease-top", bone, crease(.012, -.3, 1.488, .3, .012), y + .3, y + .302, CR, SHEET, order(-.299, 1.48, y + .302))
        for end, a, b, c, d in [("rear", .003, .012, 0, .014), ("front", 1.488, 1.497, 1.486, 1.5)]:
            f.face(f"{bone}-flange-{end}", bone, quad(-.33, y - .03, .33, y + .33), a, b, MU, SHEET, hole=quad(-.3, y, .3, y + .3))
            for tag, w, h, sw, sh in [("low-right", -.33, y - .03, 1, 1), ("low-left", .33, y - .03, -1, 1), ("high-right", -.33, y + .33, 1, -1), ("high-left", .33, y + .33, -1, -1)]:
                f.face(f"{bone}-corner-{end}-{tag}", bone, corner(w, h, sw, sh, .08, .03), c, d, BB, SHEET, order(-.331, d + .001, h))
    for id, bone, a, b, h in [("sealant-1-top", D1, -.23, .03, .48), ("sealant-1-low", D1, .08, .23, .15), ("sealant-2", D2, -.24, -.1, .509), ("sealant-3", D3, -.04, .23, 1.2)]:
        f.face(id, bone, quad(a, h - .006, b, h + .006), 1.497, 1.5, BB, SEAL, (2.1, 1.502, h))
    f.slab("patch", D2, [(.862, .575), (1.138, .575), (1.15, .587), (1.15, .763), (1.138, .775), (.862, .775), (.85, .763), (.85, .587)], -.306, -.3, TE, SHEET, order(-.306, 1.15, .775))
    for i, (x, y) in enumerate([(.87, .595), (1.0, .595), (1.13, .595), (1.13, .755), (1.0, .755), (.87, .755)]):
        f.orb(f"patch-rivet-{i}", D2, (x, y, -.306), (.008, .008, .005), CR, SHEET, order(-.311, x, y))
    f.slab("label", D1, [(.2, .345), (.32, .335), (.34, .35), (.34, .425), (.2, .425)], -.306, -.302, MU, SHEET, order(-.306, .34, .425))
    f.path("dust", D1, [(.1, .19, -.302, .003), (.3, .197, -.302, .005), (.48, .192, -.302, .003)], CR, SHEET, order(-.307, .48, .2), slender=True)
    f.lid("reducer-bottom", RE, [(.06, -.3), (.56, -.2), (.56, .2), (.06, .3)], 1.215, 1.223, OR, SHEET)
    f.lid("reducer-top", RE, [(.06, -.3), (.56, -.2), (.56, .2), (.06, .3)], 1.507, 1.515, OR, SHEET)
    f.lid("reducer-ceiling", RE, [(.063, -.29), (.557, -.19), (.557, .19), (.063, .29)], 1.503, 1.507, BB, SHEET)
    for tag, s in [("right", -1), ("left", 1)]:
        f.lid(f"reducer-wall-{tag}", RE, [(.06, s * .3), (.56, s * .2), (.56, s * .192), (.06, s * .292)], 1.223, 1.507, TE, SHEET, order(s * .3, .56, 1.507))
        f.lid(f"reducer-lining-{tag}", RE, [(.063, s * .291), (.557, s * .192), (.557, s * .188), (.063, s * .287)], 1.227, 1.503, BB, SHEET, order(s * .29 + .01, .55, 1.503))
        f.lid(f"reducer-crease-{tag}", RE, [(.072, s * .284), (.072, s * .27), (.548, -s * .188), (.548, -s * .174)], 1.515, 1.517, CR, SHEET, order(-.28, .54, 1.517))
    f.face("reducer-flange-large", RE, quad(-.33, 1.185, .33, 1.545), .063, .072, MU, SHEET, hole=quad(-.3, 1.215, .3, 1.515))
    f.face("reducer-flange-small", RE, quad(-.23, 1.185, .23, 1.545), .548, .56, MU, SHEET, hole=quad(-.2, 1.215, .2, 1.515))
    for tag, w, h, sw, sh in [("low-right", -.33, 1.185, 1, 1), ("low-left", .33, 1.185, -1, 1), ("high-right", -.33, 1.545, 1, -1), ("high-left", .33, 1.545, -1, -1)]:
        f.face(f"reducer-corner-{tag}", RE, corner(w, h, sw, sh, .08, .03), .06, .074, BB, SHEET, order(-.331, .075, h))
    f.lid("bend-bottom", BE, elbow(.7, .1, 1.467, -.297, 14), 1.215, 1.223, OR, SHEET, (2.25, 1.45, 1.223))
    f.lid("bend-top", BE, elbow(.7, .1, 1.467, -.297, 14), 1.507, 1.515, OR, SHEET, (2.25, 1.45, 1.515))
    f.lid("bend-ceiling", BE, elbow(.69, .11, 1.467, -.297, 14), 1.503, 1.507, BB, SHEET, (2.249, 1.449, 1.507))
    f.lid("bend-wall-outer", BE, elbow(.7, .692, 1.467, -.297, 14), 1.223, 1.507, TE, SHEET, (2.19, 1.4, 1.5))
    f.lid("bend-lining-outer", BE, elbow(.692, .688, 1.467, -.297, 14), 1.223, 1.507, BB, SHEET, (2.2, 1.41, 1.5))
    f.lid("bend-wall-inner", BE, elbow(.108, .1, 1.467, -.297, 8), 1.223, 1.507, TE, SHEET, (2.24, 1.44, 1.5))
    f.lid("bend-lining-inner", BE, elbow(.112, .108, 1.467, -.297, 8), 1.223, 1.507, BB, SHEET, (2.235, 1.435, 1.5))
    f.lid("vane-1", BE, arc(1.42, -.25, .224, .224, 90, 180, 8) + arc(1.42, -.25, .216, .216, 180, 90, 8), 1.227, 1.503, BB, SHEET, (2.21, 1.415, 1.49))
    f.lid("vane-2", BE, [(1.42, .146)] + arc(1.42, -.25, .364, .364, 103, 180, 9) + arc(1.42, -.25, .356, .356, 180, 103, 9) + [(1.42, .138)], 1.227, 1.503, BB, SHEET, (2.21, 1.415, 1.49))
    f.lid("vane-3", BE, arc(1.42, -.25, .524, .524, 90, 180, 12) + arc(1.42, -.25, .516, .516, 180, 90, 12), 1.227, 1.503, BB, SHEET, (2.21, 1.415, 1.49))
    for i, x, w, ink in [(1, 1.2, -.03, MU), (2, 1.06, None, CR), (3, .9, .27, MU)]:
        f.path(f"vane-{i}-edge-side", BE, [(x, 1.227, -.25, .009), (x, 1.503, -.25, .009)], ink, SHEET, (2.22, x, 1.48))
        f.path(f"vane-{i}-edge-front", BE, [(1.42, 1.227, w, .009), (1.42, 1.503, w, .009)] if w is not None else [(1.42, 1.227, .115, .009), (1.424, 1.34, .172, .009), (1.422, 1.42, .16, .009), (1.42, 1.503, .124, .009)], ink, SHEET, (2.215, 1.43, 1.48))
    f.face("bend-flange-front", BE, quad(-.18, 1.185, .48, 1.545), 1.458, 1.467, MU, SHEET, (2.26, 1.47, 1.545), hole=quad(-.15, 1.215, .45, 1.515))
    f.side("bend-flange-side", BE, quad(.69, 1.185, 1.35, 1.545), quad(.72, 1.215, 1.32, 1.515), -.297, -.288, MU, SHEET, (2.3, 1.35, 1.545))
    for tag, h, sh in [("low", 1.185, 1), ("high", 1.545, -1)]:
        for end, w, sw in [("right", -.18, 1), ("left", .48, -1)]:
            f.face(f"bend-corner-front-{tag}-{end}", BE, corner(w, h, sw, sh, .08, .03), 1.456, 1.47, BB, SHEET, (2.27, 1.475, 1.546))
        for end, x, sx in [("rear", .69, 1), ("ahead", 1.35, -1)]:
            f.slab(f"bend-corner-side-{tag}-{end}", BE, corner(x, h, sx, sh, .08, .03), -.3, -.286, BB, SHEET, (2.31, 1.351, 1.546))
    f.face("bend-sealant-top", BE, quad(.04, 1.524, .32, 1.536), 1.467, 1.47, BB, SEAL, (2.28, 1.476, 1.54))
    f.face("bend-sealant-low", BE, quad(-.09, 1.194, .05, 1.206), 1.467, 1.47, BB, SEAL, (2.28, 1.476, 1.2))
    f.box("bend-sealant-side", BE, .83, 1.09, 1.524, 1.536, -.3, -.297, BB, SEAL, (2.32, 1.352, 1.54))
    drawn = decisions(
        ("A totem of three open ducts, teal, burnt orange, teal, each framed by mustard flanges with brown-black corner pieces and crossed by a cream fold; on top a burnt-orange trapezoid and a burnt-orange quarter ring with teal walls and a dark throat striped by bright vane edges; below brown-black hangers with thin standing rods on a mustard and burnt-orange pallet.", "Ein Totem aus drei offenen Kanälen, Petrol, Gebranntorange, Petrol, jeder von senfgelben Flanschen mit braunschwarzen Eckstücken gerahmt und von einer cremefarbenen Kreuzkantung überzogen; darauf ein gebranntoranges Trapez und ein gebranntoranger Viertelring mit petrolfarbenen Wänden und dunklem Schlund, gestreift von hellen Leitblechkanten; darunter braunschwarze Abhängungen mit dünnen stehenden Stangen auf einer Palette in Senfgelb und Gebranntorange."),
        ("Envelope 1.50 x 1.545 x 0.88 m. The sheet is drawn 8 mm thick, inwards, with a 4 mm dark lining on flanks and ceiling, while the floor keeps the ink of the sheet; flanges 30 x 9 mm with corner pieces of 80 mm legs, 14 mm deep; the rods taper from 13 to 10 mm; the vane edges are 18 mm bars; folds are 11 to 14 mm wide.", "Hüllmass 1,50 x 1,545 x 0,88 m. Das Blech ist 8 mm stark gezeichnet, nach innen, mit 4 mm dunkler Innenhaut an Flanken und Decke, während der Boden die Farbe des Blechs behält; Flansche 30 x 9 mm mit Eckstücken von 80 mm Schenkellänge, 14 mm tief; die Stangen verjüngen sich von 13 auf 10 mm; die Leitblechkanten sind 18-mm-Stäbe; die Kantungen sind 11 bis 14 mm breit."),
        ("The middle section wears burnt orange so that the stack counts to three at a glance; it is no rust. Traces of use: the middle vane buckles 57 mm out of line and is cream, a teal patch of 300 x 200 mm with six cream rivets on section 2, seven dark sealant remnants of 12 mm on the front frames, a peeling mustard label and one dust streak on section 1, burnt-orange cut rod ends, a splintered corner of the left deck board.", "Das mittlere Stück trägt Gebranntorange, damit der Stapel auf einen Blick bis drei zählt; es ist kein Rost. Gebrauchsspuren: das mittlere Leitblech beult 57 mm aus der Flucht und ist cremefarben, ein petrolfarbener Flicken von 300 x 200 mm mit sechs cremefarbenen Nieten auf Stück 2, sieben dunkle Dichtmassenreste von 12 mm auf den vorderen Rahmen, ein sich lösendes senfgelbes Etikett und ein Staubstreifen auf Stück 1, gebranntorange Schnittenden der Stangen, eine gesplitterte Ecke des linken Deckbretts."),
        ("Bolt holes of the corner pieces, lock seams, slots of the channel rails, threads, the folds on the bend and on the reducer walls, wood grain and nails.", "Schraubenlöcher der Eckstücke, Falze, Langlöcher der Schienen, Gewinde, die Kantungen auf dem Bogen und den Übergangswänden, Holzmaserung und Nägel."))
    modelled = decisions(
        ("The same cut-out in the round: 137 unlit solids on the eight carrying bones, so every section, fitting and hanger leaves the stack as a whole.", "Derselbe Scherenschnitt als Körper: 137 unbeleuchtete Volumen an den acht tragenden Knochen, sodass jedes Kanalstück, Formstück und jede Abhängung als Ganzes aus dem Stapel geht."),
        ("Shell and flange frame are extruded rings with a true opening, the lining is a hood open below, so daylight falls through all three ducts; bend and reducer are plates and curved or slanted walls with a dark inner skin; rods and vane edges are round lofts.", "Hülle und Flanschrahmen sind extrudierte Ringe mit echter Öffnung, die Innenhaut ist eine unten offene Haube, sodass Tageslicht durch alle drei Kanäle fällt; Bogen und Übergang sind Platten und gebogene oder schräge Wände mit dunkler Innenhaut; Stangen und Leitblechkanten sind runde Lofts."),
        ("The walls of the fittings wear teal under burnt-orange cheeks, because nothing else parts the faces without light; folds, patch, label and sealant are 2 to 6 mm parts on the surface they mark.", "Die Wände der Formstücke tragen Petrol unter gebranntorangen Wangen, weil ohne Licht sonst nichts die Flächen trennt; Kantungen, Flicken, Etikett und Dichtmasse sind 2 bis 6 mm starke Teile auf der Fläche, die sie zeichnen."),
        ("Everything the drawing of this scale omits.", "Alles, was die Zeichnung dieses Massstabs weglässt."))
    f.write(drawn, modelled, NOTES)


def s100():
    f = Sheet(SLUG, FOLDER, 100, pen=.13)
    f.box("deck-right", PA, .15, 1.35, .114, .144, -.4, -.24, MU, WOOD)
    f.box("deck-mid", PA, .15, 1.35, .114, .144, -.14, .14, MU, WOOD)
    f.lid("deck-left", PA, [(.15, .24), (1.35, .24), (1.35, .29), (1.27, .34), (1.29, .4), (.15, .4)], .114, .144, MU, WOOD)
    for i, x in enumerate([.15, .675, 1.2]):
        f.box(f"cross-{i}", PA, x, x + .15, .084, .114, -.4, .4, OR, WOOD, order(-.4, x + .149, .114))
    for tag, a, b in [("right", -.4, -.3), ("mid", -.07, .07), ("left", .3, .4)]:
        f.slab(f"runner-{tag}", PA, [(.15, 0), (1.35, 0), (1.35, .084), (1.2, .084), (1.2, .03), (.825, .03), (.825, .084), (.675, .084), (.675, .03), (.3, .03), (.3, .084), (.15, .084)], a, b, MU, WOOD, order(a, 1.35, .084))
    for bone, x in [(TA, .4), (TB, 1.1)]:
        f.box(f"{bone}-rail", bone, x - .021, x + .021, .144, .165, -.4, .4, BB, ZINC, order(-.4, x + .02, .165))
        for tag, w in [("right", -.362), ("left", .362)]:
            f.path(f"{bone}-rod-{tag}", bone, [(x, .15, w, .011), (x, .615, w, .01)], BB, ZINC, order(w - .011, x + .011, .615))
            f.box(f"{bone}-nut-{tag}", bone, x - .02, x + .02, .165, .195, w - .02, w + .02, MU, ZINC, order(w - .022, x + .02, .195))
    for bone, y, ink in [(D1, .165, TE), (D2, .525, OR), (D3, .885, TE)]:
        f.face(f"{bone}-shell", bone, quad(-.3, y, .3, y + .3), .004, 1.496, ink, SHEET, hole=quad(-.28, y + .02, .28, y + .28))
        f.face(f"{bone}-lining", bone, hood(.28, y + .02, y + .28, .008), .004, 1.496, BB, SHEET)
        f.slab(f"{bone}-crease-right", bone, crease(.024, y, 1.476, y + .3, .021), -.304, -.3, CR, SHEET, order(-.304, 1.47, y + .3))
        f.slab(f"{bone}-crease-left", bone, crease(.024, y, 1.476, y + .3, .021), .3, .304, CR, SHEET, order(.3, 1.47, y + .3))
        f.lid(f"{bone}-crease-top", bone, crease(.024, -.3, 1.476, .3, .023), y + .3, y + .304, CR, SHEET, order(-.299, 1.47, y + .304))
        f.face(f"{bone}-flange-rear", bone, quad(-.33, y - .03, .33, y + .33), 0, .024, MU, SHEET, hole=quad(-.3, y, .3, y + .3))
        f.face(f"{bone}-flange-front", bone, quad(-.33, y - .03, .33, y + .33), 1.476, 1.496, MU, SHEET, hole=quad(-.3, y, .3, y + .3))
        for tag, w, h, sw, sh in [("low-right", -.33, y - .03, 1, 1), ("low-left", .33, y - .03, -1, 1), ("high-right", -.33, y + .33, 1, -1), ("high-left", .33, y + .33, -1, -1)]:
            f.face(f"{bone}-corner-{tag}", bone, corner(w, h, sw, sh, .1, .03), 1.472, 1.5, BB, SHEET, order(-.331, 1.501, h))
    f.box("patch", D2, .84, 1.16, .565, .785, -.308, -.3, TE, SHEET)
    f.box("label", D1, .19, .35, .335, .435, -.308, -.304, MU, SHEET)
    f.lid("reducer-bottom", RE, [(.06, -.3), (.56, -.2), (.56, .2), (.06, .3)], 1.215, 1.235, OR, SHEET)
    f.lid("reducer-top", RE, [(.06, -.3), (.56, -.2), (.56, .2), (.06, .3)], 1.495, 1.515, OR, SHEET)
    for tag, s in [("right", -1), ("left", 1)]:
        f.lid(f"reducer-wall-{tag}", RE, [(.06, s * .3), (.56, s * .2), (.56, s * .18), (.06, s * .28)], 1.235, 1.495, TE, SHEET, order(s * .3, .56, 1.495))
        f.lid(f"reducer-lining-{tag}", RE, [(.064, s * .28), (.556, s * .18), (.556, s * .172), (.064, s * .272)], 1.235, 1.495, BB, SHEET, order(s * .28 + .01, .55, 1.494))
        f.lid(f"reducer-crease-{tag}", RE, [(.084, s * .285), (.084, s * .257), (.536, -s * .19), (.536, -s * .163)], 1.515, 1.519, CR, SHEET, order(-.28, .53, 1.519))
    f.face("reducer-flange-large", RE, quad(-.33, 1.185, .33, 1.545), .06, .084, MU, SHEET, hole=quad(-.3, 1.215, .3, 1.515))
    f.face("reducer-flange-small", RE, quad(-.23, 1.185, .23, 1.545), .536, .56, MU, SHEET, hole=quad(-.2, 1.215, .2, 1.515))
    f.lid("bend-bottom", BE, elbow(.7, .1, 1.466, -.296, 10), 1.215, 1.235, OR, SHEET, (2.25, 1.45, 1.235))
    f.lid("bend-top", BE, elbow(.7, .1, 1.466, -.296, 10), 1.495, 1.515, OR, SHEET, (2.25, 1.45, 1.515))
    f.lid("bend-ceiling", BE, elbow(.68, .12, 1.466, -.296, 10), 1.487, 1.495, BB, SHEET, (2.249, 1.449, 1.494))
    f.lid("bend-wall-outer", BE, elbow(.7, .68, 1.466, -.296, 10), 1.235, 1.495, TE, SHEET, (2.19, 1.4, 1.49))
    f.lid("bend-lining-outer", BE, elbow(.68, .672, 1.466, -.296, 10), 1.235, 1.495, BB, SHEET, (2.2, 1.41, 1.49))
    f.lid("bend-wall-inner", BE, elbow(.12, .1, 1.466, -.296, 6), 1.235, 1.495, TE, SHEET, (2.24, 1.44, 1.49))
    for i, r, x, w, ink in [(1, .23, 1.19, -.02, MU), (2, .37, 1.05, None, CR), (3, .52, .9, .27, MU)]:
        f.lid(f"vane-{i}", BE, arc(1.42, -.25, r + .01, r + .01, 92, 178, 7) + arc(1.42, -.25, r - .01, r - .01, 178, 92, 7), 1.243, 1.487, BB, SHEET, (2.21, 1.415, 1.48))
        f.path(f"vane-{i}-edge-side", BE, [(x, 1.243, -.25, .014), (x, 1.487, -.25, .014)], ink, SHEET, (2.22, x, 1.48))
        f.path(f"vane-{i}-edge-front", BE, [(1.42, 1.243, w, .014), (1.42, 1.487, w, .014)] if w is not None else [(1.42, 1.243, .11, .014), (1.42, 1.365, .178, .014), (1.42, 1.487, .125, .014)], ink, SHEET, (2.215, 1.43, 1.48))
    f.face("bend-flange-front", BE, quad(-.18, 1.185, .48, 1.545), 1.446, 1.466, MU, SHEET, (2.26, 1.47, 1.545), hole=quad(-.15, 1.215, .45, 1.515))
    f.side("bend-flange-side", BE, quad(.69, 1.185, 1.35, 1.545), quad(.72, 1.215, 1.32, 1.515), -.296, -.276, MU, SHEET, (2.3, 1.35, 1.545))
    for tag, h, sh in [("low", 1.185, 1), ("high", 1.545, -1)]:
        for end, w, sw in [("right", -.18, 1), ("left", .48, -1)]:
            f.face(f"bend-corner-front-{tag}-{end}", BE, corner(w, h, sw, sh, .1, .03), 1.442, 1.47, BB, SHEET, (2.27, 1.475, 1.546))
        for end, x, sx in [("rear", .69, 1), ("ahead", 1.35, -1)]:
            f.slab(f"bend-corner-side-{tag}-{end}", BE, corner(x, h, sx, sh, .1, .03), -.3, -.272, BB, SHEET, (2.31, 1.351, 1.546))
    drawn = decisions(
        ("Poster cut: three crossed panels in teal, burnt orange and teal between mustard frames with dark corners, burnt-orange trapezoid and quarter ring on top, vane edges bright in the dark throat, brown-black hangers with standing rods, a pallet of mustard planks and runners on burnt-orange cross boards.", "Plakatschnitt: drei gekreuzte Flächen in Petrol, Gebranntorange und Petrol zwischen senfgelben Rahmen mit dunklen Ecken, darauf gebranntoranges Trapez und Viertelring, helle Leitblechkanten im dunklen Schlund, braunschwarze Abhängungen mit stehenden Stangen, eine Palette aus senfgelben Bohlen und Kufen auf gebranntorangen Querbrettern."),
        ("Envelope 1.50 x 1.545 x 0.88 m. Walls thickened to 20 mm, inwards, with an 8 mm dark lining; front flanges 30 x 20 mm, rear flanges 30 x 24 mm, corner pieces with 100 mm legs; rods thickened to 22 mm at the rail and 20 mm at the cut; vane edges 28 mm; folds 21 to 28 mm.", "Hüllmass 1,50 x 1,545 x 0,88 m. Wände auf 20 mm verstärkt, nach innen, mit 8 mm dunkler Innenhaut; vordere Flansche 30 x 20 mm, hintere Flansche 30 x 24 mm, Eckstücke mit 100 mm Schenkellänge; Stangen auf 22 mm an der Schiene und 20 mm am Schnitt verstärkt; Leitblechkanten 28 mm; Kantungen 21 bis 28 mm."),
        ("Against 1:50: five deck boards become three planks, blocks and skids merge into three runners cut out for the forks; the channel rails are closed bars, the nuts square blocks of 40 mm; corner pieces stay only on the front frames and on the bend; the patch is enlarged to 320 x 220 mm, the label to 160 x 100 mm, the buckle of the cream vane to 68 mm.", "Gegenüber 1:50: aus fünf Deckbrettern werden drei Bohlen, Klötze und Kufen verschmelzen zu drei für die Gabeln ausgeschnittenen Kufen; die Schienen sind geschlossene Stäbe, die Muttern quadratische Klötze von 40 mm; Eckstücke bleiben nur an den vorderen Rahmen und am Bogen; der Flicken ist auf 320 x 220 mm vergrössert, das Etikett auf 160 x 100 mm, die Beule des cremefarbenen Leitblechs auf 68 mm."),
        ("Sealant remnants, rivets, the dust streak, the cut rod ends as a separate ink, the cream splinters, the rear corner pieces.", "Dichtmassenreste, Nieten, der Staubstreifen, die Schnittenden der Stangen als eigene Farbe, die cremefarbenen Splitter, die hinteren Eckstücke."))
    modelled = decisions(
        ("The poster cut in the round: 89 unlit solids, every section, fitting and hanger on its own bone.", "Der Plakatschnitt als Körper: 89 unbeleuchtete Volumen, jedes Kanalstück, Formstück und jede Abhängung am eigenen Knochen."),
        ("Ducts are extruded rings, open from end to end; the bend is two 20 mm cheeks, two curved walls, three curved vanes and a dark skin; the runners are castellated plates with open fork pockets.", "Die Kanäle sind extrudierte Ringe, von Ende zu Ende offen; der Bogen besteht aus zwei 20-mm-Wangen, zwei gebogenen Wänden, drei gebogenen Leitblechen und dunkler Innenhaut; die Kufen sind gezinnte Platten mit offenen Gabeltaschen."),
        ("Folds are 4 mm parts on their panel, patch 8 mm, label 4 mm; the reducer shows its dark skin on the two walls only.", "Kantungen sind 4 mm starke Teile auf ihrer Fläche, Flicken 8 mm, Etikett 4 mm; der Übergang zeigt die dunkle Innenhaut nur an den zwei Wänden."),
        ("Everything the drawing of this scale omits.", "Alles, was die Zeichnung dieses Massstabs weglässt."))
    f.write(drawn, modelled)


def s200():
    f = Sheet(SLUG, FOLDER, 200, pen=.1)
    f.box("deck", PA, .15, 1.35, .094, .144, -.4, .4, MU, WOOD)
    for tag, a, b in [("right", -.4, -.29), ("mid", -.08, .08), ("left", .29, .4)]:
        f.slab(f"runner-{tag}", PA, [(.15, 0), (.31, 0), (.31, .056), (.67, .056), (.67, 0), (.83, 0), (.83, .056), (1.19, .056), (1.19, 0), (1.35, 0), (1.35, .094), (.15, .094)], a, b, OR, WOOD, order(a, 1.35, .094))
    for bone, x in [(TA, .4), (TB, 1.1)]:
        f.box(f"{bone}-rail", bone, x - .025, x + .025, .13, .165, -.4, .4, BB, ZINC, order(-.402, x + .025, .165))
        for tag, w in [("right", -.366), ("left", .366)]:
            f.path(f"{bone}-rod-{tag}", bone, [(x, .15, w, .02), (x, .615, w, .018)], BB, ZINC, order(w - .02, x + .02, .615))
    for bone, y, ink in [(D1, .165, TE), (D2, .525, OR), (D3, .885, TE)]:
        f.face(f"{bone}-shell", bone, quad(-.3, y, .3, y + .3), .036, 1.464, ink, SHEET, hole=quad(-.276, y + .024, .276, y + .276))
        f.face(f"{bone}-lining", bone, hood(.276, y + .024, y + .276, .014), .036, 1.464, BB, SHEET)
        f.slab(f"{bone}-crease-right", bone, crease(.036, y, 1.464, y + .3, .037), -.308, -.3, CR, SHEET, order(-.308, 1.46, y + .3))
        f.slab(f"{bone}-crease-left", bone, crease(.036, y, 1.464, y + .3, .037), .3, .308, CR, SHEET, order(.3, 1.46, y + .3))
        f.face(f"{bone}-flange-rear", bone, quad(-.33, y - .03, .33, y + .33), 0, .05, MU, SHEET, hole=quad(-.265, y + .035, .265, y + .265))
        f.face(f"{bone}-flange-front", bone, quad(-.33, y - .03, .33, y + .33), 1.45, 1.5, MU, SHEET, hole=quad(-.265, y + .035, .265, y + .265))
    f.box("patch", D2, .83, 1.17, .56, .79, -.314, -.3, TE, SHEET)
    f.lid("reducer-bottom", RE, [(.06, -.3), (.56, -.2), (.56, .2), (.06, .3)], 1.215, 1.25, OR, SHEET)
    f.lid("reducer-top", RE, [(.06, -.3), (.56, -.2), (.56, .2), (.06, .3)], 1.48, 1.515, OR, SHEET)
    f.lid("reducer-wall-right", RE, [(.06, -.3), (.56, -.2), (.56, -.164), (.06, -.264)], 1.25, 1.48, TE, SHEET, order(-.3, .56, 1.48))
    f.lid("reducer-wall-left", RE, [(.06, .264), (.56, .164), (.56, .2), (.06, .3)], 1.25, 1.48, TE, SHEET, order(.164, .56, 1.48))
    f.face("reducer-flange-large", RE, quad(-.33, 1.185, .33, 1.545), .06, .11, MU, SHEET, hole=quad(-.265, 1.25, .265, 1.48))
    f.face("reducer-flange-small", RE, quad(-.23, 1.185, .23, 1.545), .51, .56, MU, SHEET, hole=quad(-.165, 1.25, .165, 1.48))
    f.lid("bend-bottom", BE, elbow(.7, .1, 1.434, -.264, 7), 1.215, 1.237, OR, SHEET, (2.25, 1.44, 1.237))
    f.lid("bend-top", BE, elbow(.7, .1, 1.434, -.264, 7), 1.493, 1.515, OR, SHEET, (2.25, 1.44, 1.515))
    f.lid("bend-ceiling", BE, elbow(.676, .124, 1.434, -.264, 7), 1.479, 1.493, BB, SHEET, (2.249, 1.439, 1.492))
    f.lid("bend-wall-outer", BE, elbow(.7, .676, 1.434, -.264, 7), 1.237, 1.493, TE, SHEET, (2.19, 1.4, 1.49))
    f.lid("bend-lining-outer", BE, elbow(.676, .662, 1.434, -.264, 7), 1.237, 1.493, BB, SHEET, (2.2, 1.41, 1.49))
    f.lid("bend-wall-inner", BE, elbow(.136, .1, 1.434, -.264, 4), 1.237, 1.493, TE, SHEET, (2.22, 1.43, 1.49))
    f.path("vane-2-edge-side", BE, [(1.1, 1.251, -.24, .02), (1.1, 1.479, -.24, .02)], CR, SHEET, (2.23, 1.1, 1.48))
    f.path("vane-3-edge-side", BE, [(.92, 1.251, -.24, .02), (.92, 1.479, -.24, .02)], MU, SHEET, (2.23, .92, 1.48))
    f.path("vane-2-edge-front", BE, [(1.41, 1.251, .06, .02), (1.41, 1.365, .13, .02), (1.41, 1.479, .07, .02)], CR, SHEET, (2.21, 1.435, 1.48))
    f.path("vane-3-edge-front", BE, [(1.41, 1.251, .26, .02), (1.41, 1.479, .26, .02)], MU, SHEET, (2.21, 1.435, 1.48))
    f.face("bend-flange-front", BE, quad(-.18, 1.185, .48, 1.545), 1.42, 1.47, MU, SHEET, (2.26, 1.47, 1.545), hole=quad(-.115, 1.25, .415, 1.48))
    f.side("bend-flange-side", BE, quad(.69, 1.185, 1.35, 1.545), quad(.755, 1.25, 1.285, 1.48), -.3, -.25, MU, SHEET, (2.3, 1.45, 1.545))
    drawn = decisions(
        ("Stencil: three crossed blocks, teal, burnt orange, teal, held by bold mustard frames; a trapezoid and a quarter ring in burnt orange above; two dark hangers with standing rods; a mustard deck on burnt-orange runners.", "Schablone: drei gekreuzte Blöcke, Petrol, Gebranntorange, Petrol, von kräftigen senfgelben Rahmen gehalten; darüber ein Trapez und ein Viertelring in Gebranntorange; zwei dunkle Abhängungen mit stehenden Stangen; ein senfgelbes Deck auf gebranntorangen Kufen."),
        ("Envelope 1.50 x 1.545 x 0.88 m. Flange frames widened to 65 mm bars, 50 mm deep, 35 mm of it inwards over the sheet, so the opening is 530 x 230 mm; wall 24 mm plus 14 mm dark lining; rods thickened to 40 mm at the rail and 36 mm at the cut, moved 6 mm outwards; rails 50 x 35 mm, sunk 14 mm into the deck; folds 37 mm.", "Hüllmass 1,50 x 1,545 x 0,88 m. Flanschrahmen auf 65-mm-Stäbe verbreitert, 50 mm tief, davon 35 mm nach innen über das Blech, sodass die Öffnung 530 x 230 mm misst; Wand 24 mm plus 14 mm dunkle Innenhaut; Stangen auf 40 mm an der Schiene und 36 mm am Schnitt verstärkt, 6 mm nach aussen gerückt; Schienen 50 x 35 mm, 14 mm in das Deck gesenkt; Kantungen 37 mm."),
        ("Against 1:100: the deck is one slab of 50 mm, cross boards merge into the runners; the vanes are counted down from three to two and stand only as bright edges of 40 mm, the cream one still buckled by 70 mm; the patch grows to 340 x 230 mm; folds stay on the side panels only.", "Gegenüber 1:100: das Deck ist eine Platte von 50 mm, die Querbretter gehen in den Kufen auf; die Leitbleche sind von drei auf zwei reduziert und stehen nur als helle Kanten von 40 mm, die cremefarbene noch um 70 mm ausgebeult; der Flicken wächst auf 340 x 230 mm; Kantungen bleiben nur auf den Seitenflächen."),
        ("Corner pieces, nuts, label, the broken board corner, folds on the tops, the dark skin of the reducer.", "Eckstücke, Muttern, Etikett, die abgebrochene Brettecke, Kantungen auf den Oberseiten, die dunkle Innenhaut des Übergangs."))
    modelled = decisions(
        ("The stencil in the round: 47 unlit solids, ducts, bend and reducer still open.", "Die Schablone als Körper: 47 unbeleuchtete Volumen, Kanäle, Bogen und Übergang weiterhin offen."),
        ("Six deep flange rings carry the three tubes; the bend is a quarter ring of two cheeks, two walls on seven and four facets and a dark skin; three runners with cut-out fork pockets.", "Sechs tiefe Flanschringe tragen die drei Rohre; der Bogen ist ein Viertelring aus zwei Wangen, zwei Wänden mit sieben und vier Facetten und dunkler Innenhaut; drei Kufen mit ausgeschnittenen Gabeltaschen."),
        ("The vane edges are free-standing bars between the burnt-orange floor and the dark ceiling of the bend; folds are 8 mm, the patch 14 mm proud of the sheet.", "Die Leitblechkanten sind freie Stäbe zwischen gebranntorangem Boden und dunkler Decke des Bogens; Kantungen stehen 8 mm, der Flicken 14 mm vor dem Blech."),
        ("Everything the drawing of this scale omits.", "Alles, was die Zeichnung dieses Massstabs weglässt."))
    f.write(drawn, modelled)


def s500():
    f = Sheet(SLUG, FOLDER, 500, pen=.1)
    f.slab("pallet", PA, [(.15, 0), (.36, 0), (.36, .064), (.65, .064), (.65, 0), (.85, 0), (.85, .064), (1.14, .064), (1.14, 0), (1.35, 0), (1.35, .144), (.15, .144)], -.4, .4, OR, WOOD, order(-.4, 1.35, .144))
    for bone, x in [(TA, .4), (TB, 1.1)]:
        f.box(f"{bone}-rail", bone, x - .04, x + .04, .085, .165, -.4, .4, BB, ZINC, order(-.402, x + .04, .165))
        for tag, a, b in [("right", -.4, -.332), ("left", .332, .4)]:
            f.box(f"{bone}-rod-{tag}", bone, x - .04, x + .04, .165, .615, a, b, BB, ZINC, order(a - .001, x + .04, .615))
    for bone, y0, y1, ink in [(D1, .144, .495, TE), (D2, .495, .855, OR), (D3, .855, 1.185, TE)]:
        f.face(f"{bone}-shell", bone, quad(-.33, y0, .33, y1), .08, 1.42, ink, SHEET, hole=quad(-.28, y0 + .05, .28, y1 - .05))
        f.face(f"{bone}-lining", bone, hood(.28, y0 + .05, y1 - .05, .03), .08, 1.42, BB, SHEET)
        f.face(f"{bone}-flange-rear", bone, quad(-.33, y0, .33, y1), 0, .08, MU, SHEET, hole=quad(-.25, y0 + .08, .25, y1 - .08))
        f.face(f"{bone}-flange-front", bone, quad(-.33, y0, .33, y1), 1.42, 1.5, MU, SHEET, hole=quad(-.25, y0 + .08, .25, y1 - .08))
    f.lid("reducer-body", RE, [(.14, -.314), (.56, -.23), (.56, .23), (.14, .314)], 1.185, 1.445, TE, SHEET)
    f.lid("reducer-top", RE, [(.14, -.314), (.56, -.23), (.56, .23), (.14, .314)], 1.445, 1.545, OR, SHEET)
    f.face("reducer-flange", RE, quad(-.33, 1.185, .33, 1.545), .06, .14, MU, SHEET, hole=quad(-.25, 1.265, .25, 1.465))
    f.face("reducer-throat", RE, quad(-.25, 1.265, .25, 1.465), .1, .16, BB, SHEET, (1.9, .15, 1.4))
    f.lid("bend-body", BE, elbow(.73, .07, 1.43, -.26, 5), 1.185, 1.445, TE, SHEET, (2.2, 1.42, 1.445))
    f.lid("bend-top", BE, elbow(.73, .07, 1.43, -.26, 5), 1.445, 1.545, OR, SHEET, (2.21, 1.421, 1.545))
    f.face("bend-throat-front", BE, quad(-.1, 1.265, .4, 1.465), 1.4, 1.46, BB, SHEET, (2.22, 1.44, 1.4))
    f.box("bend-throat-side", BE, .77, 1.27, 1.265, 1.465, -.29, -.23, BB, SHEET, (2.29, 1.43, 1.4))
    f.face("bend-flange-front", BE, quad(-.18, 1.185, .48, 1.545), 1.42, 1.5, MU, SHEET, (2.25, 1.5, 1.546), hole=quad(-.1, 1.265, .4, 1.465))
    f.side("bend-flange-side", BE, quad(.69, 1.185, 1.35, 1.545), quad(.77, 1.265, 1.27, 1.465), -.33, -.25, MU, SHEET, (2.33, 1.45, 1.546))
    drawn = decisions(
        ("Pictogram: three bars, teal, burnt orange, teal, capped by mustard frames, on top a trapezoid and a quarter ring with a dark mouth, four dark rods standing at the sides, a burnt-orange pallet with two fork openings.", "Piktogramm: drei Balken, Petrol, Gebranntorange, Petrol, von senfgelben Rahmen gefasst, darauf ein Trapez und ein Viertelring mit dunklem Mund, vier dunkle Stangen an den Seiten, eine gebranntorange Palette mit zwei Gabelöffnungen."),
        ("Envelope 1.50 x 1.545 x 0.88 m. Ducts, bend and reducer fill their flange outline and touch each other; flange frames are 80 mm bars, 80 mm deep; rails are 80 x 80 mm, sunk 59 mm into the pallet and 21 mm into the lowest duct; rods are 80 x 68 mm, the free room between duct and pallet edge.", "Hüllmass 1,50 x 1,545 x 0,88 m. Kanäle, Bogen und Übergang füllen ihren Flanschumriss und berühren sich; die Flanschrahmen sind 80-mm-Stäbe, 80 mm tief; die Schienen sind 80 x 80 mm, 59 mm in die Palette und 21 mm in den untersten Kanal gesenkt; die Stangen messen 80 x 68 mm, der freie Raum zwischen Kanal und Palettenkante."),
        ("Against 1:200: the pallet is one block with fork openings of 290 x 64 mm; bend and reducer are solid bodies whose dark mouths lie 40 mm behind their frames; the small frame of the reducer merges into its body.", "Gegenüber 1:200: die Palette ist ein Block mit Gabelöffnungen von 290 x 64 mm; Bogen und Übergang sind volle Körper, deren dunkle Münder 40 mm hinter ihren Rahmen liegen; der kleine Rahmen des Übergangs geht in seinem Körper auf."),
        ("Folds, vanes, patch and every other trace of use.", "Kantungen, Leitbleche, Flicken und alle übrigen Gebrauchsspuren."))
    modelled = decisions(
        ("The pictogram in the round: 29 unlit solids; every bone that moves alone keeps its own figure.", "Das Piktogramm als Körper: 29 unbeleuchtete Volumen; jeder allein bewegte Knochen behält seine eigene Figur."),
        ("The three ducts stay open tubes with an opening of 500 x 170 to 200 mm; bend and reducer are extruded plan outlines, a teal body under a burnt-orange top of 100 mm.", "Die drei Kanäle bleiben offene Rohre mit einer Öffnung von 500 x 170 bis 200 mm; Bogen und Übergang sind extrudierte Grundrisse, ein petrolfarbener Körper unter einer gebranntorangen Decke von 100 mm."),
        ("The curve of the bend has five facets, its mouths are dark blocks behind the frames; pallet boards are one solid.", "Der Bogen hat fünf Facetten, seine Münder sind dunkle Klötze hinter den Rahmen; die Palettenbretter sind ein Volumen."),
        ("Everything the drawing of this scale omits.", "Alles, was die Zeichnung dieses Massstabs weglässt."))
    f.write(drawn, modelled)


s50()
s100()
s200()
s500()
