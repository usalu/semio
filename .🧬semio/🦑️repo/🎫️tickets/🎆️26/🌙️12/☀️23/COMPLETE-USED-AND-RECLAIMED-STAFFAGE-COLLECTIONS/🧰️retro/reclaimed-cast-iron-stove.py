"""🔥️ Retro: reclaimed cylindrical cast-iron room stove strapped upright on its hearth plate and pallet with its flue elbow beside it, every scale drawn for itself.

@see ../style-notes-retro.md
@see ../reports/reclaimed-cast-iron-stove.md
"""
import math
import sys
from pathlib import Path
K = Path(__file__).resolve().parents[1]
T2 = next(K.parents[2].glob("*11/*30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES"))
sys.path.insert(0, str(next(T2.glob("*retro/retro_c_kit.py")).parent))
import retro_c_kit as kit, own
from retro_c_kit import Fig, arc, blob, decisions, turn
kit.STUDY = next(K.glob("*generated")) / "retro" / "study"
kit.CREATED = "2026-12-24"

SLUG, FOLDER = "reclaimed-cast-iron-stove", "🧱️components/reclaimed-cast-iron-stove"
PAL, STO, HEA, ELB = "pallet", "stove", "hearth-plate", "elbow"
RUST, BLACKED, SOOT, CEMENT, BLUED, SHEET, BOLT, ZINC, WOOD, FRESH, WEB = "cast-iron-rusted", "cast-iron-blacked", "cast-iron-sooted", "furnace-cement", "sheet-steel-blued", "sheet-steel-plate", "steel-bolt", "steel-zinc", "spruce-weathered", "spruce-new", "polyester-webbing"
OR, MU, TE, BB, CR = "burnt-orange-flat", "mustard-flat", "teal-flat", "brown-black", "cream"
X, Y, Z = (1, 0, 0), (0, 1, 0), (0, 0, 1)
SIDES = (("l", .13), ("r", -.13))
ENDS = (("front", 1), ("back", -1))
FEET = (("front-left", 1, 1), ("front-right", 1, -1), ("back-left", -1, 1), ("back-right", -1, -1))
NOTES = {"en": "Retro rendition drawn by hand for each scale on the rig of the reclaimed cast-iron stove: a rust-orange column of turned drums, tapered and flared at the cornice, between brown-black skirt, belts, top plate, doors and splayed feet, a cream replacement bolt on the fire door, a flue elbow whose gores run through the temper colours from mustard over orange to teal, a cream hearth plate with an orange scorch, and the tent of two mustard straps over a pallet of mustard and orange boards with one cream replacement.", "de": "Retro-Fassung, für jeden Massstab von Hand gezeichnet auf dem Gerüst des gebrauchten Gusseisenofens: eine rostorange Säule aus gedrehten Trommeln, verjüngt und am Gesims ausgestellt, zwischen braunschwarzer Schürze, Gurtringen, Deckplatte, Türen und gespreizten Füssen, eine cremefarbene Ersatzschraube an der Feuertür, ein Rohrbogen, dessen Segmente durch die Anlassfarben von Senfgelb über Orange zu Petrol laufen, eine cremefarbene Bodenplatte mit oranger Brandspur und das Zelt aus zwei senfgelben Gurten über einer Palette aus senfgelben und orangen Brettern mit einem cremefarbenen Ersatzbrett."}


def order(near, ahead, top):
    """🧭️ Paint order of a part from its near lateral face (the elevation is seen from -z), its forward and its upper face."""
    return (2 - near, ahead, top)


def drum(f, id, levels, ink, material, xc=0.0, zc=0.0, bone=STO, **kw):
    """🏺️ A standing turned part through hand-set stations (height, radius) about its own upright axis."""
    r = max(s[1] for s in levels)
    f.stack(id, bone, [(y, xc, s, s, 2) for y, s in levels], ink, material, order(zc - r, xc + r, max(s[0] for s in levels)), zc=zc, **kw)


def paw(f, name, sx, sz, levels):
    """🐾️ One foot through stations (height, centre out from the axis, radius), splayed ahead."""
    reach = max(x + r for _, x, r in levels)
    f.stack(f"foot-{name}", STO, [(y, sx * x, r, r, 2) for y, x, r in levels], BB, RUST, order(sz * .115 - .03, sx * .115 + .03, max(s[0] for s in levels)), zc=sz * .115)


def plank(f, id, bone, outline, z0, z1, ink, material, thin=False, near=None, **kw):
    """🪵️ A plate with a hand-set side outline (ahead, up) between two lateral positions."""
    f.slab(id, bone, outline, z0, z1, ink, material, order(min(z0, z1) if near is None else near, max(p[0] for p in outline), max(p[1] for p in outline)), **kw)
    if thin:
        f.body[-1]["slender"] = True


def shield(f, id, r0, r1, a0, a1, low, high, ink, material, n=10, xc=0.0, ahead=None, **kw):
    """🚪️ A curved casting: the ring sector between two radii and two angles from the forward axis, over a height range in world metres."""
    out = [(xc + x, z) for x, z in arc(0, 0, r1, r1, a0, a1, n)] + [(xc + x, z) for x, z in reversed(arc(0, 0, r0, r0, a0, a1, n))]
    f.board(id, STO, out, low - .146, high - .146, ink, material, order(min(p[1] for p in out), ahead or max(p[0] for p in out), high), **kw)


def tag(f, id, x, y, z, radii, over=.198):
    """🩹️ A flat bead turned to lie on the round shell it touches; `over` ranks it between that shell and the belt above."""
    f.orb(id, STO, (x, y, z), radii, BB, BLACKED, order(-over if z < -.1 else z, over if x > .1 else x, y + radii[1]), rotation=turn("y", math.degrees(math.atan2(x, z))), role="detail")


def strap(f, side, zc, end, sg, half, thick, near, top=None):
    """🎗️ One leg of a strap on its bones: the short end on the deck, the long run to the edge of the top plate, the half band over the plate; it thickens inwards only."""
    dx, dy = -.36717, .93016
    a, d, b = (.6, .144), (.54788, .27604), (.165, 1.246)
    inner = lambda p, t: (p[0] - dy * t, p[1] + dx * t)
    face = lambda points: [(sg * x, y) for x, y in points]
    z0, z1 = zc - half, zc + half
    bone = f"strap-{side}-{end}"
    plank(f, f"{bone}-end", bone, face([a, d, inner(d, thick), (a[0] - thick / dy, a[1])]), z0, z1, MU, WEB, thin=True, near=near)
    plank(f, f"{bone}-leg", f"{bone}-run", face([(d[0] + .0019, d[1] + .0008), (b[0] + .0022, b[1]), (b[0] - thick / dy, b[1]), inner(d, thick)]), z0, z1, MU, WEB, thin=True, near=near)
    if top:
        plank(f, f"{bone}-top", f"{bone}-top", face([(.165, 1.246 - top), (.165, 1.248), (0, 1.248), (0, 1.246 - top)]), z0, z1, MU, WEB, thin=True, near=near)


def pipe(f, id, stations, ink, bone=ELB, **kw):
    """↪️ A gore of the flue elbow between mitre planes: stations (ahead, up, half extent in the plane, angle of the plane in degrees), 62 mm radius across."""
    sections = [f.section(bone, (x, y, 0), r, .062, 2, (math.cos(math.radians(a)), math.sin(math.radians(a)), 0), Z) for x, y, r, a in stations]
    f._loft(id, bone, sections, ink, BLUED, order(-.062, max(s[0] for s in stations) + .062, max(s[1] for s in stations) + .062), "body", kw.pop("views", kit.VIEWS), kw.pop("d3", True), kw)


def mouth(f, r_in, depth):
    """🕳️ The open end of the elbow towards the stove: a hollow tube with a dark floor inside, body only."""
    ring = [(-.22, r_in), (-.22, .062), (-.16, .062), (-.16, r_in), (-.22, r_in)]
    f.solid("elbow-mouth", "revolve", ELB, TE, BLUED, "body", {"profile": kit.pts(ring), "axis": [1, 0, 0], "origin": [0, .22, 0]})
    f.solid("elbow-inside", "revolve", ELB, BB, BLUED, "body", {"profile": kit.pts([(-.22 + depth, 0), (-.22 + depth, r_in), (-.16, r_in), (-.16, 0)]), "axis": [1, 0, 0], "origin": [0, .22, 0]})


def collar(f, r_out, r_in, low, high, sole):
    """🕳️ The flue collar as an open tube with a dark sole, its bore as a dark disc in the plan."""
    drum(f, "flue-collar", [(low, r_out), (high, r_out)], OR, SOOT, xc=-.11, d3=False)
    a, b = low - .146, high - .146
    f.solid("flue-collar", "revolve", STO, OR, SOOT, "body", {"profile": kit.pts([(a, r_in), (a, r_out), (b, r_out), (b, r_in), (a, r_in)]), "axis": [0, 1, 0], "origin": [-.11, 0, 0]})
    f.solid("flue-bore", "revolve", STO, BB, SOOT, "body", {"profile": kit.pts([(a, 0), (a, r_in), (a + sole, r_in), (a + sole, 0)]), "axis": [0, 1, 0], "origin": [-.11, 0, 0]})
    f.flat("plan", "flue-bore", STO, arc(-.11, 0, r_in, r_in, n=20), BB, high + .001)


def s50():
    f = Fig(SLUG, FOLDER, 50)
    for i, (a, b) in enumerate([(-.4, -.3), (-.0725, .0725), (.3, .4)]):
        plank(f, f"bottom-board-{i}", PAL, [(-.6, .005), (-.595, 0), (.595, 0), (.6, .005), (.6, .022), (-.6, .022)], a, b, OR, WOOD)
        for j, (x0, x1) in enumerate([(-.6, -.455), (-.0725, .0725), (.455, .6)]):
            plank(f, f"block-{j}{i}", PAL, [(x0, .022), (x1, .022), (x1, .1), (x0, .1)], a, b, MU, WOOD)
    for j, (x0, x1) in enumerate([(-.6, -.455), (-.0725, .0725), (.455, .6)]):
        plank(f, f"stringer-{j}", PAL, [(x0, .1), (x1, .1), (x1, .122), (x0, .122)], -.4, .4, OR, WOOD)
    for i, (a, b, ink) in enumerate([(-.4, -.255, MU), (-.214, -.114, CR), (-.0725, .0725, MU), (.114, .214, OR), (.255, .4, MU)]):
        plank(f, f"deck-board-{i}", PAL, [(-.6, .122), (.6, .122), (.6, .139), (.595, .144), (-.595, .144), (-.6, .139)], a, b, ink, FRESH if i == 1 else WOOD, role="detail" if i == 1 else "body")
    plank(f, "hearth-plate", HEA, [(-.45, .144), (.55, .144), (.55, .1465), (-.45, .1465)], -.4, .4, CR, SHEET, role="detail", thin=True)
    f.board("scorch", HEA, blob([(.07, -.08), (.17, -.17), (.31, -.18), (.42, -.09), (.39, .02), (.43, .11), (.29, .17), (.16, .15), (.07, .07)], 6), .0025, .0045, OR, SHEET, (1.8, .42, .149), role="detail")
    for name, sx, sz in FEET:
        paw(f, name, sx, sz, [(.1465, .124, .029), (.158, .124, .033), (.17, .12, .023), (.2, .113, .018), (.232, .11, .031)])
    drum(f, "base-skirt", [(.226, .204), (.233, .215), (.25, .215), (.262, .198)], BB, RUST)
    drum(f, "ash-shell", [(.262, .194), (.3, .189), (.446, .186)], OR, RUST)
    drum(f, "belt-low", [(.446, .188), (.453, .202), (.469, .202), (.476, .188)], BB, RUST)
    drum(f, "fire-shell", [(.476, .184), (.62, .181), (.8, .177), (.946, .174)], OR, RUST)
    drum(f, "belt-high", [(.946, .176), (.953, .194), (.969, .194), (.976, .176)], BB, RUST)
    drum(f, "upper-shell", [(.976, .176), (1.1, .173), (1.16, .177), (1.2, .188), (1.234, .206)], OR, RUST)
    drum(f, "top-plate", [(1.234, .21), (1.246, .21)], BB, RUST)
    drum(f, "lid", [(1.246, .08), (1.255, .08), (1.26, .073)], OR, BLACKED, xc=.07)
    drum(f, "lid-knob", [(1.258, .013), (1.266, .01), (1.274, .019), (1.284, .019), (1.289, .011)], MU, BLACKED, xc=.07)
    collar(f, .059, .049, 1.246, 1.306, .012)
    shield(f, "cement-crust-a", .057, .079, 20, 155, 1.244, 1.262, CR, CEMENT, 12, xc=-.11, role="detail")
    shield(f, "cement-crust-b", .057, .076, 172, 345, 1.244, 1.258, CR, CEMENT, 14, xc=-.11, role="detail")
    shield(f, "fire-door", .165, .194, -31, 31, .566, .826, BB, BLACKED, 12)
    shield(f, "fire-door-rubbed-edge", .18, .1965, -31, -27.5, .566, .826, MU, BLACKED, 2)
    shield(f, "fire-door-rubbed-sill", .18, .1965, -27.5, 31, .566, .577, MU, BLACKED, 10)
    f.path("fire-door-bolt", STO, [(.174, .696, -.071, .01), (.194, .696, -.0795, .01), (.197, .696, -.081, .016), (.21, .696, -.086, .016)], CR, BOLT, order(-.102, .216, .712), role="detail")
    for i, (a, b) in enumerate([(.6, .644), (.748, .792)]):
        drum(f, f"fire-door-hinge-{i}", [(a, .01), (b, .01)], BB, BLACKED, xc=.158, zc=.107)
    shield(f, "ash-door", .17, .2015, -27, 27, .296, .426, BB, BLACKED, 10)
    shield(f, "ash-door-rubbed-edge", .185, .204, -27, -23.5, .296, .426, MU, BLACKED, 2)
    drum(f, "ash-door-hinge", [(.341, .01), (.386, .01)], BB, BLACKED, xc=.173, zc=.099)
    f.run("air-rosette", STO, [(.195, .361, .043, .043, 2), (.208, .361, .043, .043, 2), (.211, .361, .037, .037, 2)], MU, BLACKED, order(-.043, .211, .404))
    for i, (y, z) in enumerate([(.384, 0), (.361, -.023), (.338, 0), (.361, .023)]):
        f.orb(f"air-slot-{i}", STO, (.211, y, z), (.003, .011 if i % 2 == 0 else .006, .006 if i % 2 == 0 else .011), BB, BLACKED, order(z - .011, .214, y + .011), role="detail")
    f.run("air-boss", STO, [(.21, .361, .011, .011, 2), (.222, .361, .008, .008, 2)], OR, BLACKED, order(-.011, .222, .372))
    tag(f, "black-run-0", .058, .905, -.1646, (.02, .06, .006))
    tag(f, "black-run-1", .014, .922, -.1739, (.013, .04, .006))
    tag(f, "black-run-2", -.076, .42, -.1703, (.022, .055, .006))
    tag(f, "black-run-3", .1707, .912, .036, (.024, .05, .006))
    tag(f, "black-run-4", -.05, .895, .1672, (.022, .07, .006))
    tag(f, "black-run-5", .07, .422, .1728, (.018, .05, .006))
    pipe(f, "elbow-socket", [(.46, .1465, .062, 0), (.46, .27815, .0642, 15)], TE)
    pipe(f, "elbow-gore-straw", [(.46, .27815, .0642, 15), (.42784, .33384, .0642, 45)], MU)
    pipe(f, "elbow-gore-brown", [(.42784, .33384, .0642, 45), (.37215, .366, .0642, 75)], OR)
    pipe(f, "elbow-arm", [(.37215, .366, .0642, 75), (.24, .366, .062, 90)], TE, d3=False)
    pipe(f, "elbow-arm", [(.37215, .366, .0642, 75), (.3, .366, .062, 90)], TE, views=())
    mouth(f, .053, .035)
    for side, zc in SIDES:
        for end, sg in ENDS:
            strap(f, side, zc, end, sg, .025, .01, -.3 if side == "r" else .105, .008)
            plank(f, f"strap-{side}-{end}-hook", PAL, [(sg * .59, .09), (sg * .608, .09), (sg * .608, .15), (sg * .59, .15)], zc - .02, zc + .02, TE, ZINC, near=zc - .02)
        plank(f, f"strap-{side}-ratchet", f"strap-{side}-ratchet", [(.4553, .5161), (.4793, .5298), (.4818, .5423), (.4511, .6201), (.4392, .6263), (.4113, .6277)], zc - .032, zc + .032, TE, ZINC, near=-.302 if side == "r" else .098)
        plank(f, f"strap-{side}-lever", f"strap-{side}-ratchet", [(.4793, .5298), (.4886, .5335), (.4579, .6113), (.4486, .6076)], zc - .022, zc + .022, BB, ZINC, near=-.303 if side == "r" else .1)
    f.write(
        decisions(
            ("A column of three rust-orange drums, each a little slimmer than the one below, held by brown-black skirt, belts and top plate and flaring at the cornice, on four splayed black paws; two black doors with a cream bolt and a mustard rosette, a flue elbow in temper colours, a cream hearth plate and the steep tent of two mustard straps on the pallet.", "Eine Säule aus drei rostorangen Trommeln, jede etwas schlanker als die untere, gefasst von braunschwarzer Schürze, Gurtringen und Deckplatte und am Gesims ausgestellt, auf vier gespreizten schwarzen Tatzen; zwei schwarze Türen mit cremefarbener Schraube und senfgelber Rosette, ein Rohrbogen in Anlassfarben, eine cremefarbene Bodenplatte und das steile Zelt aus zwei senfgelben Gurten auf der Palette."),
            ("Envelope 1.216 x 0.8 x 1.306 m kept; drums taper from 388 over 368 to 346 mm and flare to 412 mm under the 420 mm top plate; feet waisted from 66 to 36 mm and splayed 14 mm; straps thickened inwards from 2 to 12 mm; bolt head enlarged from 24 to 32 mm, rosette from 72 to 86 mm, knob from 32 to 38 mm.", "Hülle 1,216 x 0,8 x 1,306 m gehalten; Trommeln verjüngen sich von 388 über 368 auf 346 mm und laden unter der 420-mm-Deckplatte auf 412 mm aus; Füsse von 66 auf 36 mm tailliert und 14 mm gespreizt; Gurte nach innen von 2 auf 12 mm verdickt; Schraubenkopf von 24 auf 32 mm, Rosette von 72 auf 86 mm, Knauf von 32 auf 38 mm vergrössert."),
            ("Rust blooms and runs are turned round: the iron is orange and six black runs under the belts are what remains of the stove black; the crust of furnace cement is two cream pieces with two cracks; the heat tint of the elbow is one ink per gore; the rubbed door edges are mustard strips; the scorch is one orange flame shape.", "Rostblüten und Läufer sind umgekehrt: das Eisen ist orange, und sechs schwarze Läufer unter den Ringen sind der Rest der Ofenschwärze; die Kruste aus Ofenkitt besteht aus zwei cremefarbenen Stücken mit zwei Rissen; die Anlassfarbe des Rohrbogens ist eine Farbe je Segment; die blanken Türkanten sind senfgelbe Streifen; die Brandspur ist eine orange Flammenform."),
            ("Ash-door latch, webbing texture, nails, grain, the rust on the pallet and the bright rim of the lid are not drawn.", "Riegel der Aschentür, Gurtgewebe, Nägel, Maserung, Rost auf der Palette und der blanke Deckelrand sind nicht gezeichnet.")),
        decisions(
            ("Turned drums on separate feet, curved doors standing 12 mm proud with hinges, bolt and rosette, an open collar with a dark sole, an elbow of four mitred pieces with an open mouth, and every strap in three pieces on its own bones.", "Gedrehte Trommeln auf einzelnen Füssen, gebogene Türen 12 mm vorstehend mit Scharnieren, Schraube und Rosette, ein offener Stutzen mit dunklem Grund, ein Bogen aus vier Gehrungsstücken mit offener Mündung und jeder Gurt in drei Stücken an eigenen Knochen."),
            ("Same numbers as the drawing; the straps thicken inwards so that they lie on the floor when they are released.", "Gleiche Zahlen wie in der Zeichnung; die Gurte verdicken nach innen, damit sie gelöst auf dem Boden liegen."),
            ("Unlit spot colours; belts, skirt and top plate in brown-black separate the orange drums, the shells are solid because the stove is closed.", "Unbeleuchtete Schmuckfarben; Ringe, Schürze und Deckplatte in Braunschwarz trennen die orangen Trommeln, die Mäntel sind massiv, weil der Ofen geschlossen ist."),
            ("No fireclay lining, no grate, no nails.", "Keine Schamotte, kein Rost, keine Nägel.")),
        NOTES)


def s100():
    f = Fig(SLUG, FOLDER, 100, pen=.13)
    for i, (a, b) in enumerate([(-.4, -.3), (-.0725, .0725), (.3, .4)]):
        plank(f, f"bottom-board-{i}", PAL, [(-.6, 0), (.6, 0), (.6, .03), (-.6, .03)], a, b, OR, WOOD)
        for j, (x0, x1) in enumerate([(-.6, -.455), (-.0725, .0725), (.455, .6)]):
            plank(f, f"block-{j}{i}", PAL, [(x0, .03), (x1, .03), (x1, .084), (x0, .084)], a, b, MU, WOOD)
    for j, (x0, x1) in enumerate([(-.6, -.455), (-.0725, .0725), (.455, .6)]):
        plank(f, f"stringer-{j}", PAL, [(x0, .084), (x1, .084), (x1, .114), (x0, .114)], -.4, .4, OR, WOOD)
    for i, (a, b, ink) in enumerate([(-.4, -.255, MU), (-.225, -.105, CR), (-.0725, .0725, MU), (.105, .225, OR), (.255, .4, MU)]):
        plank(f, f"deck-board-{i}", PAL, [(-.6, .114), (.6, .114), (.6, .144), (-.6, .144)], a, b, ink, FRESH if i == 1 else WOOD, role="detail" if i == 1 else "body")
    plank(f, "hearth-plate", HEA, [(-.45, .144), (.55, .144), (.55, .15), (-.45, .15)], -.4, .4, CR, SHEET, role="detail", thin=True)
    f.board("scorch", HEA, blob([(.07, -.08), (.2, -.19), (.4, -.14), (.4, .11), (.22, .18), (.07, .08)], 5), .006, .009, OR, SHEET, (1.8, .42, .153), role="detail")
    for name, sx, sz in FEET:
        paw(f, name, sx, sz, [(.15, .122, .032), (.185, .115, .02), (.23, .11, .03)])
    drum(f, "base-skirt", [(.226, .215), (.25, .215), (.264, .198)], BB, RUST)
    drum(f, "ash-shell", [(.264, .192), (.443, .187)], OR, RUST)
    drum(f, "belt-low", [(.443, .201), (.478, .201)], BB, RUST)
    drum(f, "fire-shell", [(.478, .184), (.7, .179), (.943, .175)], OR, RUST)
    drum(f, "belt-high", [(.943, .194), (.979, .194)], BB, RUST)
    drum(f, "upper-shell", [(.979, .176), (1.12, .174), (1.18, .184), (1.222, .206)], OR, RUST)
    drum(f, "top-plate", [(1.222, .21), (1.246, .21)], BB, RUST)
    drum(f, "lid", [(1.246, .08), (1.26, .076)], OR, BLACKED, xc=.07)
    drum(f, "lid-knob", [(1.258, .016), (1.286, .021)], MU, BLACKED, xc=.07)
    collar(f, .059, .044, 1.246, 1.306, .02)
    drum(f, "cement-crust", [(1.246, .084), (1.266, .076)], CR, CEMENT, xc=-.11, role="detail")
    shield(f, "fire-door", .16, .196, -31, 31, .566, .826, BB, BLACKED, 8)
    shield(f, "fire-door-rubbed-edge", .18, .2, -31, -24.5, .566, .826, MU, BLACKED, 2)
    f.path("fire-door-bolt", STO, [(.176, .696, -.05, .018), (.216, .696, -.06, .02)], CR, BOLT, order(-.08, .222, .716), role="detail")
    shield(f, "ash-door", .17, .205, -27, 27, .294, .424, BB, BLACKED, 8)
    f.run("air-rosette", STO, [(.19, .359, .044, .044, 2), (.217, .359, .038, .038, 2)], MU, BLACKED, order(-.044, .217, .403))
    tag(f, "black-run-0", .055, .885, -.1665, (.03, .078, .008))
    tag(f, "black-run-1", -.07, .408, -.1734, (.03, .062, .008))
    tag(f, "black-run-2", -.05, .89, .168, (.03, .074, .008))
    pipe(f, "elbow-socket", [(.46, .15, .062, 0), (.46, .29571, .0671, 22.5)], TE)
    pipe(f, "elbow-gore", [(.46, .29571, .0671, 22.5), (.38971, .366, .0671, 67.5)], MU)
    pipe(f, "elbow-arm", [(.38971, .366, .0671, 67.5), (.24, .366, .062, 90)], TE, d3=False)
    pipe(f, "elbow-arm", [(.38971, .366, .0671, 67.5), (.3, .366, .062, 90)], TE, views=())
    mouth(f, .047, .03)
    for side, zc in SIDES:
        for end, sg in ENDS:
            strap(f, side, zc, end, sg, .027, .02, -.3 if side == "r" else .103, .016)
        plank(f, f"strap-{side}-ratchet", f"strap-{side}-ratchet", [(.4589, .5071), (.4924, .5203), (.4447, .6412), (.4112, .628)], zc - .034, zc + .034, TE, ZINC, near=-.302 if side == "r" else .096)
    f.write(
        decisions(
            ("Three orange drums between black skirt, two black belts and a black top plate on four waisted feet, a black fire door with a cream bolt, a teal elbow with one mustard gore, a cream hearth plate and two mustard straps as a steep tent.", "Drei orange Trommeln zwischen schwarzer Schürze, zwei schwarzen Ringen und schwarzer Deckplatte auf vier taillierten Füssen, eine schwarze Feuertür mit cremefarbener Schraube, ein petrolfarbener Bogen mit einem senfgelben Segment, eine cremefarbene Bodenplatte und zwei senfgelbe Gurte als steiles Zelt."),
            ("Belts and top plate thickened to 35 and 24 mm; feet waisted to 40 mm; straps 54 mm wide and thickened inwards from 2 to 22 mm; hearth plate 6 mm; bottom boards, stringers and deck boards 30 mm each inside the pallet height, the blocks between them 54 mm; bolt head 40 mm, rosette 88 mm.", "Ringe und Deckplatte auf 35 und 24 mm verdickt; Füsse auf 40 mm tailliert; Gurte 54 mm breit und nach innen von 2 auf 22 mm verdickt; Bodenplatte 6 mm; Bodenbretter, Querbretter und Deckbretter je 30 mm innerhalb der Palettenhöhe, die Klötze dazwischen 54 mm; Schraubenkopf 40 mm, Rosette 88 mm."),
            ("Elbow of three mitred pieces; the cement crust is one closed cream ring; black runs counted down from six to three and enlarged to 60 x 156 mm; only the latch edge of the fire door is rubbed bright.", "Bogen aus drei Gehrungsstücken; die Kittkruste ist ein geschlossener cremefarbener Ring; schwarze Läufer von sechs auf drei verringert und auf 60 x 156 mm vergrössert; nur die Schlosskante der Feuertür ist blank."),
            ("Hinges, ratchet levers, claw hooks, rosette slots and all chamfers of the timber are left out.", "Scharniere, Ratschenhebel, Krallenhaken, Rosettenschlitze und alle Fasen am Holz entfallen.")),
        decisions(
            ("Turned drums, belts and feet as separate solids; collar and elbow mouth stay open; doors stand 20 mm proud of the shell.", "Gedrehte Trommeln, Ringe und Füsse als einzelne Körper; Stutzen und Bogenmündung bleiben offen; die Türen stehen 20 mm vor dem Mantel."),
            ("Same numbers as the drawing.", "Gleiche Zahlen wie in der Zeichnung."),
            ("Round lofts for the castings, ring sectors for the doors, extruded bands for the straps on their three bones per leg.", "Runde Lofts für den Guss, Ringsektoren für die Türen, extrudierte Bänder für die Gurte an drei Knochen je Bein."),
            ("No hooks, no levers, no hinges.", "Keine Haken, keine Hebel, keine Scharniere.")),
    )


def s200():
    f = Fig(SLUG, FOLDER, 200, pen=.1)
    for i, (a, b) in enumerate([(-.4, -.3), (-.0725, .0725), (.3, .4)]):
        for j, (x0, x1) in enumerate([(-.6, -.455), (-.0725, .0725), (.455, .6)]):
            plank(f, f"foot-block-{j}{i}", PAL, [(x0, 0), (x1, 0), (x1, .1), (x0, .1)], a, b, MU, WOOD)
    plank(f, "deck", PAL, [(-.6, .1), (.6, .1), (.6, .144), (-.6, .144)], -.4, .4, OR, WOOD)
    plank(f, "hearth-plate", HEA, [(-.45, .144), (.55, .144), (.55, .164), (-.45, .164)], -.4, .4, CR, SHEET, role="detail")
    for name, sx, sz in FEET:
        paw(f, name, sx, sz, [(.164, .118, .033), (.232, .112, .026)])
    drum(f, "base-skirt", [(.226, .215), (.276, .205)], BB, RUST)
    drum(f, "lower-drum", [(.276, .194), (.6, .184), (.932, .177)], OR, RUST)
    drum(f, "belt", [(.932, .195), (.982, .195)], BB, RUST)
    drum(f, "upper-drum", [(.982, .177), (1.12, .175), (1.206, .206)], OR, RUST)
    drum(f, "top-plate", [(1.206, .21), (1.246, .21)], BB, RUST)
    drum(f, "lid", [(1.246, .08), (1.27, .07)], MU, BLACKED, xc=.07)
    collar(f, .062, .036, 1.246, 1.306, .02)
    shield(f, "fire-door", .14, .199, -32, 32, .56, .83, BB, BLACKED, 6)
    f.orb("fire-door-bolt", STO, (.194, .695, -.045), (.017, .027, .027), CR, BOLT, order(-.072, .211, .722), role="detail")
    shield(f, "ash-door", .14, .206, -28, 28, .322, .44, BB, BLACKED, 6)
    tag(f, "black-run", -.045, .865, -.1722, (.045, .1, .01), over=.1945)
    pipe(f, "flue-elbow", [(.46, .164, .062, 0), (.46, .366, .08768, 45), (.24, .366, .062, 90)], TE, d3=False)
    pipe(f, "flue-elbow", [(.46, .164, .062, 0), (.46, .366, .08768, 45), (.3, .366, .062, 90)], TE, views=())
    mouth(f, .038, .03)
    for side, zc in SIDES:
        for end, sg in ENDS:
            strap(f, side, zc, end, sg, .035, .036, -.3 if side == "r" else .095)
    f.write(
        decisions(
            ("Two orange drums with a flared cornice between black skirt, black belt and black top plate, on four stub feet; two black doors, the upper one with a cream dot, a teal elbow and four mustard strap legs over a cream plate and an orange pallet on mustard feet.", "Zwei orange Trommeln mit ausladendem Gesims zwischen schwarzer Schürze, schwarzem Ring und schwarzer Deckplatte, auf vier Stummelfüssen; zwei schwarze Türen, die obere mit cremefarbenem Punkt, ein petrolfarbener Bogen und vier senfgelbe Gurtbeine über einer cremefarbenen Platte und einer orangen Palette auf senfgelben Klötzen."),
            ("Skirt and belt thickened to 50 mm, top plate to 40 mm; feet 52 to 66 mm; straps widened from 50 to 70 mm and thickened inwards from 2 to 38 mm; hearth plate 20 mm; bolt enlarged from 24 to 54 mm.", "Schürze und Ring auf 50 mm, Deckplatte auf 40 mm verdickt; Füsse 52 bis 66 mm; Gurte von 50 auf 70 mm verbreitert und nach innen von 2 auf 38 mm verdickt; Bodenplatte 20 mm; Schraube von 24 auf 54 mm vergrössert."),
            ("Ash pit and fire chamber are one tapering drum; the elbow has a single mitre and one ink; the deck is one board on nine blocks; one black run kept, 90 x 200 mm.", "Aschenraum und Feuerraum sind eine sich verjüngende Trommel; der Bogen hat eine einzige Gehrung und eine Farbe; das Deck ist ein Brett auf neun Klötzen; ein schwarzer Läufer bleibt, 90 x 200 mm."),
            ("Lower belt, knob, cement crust, rosette, ratchets, the bands over the top plate, the scorch and the replaced board are not drawn.", "Unterer Ring, Knauf, Kittkruste, Rosette, Ratschen, die Bänder über der Deckplatte, die Brandspur und das Ersatzbrett sind nicht gezeichnet.")),
        decisions(
            ("Turned masses on four free feet, open collar and open elbow mouth, doors as curved blocks, four strap legs that hinge at the deck.", "Gedrehte Massen auf vier freien Füssen, offener Stutzen und offene Bogenmündung, Türen als gebogene Blöcke, vier Gurtbeine mit Gelenk am Deck."),
            ("Same numbers as the drawing; nothing reaches below the floor in any pose.", "Gleiche Zahlen wie in der Zeichnung; in keiner Stellung reicht etwas unter den Boden."),
            ("Round lofts with three stations, ring sectors with six facets.", "Runde Lofts mit drei Stationen, Ringsektoren mit sechs Facetten."),
            ("No fittings beyond bolt, lid and collar.", "Keine Beschläge ausser Schraube, Deckel und Stutzen.")),
    )


def s500():
    f = Fig(SLUG, FOLDER, 500, pen=.07)
    plank(f, "pallet-mass", PAL, [(-.6, 0), (-.455, 0), (-.455, .09), (-.0725, .09), (-.0725, 0), (.0725, 0), (.0725, .09), (.455, .09), (.455, 0), (.6, 0), (.6, .144), (-.6, .144)], -.4, .4, OR, WOOD)
    plank(f, "hearth-slab", HEA, [(-.45, .144), (.55, .144), (.55, .219), (-.45, .219)], -.4, .4, CR, SHEET, role="detail")
    drum(f, "stove-drum", [(.219, .215), (.3, .2), (.95, .178), (1.146, .2)], OR, RUST)
    drum(f, "stove-crown", [(1.146, .21), (1.246, .21)], BB, RUST)
    drum(f, "flue-collar", [(1.246, .062), (1.321, .062)], OR, SOOT, xc=-.11)
    shield(f, "fire-door", .11, .205, -33, 33, .55, .84, BB, BLACKED, 4, ahead=.216)
    drum(f, "elbow-socket", [(.219, .062), (.428, .062)], TE, BLUED, xc=.46, bone=ELB)
    f.run("elbow-arm", ELB, [(.24, .366, .062, .062, 2), (.46, .366, .062, .062, 2)], TE, BLUED, order(-.062, .46, .428))
    for side, zc in SIDES:
        for end, sg in ENDS:
            strap(f, side, zc * 1.1, end, sg, .0375, .08, -.3 if side == "r" else .105)
    f.write(
        decisions(
            ("An orange drum with a black crown and a black door, a stub of flue behind, a teal elbow in front, on a cream slab over an orange pallet, under the mustard tent of the straps.", "Eine orange Trommel mit schwarzer Krone und schwarzer Tür, dahinter ein Rohrstummel, davor ein petrolfarbener Bogen, auf einer cremefarbenen Platte über einer orangen Palette, unter dem senfgelben Zelt der Gurte."),
            ("Widened as the realistic drawing states: hearth plate to a 75 mm slab, straps to bars 75 mm wide and 80 mm thick, collar 75 mm high; cornice and top plate are one 100 mm crown; the door grows to 290 mm of height.", "Verbreitert wie in der realistischen Zeichnung angegeben: Bodenplatte auf eine 75-mm-Platte, Gurte auf 75 mm breite und 80 mm dicke Balken, Stutzen 75 mm hoch; Gesims und Deckplatte sind eine 100-mm-Krone; die Tür wächst auf 290 mm Höhe."),
            ("Ash pit, fire chamber and upper body are one tapered drum; the elbow is two crossing tubes; the pallet is one outline with its fork openings.", "Aschenraum, Feuerraum und Oberteil sind eine verjüngte Trommel; der Bogen sind zwei sich kreuzende Rohre; die Palette ist ein Umriss mit ihren Gabelöffnungen."),
            ("Feet, belts, ash door, lid, ratchets, bolt and every other trace of use are left out: all are under 100 mm or hidden by the elbow.", "Füsse, Ringe, Aschentür, Deckel, Ratschen, Schraube und alle übrigen Gebrauchsspuren entfallen: alle sind kleiner als 100 mm oder vom Bogen verdeckt.")),
        decisions(
            ("Drum, crown, collar, door and the two tubes of the elbow as separate solids; each strap leg is two bars on two bones, so it still folds to the floor.", "Trommel, Krone, Stutzen, Tür und die zwei Rohre des Bogens als einzelne Körper; jedes Gurtbein besteht aus zwei Balken an zwei Knochen und faltet sich weiterhin auf den Boden."),
            ("Same numbers as the drawing.", "Gleiche Zahlen wie in der Zeichnung."),
            ("Round lofts, extruded bars and slabs; the fork openings stay open.", "Runde Lofts, extrudierte Balken und Platten; die Gabelöffnungen bleiben offen."),
            ("Collar and elbow are solid at this scale.", "Stutzen und Bogen sind in diesem Massstab massiv.")),
    )


s50()
s100()
s200()
s500()
