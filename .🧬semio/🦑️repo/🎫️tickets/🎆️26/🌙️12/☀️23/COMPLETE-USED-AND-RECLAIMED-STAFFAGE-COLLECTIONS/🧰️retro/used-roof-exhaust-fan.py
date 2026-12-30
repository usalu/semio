"""🛸 Retro: used roof exhaust fan on its pallet, a teal saucer hat with a mustard rim over a brown-black cage in which an orange paddle wheel turns, one black strap and two orange lifting straps over the hat, the new teal curb with its orange timber rim beside it; every scale drawn for itself.

@see ../style-notes-retro.md
@see ../reports/used-roof-exhaust-fan.md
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

SLUG, FOLDER = "used-roof-exhaust-fan", "🧱️components/used-roof-exhaust-fan"
PAL, UNIT, CAGE, WHEEL, CURB = "pallet", "unit", "guard", "impeller", "curb"
ALU, GALV, MOTOR, CASE, CABLE, WOOD, BAND, WEB = "aluminium", "galvanised-steel", "motor-housing", "grey-plastic", "cable-sheath", "softwood", "steel-strap", "polyester-webbing"
OR, MU, TE, BB, CR = "burnt-orange-flat", "mustard-flat", "teal-flat", "brown-black", "cream"
CX = -.96
NOTES = {"en": "Retro rendition drawn by hand for each scale on the rig of the used roof exhaust fan: a teal saucer hat with a mustard rim, a cream pinstripe and cream chalk patches, below it a brown-black cage with an orange paddle wheel between two mustard rings, a cream base plate with four rusty cut screws, a mustard isolator switch with an orange knob, a brown-black steel strap and two orange lifting straps over the hat, a pallet of mustard and orange boards and the hollow teal roof curb with its orange timber rim beside it.", "de": "Retro-Fassung, für jeden Maßstab von Hand auf dem Rig des gebrauchten Dachventilators gezeichnet: ein petrolfarbener Untertassenhut mit senfgelbem Rand, cremefarbener Zierlinie und cremefarbenen Kreideflecken, darunter ein braunschwarzer Korb mit einem orangefarbenen Schaufelrad zwischen zwei senfgelben Ringen, eine cremefarbene Grundplatte mit vier rostigen, abgetrennten Schrauben, ein senfgelber Reparaturschalter mit orangefarbenem Knebel, ein braunschwarzes Stahlband und zwei orangefarbene Hebebänder über dem Hut, eine Palette aus senfgelben und orangefarbenen Brettern und daneben der hohle, petrolfarbene Dachsockel mit orangefarbenem Holzrand."}


def order(near, ahead, up):
    """🧭️ Paint order of a part: the side elevation is seen from -z, the front from +x, the plan from above."""
    return (2 - near, ahead, up)


def box(f, id, bone, x0, x1, y0, y1, z0, z1, ink, material, z=None, **kw):
    """📦️ A box between two corners in world rest metres."""
    f.slab(id, bone, [(x0, y0), (x1, y0), (x1, y1), (x0, y1)], z0, z1, ink, material, z or order(z0, x1, y1), **kw)


def disc(f, id, bone, outline, ink, material, z, x=0, zc=0, hollow=None, role="body"):
    """🏺️ A lathe body about a vertical axis: outer line (up, radius) in world rest metres, `hollow` its inner line from top to bottom."""
    f.stack(id, bone, [(y, x, max(r, .001), max(r, .001), 2) for y, r in outline], ink, material, z, zc=zc, d3=False, role=role)
    o = f.rest[bone]["o"]
    loop = [*outline, *hollow, outline[0]] if hollow else [*([(outline[0][0], 0)] if outline[0][1] else []), *outline, *([(outline[-1][0], 0)] if outline[-1][1] else [])]
    f.solid(id, "revolve", bone, ink, material, "body", {"profile": [[round(y - o[1], 5), r] for y, r in loop], "axis": [0, 1, 0], "origin": [round(x - o[0], 5), 0, round(zc - o[2], 5)]})


def frame(f, id, bone, x, outer, inner, y0, y1, ink, material, z, role="body"):
    """🖼️ A square ring standing upright, open in the middle."""
    square = lambda r: [(x - r, -r), (x + r, -r), (x + r, r), (x - r, r)]
    line = lambda points: "M" + " L".join(f"{round(a, 4)} {round(b, 4)}" for a, b in points) + " Z"
    f.slab(id, bone, [(x - outer, y0), (x + outer, y0), (x + outer, y1), (x - outer, y1)], -outer, outer, ink, material, z, views=("elevation", "front"), d3=False, role=role)
    f.shape(("plan",), {**f.base(id, bone, ink, z, role), "kind": "path", "d": line(square(outer)) + " " + line(square(inner)[::-1])})
    f.solid(id, "extrude", bone, ink, material, "body", {"profile": [[b, round(a, 5)] for a, b in square(outer)], "holes": [[[b, round(a, 5)] for a, b in square(inner)[::-1]]], "plane": "zx", "from": y0, "to": y1}, f.place(bone))


def tray(f, id, half, hole, y0, y1, ink, z, n, role="detail"):
    """⬜️ The square base plate with its round inlet hole."""
    o = f.rest[UNIT]["o"][1]
    box(f, id, UNIT, -half, half, y0, y1, -half, half, ink, GALV, z, d3=False, role=role)
    f.solid(id, "extrude", UNIT, ink, GALV, "body", {"profile": [[-half, -half], [half, -half], [half, half], [-half, half]], "holes": [[[round(a, 5), round(b, 5)] for a, b in arc(0, 0, hole, hole, n=n)[::-1]]], "plane": "zx", "from": round(y0 - o, 5), "to": round(y1 - o, 5)})


def ribbon(f, id, bone, points, across, wide, thick, ink, material, z, n=6, views=kit.VIEWS):
    """🎗️ A flat band through world points, `wide` along `across` and `thick` along its normal (half widths)."""
    out = []
    for i, p in enumerate(points):
        along = kit.unit(kit.sub(points[min(i + 1, len(points) - 1)], points[max(i - 1, 0)]))
        out.append(f.section(bone, p, thick, wide, n, kit.cross(across, along), across))
    f._loft(id, bone, out, ink, material, z, "body", views, True, {"slender": True})


def strap(f, path, wide, thick, x=.15):
    """🖤 The steel strap in two halves from the deck edge over the hat to the crown: stations (up, across)."""
    for tag, s in (("left", 1), ("right", -1)):
        ribbon(f, f"strap-{tag}", f"strap-{tag}", [(x, y, s * z) for y, z in path], (1, 0, 0), wide, thick, BB, BAND, (1.7 if s > 0 else 2.46, .46, .7))


def sling(f, run, leg, wide, thick):
    """🧡 One orange lifting strap on either side: the run under the base plate and two legs over the shoulder of the hat, stations (ahead, up)."""
    for tag, s in (("left", 1), ("right", -1)):
        bone, z = f"sling-{tag}", s * .1875
        ribbon(f, f"{bone}-run", bone, [(-run[0], run[1], z), (0, run[1], z), (run[0], run[1], z)], (0, 0, 1), wide, thick, OR, WEB, (1.75 if s > 0 else 2.18, .2, .139))
        for end, d in (("front", 1), ("rear", -1)):
            ribbon(f, f"{bone}-leg-{end}", bone, [(d * x, y, z) for x, y in leg], (0, 0, 1), wide, thick, OR, WEB, (1.72 if s > 0 else 2.42, .42 if d > 0 else -.38, .64))


def eye(f, tag, path, wide, thick, up=.66):
    """🪝️ The folding eye of a lifting strap, typed in the plane of its bone (ahead, along)."""
    bone = f"sling-{tag}-eye"
    rest = f.rest[bone]
    world = lambda a, b: kit.add(rest["o"], kit.add(kit.mul(rest["u"], a), kit.mul(rest["v"], b)))
    ribbon(f, bone, bone, [world(a, b) for a, b in path], rest["w"], thick, wide, OR, WEB, (1.71 if tag == "left" else 2.44, .44, up))


def vanes(f, count, r, y0, y1, half, thick, lean, z):
    """🎡️ The upright paddles of the wheel, each leaning back by `lean` degrees."""
    for k in range(count):
        a = math.radians(360 * k / count + 12)
        b = a + math.radians(lean)
        long, side = (math.cos(b), 0, math.sin(b)), (-math.sin(b), 0, math.cos(b))
        f._loft(f"paddle-{k + 1}", WHEEL, [f.section(WHEEL, (r * math.cos(a), y, r * math.sin(a)), half, thick, 5, long, side) for y in (y0, y1)], OR, GALV, tuple(v + .0001 * k for v in z), "body", kit.VIEWS, True, {})


def rotor(f, id, outline, ink, z, hollow=None):
    """⭕️ A ring or disc of the wheel about its shaft: (along the shaft, radius)."""
    f.turned(id, WHEEL, [(outline[0][0], 0), *outline, (outline[-1][0], 0)], ink, GALV, z, d3=False)
    f.turned(id, WHEEL, [*outline, *hollow] if hollow else [(outline[0][0], 0), *outline, (outline[-1][0], 0)], ink, GALV, z, views=())


def wires(f, count, start, r, y0, y1, thick):
    """🕊️ The upright wires of the bird guard on a circle."""
    for k in range(count):
        a = math.radians(start + 360 * k / count)
        x, z = r * math.cos(a), r * math.sin(a)
        f.path(f"guard-wire-{k + 1}", CAGE, [(x, y0, z, thick), (x, y1, z, thick)], BB, GALV, order(z - thick, x + thick, .24), n=2)


def patch(f, id, deg, r, up, tilt, around, along, proud, ink, material=ALU, lift=0):
    """☁️ A flat lens on the hat at `deg` about the axis, its normal `tilt` degrees above the horizon."""
    a, e = math.radians(deg), math.radians(tilt)
    t, n = (-math.sin(a), 0, math.cos(a)), (math.cos(e) * math.cos(a), math.sin(e), math.cos(e) * math.sin(a))
    b = kit.cross(t, n)
    x, z = r * math.cos(a), r * math.sin(a)
    f.orb(id, UNIT, (x, up, z), (around, proud, along), ink, material, (2.4 + lift if z < 0 else 1.6, .4 + lift if x > 0 else -.4, .63 + lift), rotation=[[t[i], n[i], b[i]] for i in range(3)])


def drip(f, id, deg, r, y0, y1, thick):
    """💧 A grease run over the rim of the hat, thinning downwards."""
    a = math.radians(deg)
    x, z = r * math.cos(a), r * math.sin(a)
    f.path(id, UNIT, [(x, y0, z, thick), (x, (y0 + y1) / 2, z, thick * .8), (x, y1, z, thick * .35)], BB, MOTOR, (2.405 if z < 0 else 1.6, .405 if x > 0 else -.4, .628), n=2)


def screws(f, r, ring, head, y0, y1):
    """🔩️ The four cut screws with their rusty washers at the corners of the base plate."""
    for i, (x, z) in enumerate(((.27, .27), (.27, -.27), (-.27, .27), (-.27, -.27)), 1):
        disc(f, f"rust-washer-{i}", UNIT, [(y0, ring), (y0 + .006, r)], OR, GALV, order(z - ring, x + ring, .18), x=x, zc=z)
        if head:
            disc(f, f"screw-head-{i}", UNIT, [(y0 + .006, head), (y1, head * .8)], BB, GALV, order(z - ring - .001, x + ring + .001, .181), x=x, zc=z)


def s50():
    f = Fig(SLUG, FOLDER, 50, pen=.18)
    for i, z in enumerate((-.25, 0, .25), 1):
        box(f, f"runner-{i}", PAL, -.4, .4, 0, .022, z - .05, z + .05, BB, WOOD)
        for j, x in enumerate((-.35, 0, .35), 1):
            f.slab(f"block-{i}-{j}", PAL, [(x - .05, .022), (x + .05, .022), (x + .044, .1), (x - .044, .1)], z - .048, z + .048, OR if (i + j) % 2 else MU, WOOD, order(z - .048, x + .05, .1))
    for j, x in enumerate((-.35, 0, .35), 1):
        box(f, f"stringer-{j}", PAL, x - .05, x + .05, .1, .122, -.3, .3, BB, WOOD)
    box(f, "deck-board-1", PAL, -.4, .4, .122, .144, -.3, -.2, MU, WOOD)
    box(f, "deck-board-2", PAL, -.4, .4, .122, .144, -.175, -.075, OR, WOOD)
    box(f, "deck-board-3", PAL, -.4, .4, .122, .144, -.05, .05, MU, WOOD)
    box(f, "deck-board-4", PAL, -.4, .4, .122, .144, .075, .175, OR, WOOD)
    box(f, "deck-board-5", PAL, -.4, .4, .122, .144, .2, .3, MU, WOOD)
    f.slab("board-split", PAL, [(-.4, .128), (-.31, .132), (-.24, .127), (-.3, .138), (-.4, .14)], -.302, -.3, CR, WOOD, order(-.302, -.24, .1441))
    f.plate("deck-crack", PAL, "zx", [(-.262, .4), (-.243, .4), (-.249, .352), (-.238, .308), (-.254, .345)], .144, .146, CR, WOOD)
    f.flat("plan", "deck-crack", PAL, [(.4, -.262), (.4, -.243), (.352, -.249), (.308, -.238), (.345, -.254)], CR, .146, role="body")
    box(f, "strap-under", PAL, .14, .16, .116, .122, -.304, .304, BB, BAND, (2.301, .16, .119))
    for tag, a, b in (("left", .3, .306), ("right", -.306, -.3)):
        box(f, f"strap-side-{tag}", PAL, .14, .16, .118, .146, a, b, BB, BAND, order(a - .003, .401, .147))

    frame(f, "base-skirt", UNIT, 0, .2975, .2855, .144, .166, CR, GALV, order(-.2975, .2975, .166), role="detail")
    tray(f, "base-plate", .2975, .155, .166, .174, CR, order(-.2976, .2976, .174), 28)
    screws(f, .02, .017, .0105, .174, .188)
    disc(f, "inlet-nozzle", UNIT, [(.174, .158), (.188, .143), (.204, .131), (.224, .124), (.236, .122)], MU, GALV, (2.16, .16, .236), hollow=[(.236, .114), (.222, .116), (.2, .122), (.184, .134), (.174, .147)])
    for i, (x, z) in enumerate(((.19, .19), (.19, -.19), (-.19, .19), (-.19, -.19)), 1):
        f.path(f"post-{i}", UNIT, [(x, .174, z, .012), (x, .4, z, .009)], TE, GALV, order(z - .01, x + .01, .35), n=2)
        f.path(f"cowl-bracket-{i}", UNIT, [(x * 1.02, .414, z * 1.02, .01), (x * 1.26, .418, z * 1.26, .008)], BB, GALV, order(z - .03, x + .03, .42), n=5)
    disc(f, "top-plate", UNIT, [(.4, .3), (.41, .3)], CR, GALV, (2.298, .298, .41))
    disc(f, "motor", UNIT, [(.41, .07), (.422, .082), (.566, .08), (.584, .06)], BB, MOTOR, (2.08, .08, .584))
    rotor(f, "wheel-shroud", [(-.012, .13), (0, .2), (.012, .204)], MU, (2.206, .206, .262), hollow=[(.012, .126), (-.012, .122)])
    vanes(f, 7, .163, .26, .35, .042, .0075, 38, (2.2, .2, .35))
    rotor(f, "wheel-back", [(.101, .204), (.113, .2)], MU, (2.207, .207, .362))
    rotor(f, "wheel-hub", [(.05, .026), (.1, .042)], BB, (2.05, .05, .349))
    rotor(f, "wheel-shaft", [(.113, .014), (.152, .014)], BB, (2.02, .02, .4))

    for i, y in enumerate((.192, .234, .276, .318), 1):
        disc(f, f"guard-hoop-{i}", CAGE, [(y - .005, .295), (y + .005, .295)], BB, GALV, (2.297, .297, y - .05), hollow=[(y + .005, .285), (y - .005, .285)])
    wires(f, 12, 15, .29, .174, .4, .005)

    disc(f, "cowl", UNIT, [(.37, .361), (.406, .356), (.444, .334), (.489, .292), (.536, .234), (.576, .168), (.606, .098), (.624, 0)], TE, ALU, (2.375, .375, .624), hollow=[(.614, 0), (.597, .095), (.567, .162), (.528, .226), (.482, .283), (.438, .325), (.404, .347), (.37, .351)])
    disc(f, "cowl-rim", UNIT, [(.344, .37), (.35, .375), (.37, .375), (.378, .368)], MU, ALU, (2.376, .376, .6), hollow=[(.378, .354), (.344, .358)])
    disc(f, "cowl-pinstripe", UNIT, [(.505, .278), (.518, .262)], CR, ALU, (2.377, .377, .6245), hollow=[(.51, .25), (.497, .268)])
    f.stack("cowl-crown", UNIT, [(.519, 0, .2585, .2585, 2), (.536, 0, .234, .234, 2), (.576, 0, .168, .168, 2), (.606, 0, .098, .098, 2), (.623, 0, .002, .002, 2)], TE, ALU, (2.378, .378, .6246), d3=False, role="texture")
    disc(f, "cowl-screw", UNIT, [(.612, .02), (.624, .016)], OR, ALU, (2.3781, .3781, .6247))
    patch(f, "chalk-patch-1", -118, .262, .513, 52, .082, .044, .013, CR)
    patch(f, "chalk-patch-2", -76, .196, .559, 56, .034, .024, .01, CR)
    patch(f, "chalk-patch-3", 32, .262, .513, 52, .07, .04, .013, CR)
    patch(f, "chalk-patch-4", 148, .212, .549, 55, .06, .046, .012, CR)
    patch(f, "bird-dropping", -160, .17, .575, 58, .03, .036, .011, CR)
    patch(f, "bird-dropping-run", -160, .222, .544, 54, .009, .034, .009, CR)
    for i, a in enumerate((-142, -100, -62, -14, 26, 74, 128, 172), 1):
        drip(f, f"grease-run-{i}", a, .3735, .381, .346 + .008 * (i % 3), .008)

    box(f, "switch-bracket", UNIT, .2975, .305, .144, .309, -.045, .045, BB, GALV, order(-.045, .305, .309))
    f.slab("switch-box", UNIT, [(.305, .199), (.36, .199), (.3655, .205), (.3655, .293), (.36, .299), (.305, .299)], -.04, .04, MU, CASE, order(-.0451, .3655, .299))
    f.run("switch-knob", UNIT, [(.3655, .249, .027, .027, 2), (.377, .249, .023, .023, 2)], OR, CASE, order(-.027, .377, .276))
    box(f, "switch-grip", UNIT, .377, .3855, .229, .269, -.006, .006, BB, CASE)
    f.path("cable-motor", UNIT, [(.333, .299, -.02, .007), (.333, .37, -.02, .007), (.322, .396, -.02, .007)], BB, CABLE, order(-.027, .34, .396), n=2)
    f.path("cable-cut", UNIT, [(.333, .199, .02, .007), (.334, .178, .021, .007), (.34, .164, .023, .007)], BB, CABLE, order(.013, .341, .199), n=2)
    f.path("cable-copper", UNIT, [(.34, .164, .023, .005), (.347, .15, .025, .003)], OR, CABLE, order(.0135, .342, .1991), n=2)

    frame(f, "curb-flange", CURB, CX, .42, .245, 0, .01, MU, GALV, order(-.42, CX + .42, .01))
    frame(f, "curb-wall", CURB, CX, .293, .257, .01, .398, TE, GALV, order(-.293, CX + .293, .398))
    frame(f, "curb-liner", CURB, CX, .257, .245, .01, .398, BB, GALV, order(-.257, CX + .257, .399))
    frame(f, "curb-timber", CURB, CX, .2931, .245, .398, .428, OR, WOOD, order(-.2931, CX + .2931, .428))
    box(f, "curb-lap-right", CURB, CX + .236, CX + .25, .01, .398, -.297, -.293, CR, GALV)
    box(f, "curb-lap-front", CURB, CX + .293, CX + .297, .01, .398, .236, .25, CR, GALV)
    f.slab("curb-scuff", CURB, [(CX - .2, .11), (CX - .09, .142), (CX + .02, .125), (CX - .08, .162)], -.296, -.293, CR, GALV, order(-.296, CX + .02, .162))
    for i, (x, z) in enumerate(((-.36, -.2), (-.36, .2), (.36, -.2), (.36, .2), (-.2, -.36), (.2, -.36), (-.2, .36), (.2, .36)), 1):
        disc(f, f"flange-hole-{i}", CURB, [(.01, .012), (.012, .012)], BB, GALV, order(z - .012, CX + x + .012, .012), x=CX + x, zc=z)

    sling(f, (.303, .139), [(.303, .137), (.336, .336), (.3375, .378), (.319, .41), (.291, .45), (.239, .495), (.162, .543), (.13, .556)], .0115, .004)
    for tag in ("left", "right"):
        eye(f, tag, [(-.13, 0), (-.112, .082), (-.074, .17), (-.034, .226), (0, .243), (.034, .226), (.074, .17), (.112, .082), (.13, 0)], .0115, .004)
    rest = f.rest["sling-left-eye"]
    ring = [kit.add(rest["o"], kit.add(kit.mul(rest["u"], .024 * math.cos(math.radians(a))), kit.mul(rest["v"], .25 + .024 * math.sin(math.radians(a))))) for a in range(0, 361, 30)]
    f.path("sling-link", "sling-left-eye", [(*p, .006) for p in ring], BB, GALV, (1.705, .45, .67), n=2, slender=True)
    strap(f, [(.144, .304), (.344, .354), (.378, .354), (.41, .336), (.449, .31), (.495, .263), (.522, .227), (.546, .205), (.557, .178), (.565, .15), (.583, .095), (.593, .045), (.595, 0)], .01, .004)
    box(f, "strap-seal", "strap-left", .134, .166, .592, .604, .012, .05, MU, BAND, (1.701, .47, .71))
    f.write(decisions(("The saucer: a teal hat with a mustard rim and a cream pinstripe, four cream chalk patches, a bird dropping and black grease runs; in the black cage an orange paddle wheel between two mustard rings; cream base plate with rusty screws, mustard switch with an orange knob; one black strap and two orange lifting straps over the hat; the hollow teal curb with its orange timber rim behind it.", "Die Untertasse: ein petrolfarbener Hut mit senfgelbem Rand und cremefarbener Zierlinie, vier cremefarbene Kreideflecken, ein Vogelklecks und schwarze Fettläufer; im schwarzen Korb ein orangefarbenes Schaufelrad zwischen zwei senfgelben Ringen; cremefarbene Grundplatte mit rostigen Schrauben, senfgelber Schalter mit orangefarbenem Knebel; ein schwarzes Stahlband und zwei orangefarbene Hebebänder über dem Hut; dahinter der hohle, petrolfarbene Sockel mit orangefarbenem Holzrand."),
                      ("Hat 0.75 m wide and 0.48 m above the plate as built, up to 9 mm slimmer at the shoulder so that the rim stands proud. Guard wires 10 mm instead of 4 mm, strap 20 x 8 mm instead of 16 x 0.5 mm, lifting straps 23 x 8 mm, blades 15 mm instead of 1.5 mm, washers 40 mm. Pen 0.18 mm.", "Hut 0,75 m breit und 0,48 m über der Platte wie gebaut, an der Schulter bis 9 mm schlanker, damit der Rand vorsteht. Korbdrähte 10 mm statt 4 mm, Stahlband 20 x 8 mm statt 16 x 0,5 mm, Hebebänder 23 x 8 mm, Schaufeln 15 mm statt 1,5 mm, Scheiben 40 mm. Stift 0,18 mm."),
                      ("Four hoops for seven and twelve wires for sixteen; seven straight paddles for the curved blades; the eyes of the lifting straps are round loops; the curb wall and its wool are one ring with a black liner.", "Vier Reifen für sieben und zwölf Drähte für sechzehn; sieben gerade Schaufeln für die gebogenen; die Schlaufen der Hebebänder sind runde Bögen; Sockelwand und Dämmung sind ein Ring mit schwarzer Innenhaut."),
                      ("Nails, wood grain, grinder marks, the scratch under the strap, the pointer of the knob.", "Nägel, Maserung, Schleifspuren, der Kratzer unter dem Band, der Zeiger des Knebels.")),
            decisions(("The same parts as flat inks in the round: a hollow hat over an open cage, the wheel visible through the wires, the curb open from top to roof.", "Dieselben Teile als flache Farben im Raum: ein hohler Hut über offenem Korb, das Rad durch die Drähte sichtbar, der Sockel von oben bis zum Dach offen."),
                      ("Hat shell 10 mm instead of 1.5 mm, nozzle 8 mm, base plate 8 mm, curb flange 10 mm instead of 1 mm, chalk patches up to 13 mm proud.", "Hutschale 10 mm statt 1,5 mm, Düse 8 mm, Grundplatte 8 mm, Sockelflansch 10 mm statt 1 mm, Kreideflecken bis 13 mm erhaben."),
                      ("Patches and dropping are flat lenses on the hat, grease runs are tapering beads on the rim; motor, brackets and top plate are plain bodies under the hat.", "Flecken und Klecks sind flache Linsen auf dem Hut, Fettläufer sich verjüngende Perlen am Rand; Motor, Halter und Tragplatte sind schlichte Körper unter dem Hut."),
                      ("Screw shanks below the plate, nails, the wool as a body of its own.", "Schraubenschäfte unter der Platte, Nägel, die Dämmung als eigener Körper.")), notes=NOTES)


def s100():
    f = Fig(SLUG, FOLDER, 100, pen=.13)
    for i, z in enumerate((-.25, 0, .25), 1):
        box(f, f"runner-{i}", PAL, -.4, .4, 0, .03, z - .05, z + .05, BB, WOOD)
        for j, x in enumerate((-.35, 0, .35), 1):
            box(f, f"block-{i}-{j}", PAL, x - .05, x + .05, .03, .112, z - .048, z + .048, OR, WOOD)
    box(f, "deck-near", PAL, -.4, .4, .112, .144, -.3, -.204, MU, WOOD)
    box(f, "deck-mid", PAL, -.4, .4, .112, .144, -.171, .171, MU, WOOD)
    box(f, "deck-far", PAL, -.4, .4, .112, .144, .204, .3, MU, WOOD)
    f.slab("deck-tie", PAL, [(-.4, .1), (.4, .1), (.4, .118), (-.4, .118)], -.29, .29, BB, WOOD, order(-.29, .399, .118))
    for tag, a, b in (("left", .296, .308), ("right", -.308, -.296)):
        box(f, f"strap-side-{tag}", PAL, .137, .163, .112, .147, a, b, BB, BAND, order(a - .003, .401, .147))

    tray(f, "base-tray", .2975, .15, .144, .176, CR, order(-.2976, .2976, .176), 20)
    screws(f, .028, .026, None, .176, .19)
    disc(f, "inlet-nozzle", UNIT, [(.176, .155), (.205, .13), (.232, .122)], MU, GALV, (2.16, .16, .236), hollow=[(.232, .1), (.2, .106), (.176, .13)])
    for i, (x, z) in enumerate(((.19, .19), (.19, -.19), (-.19, .19), (-.19, -.19)), 1):
        f.path(f"post-{i}", UNIT, [(x, .176, z, .015), (x, .392, z, .012)], TE, GALV, order(z - .01, x + .01, .35), n=2)
    disc(f, "top-plate", UNIT, [(.392, .3), (.412, .335)], BB, GALV, (2.298, .298, .41))
    disc(f, "motor", UNIT, [(.412, .08), (.57, .075)], BB, MOTOR, (2.08, .08, .584))
    rotor(f, "wheel-shroud", [(-.01, .19), (.013, .204)], MU, (2.206, .206, .262), hollow=[(.013, .115), (-.01, .115)])
    vanes(f, 6, .152, .262, .342, .05, .013, 34, (2.2, .2, .35))
    rotor(f, "wheel-back", [(.093, .204), (.113, .196)], MU, (2.207, .207, .362))
    rotor(f, "wheel-shaft", [(.02, .035), (.148, .025)], BB, (2.05, .05, .4))

    for i, y in enumerate((.205, .262, .319), 1):
        disc(f, f"guard-hoop-{i}", CAGE, [(y - .008, .296), (y + .008, .296)], BB, GALV, (2.297, .297, y - .05), hollow=[(y + .008, .28), (y - .008, .28)])
    wires(f, 8, 22.5, .287, .176, .392, .008)

    disc(f, "cowl", UNIT, [(.378, .36), (.412, .352), (.468, .312), (.532, .236), (.588, .146), (.624, 0)], TE, ALU, (2.375, .375, .624), hollow=[(.606, 0), (.572, .134), (.518, .222), (.456, .294), (.408, .332), (.378, .338)])
    disc(f, "cowl-rim", UNIT, [(.344, .375), (.376, .375), (.386, .364)], MU, ALU, (2.376, .376, .6), hollow=[(.386, .34), (.344, .35)])
    patch(f, "chalk-patch-1", -116, .262, .512, 50, .094, .052, .02, CR)
    patch(f, "chalk-patch-2", 34, .262, .512, 50, .084, .05, .02, CR)
    patch(f, "chalk-patch-3", 150, .2, .556, 56, .066, .05, .018, CR)
    patch(f, "bird-dropping", -164, .17, .574, 58, .038, .06, .017, CR)
    for i, a in enumerate((-128, -72, -20, 40, 104, 168), 1):
        drip(f, f"grease-run-{i}", a, .372, .388, .35, .014)

    box(f, "switch-bracket", UNIT, .2975, .312, .144, .309, -.045, .045, BB, GALV, order(-.045, .312, .309))
    box(f, "switch-box", UNIT, .312, .366, .194, .304, -.044, .044, MU, CASE, order(-.0451, .366, .304))
    f.run("switch-knob", UNIT, [(.366, .249, .031, .031, 2), (.3855, .249, .026, .026, 2)], OR, CASE, order(-.031, .3855, .28))
    f.path("cable-cut", UNIT, [(.338, .196, .016, .011), (.344, .154, .02, .009)], BB, CABLE, order(.005, .355, .196), n=2)

    frame(f, "curb-flange", CURB, CX, .42, .243, 0, .02, MU, GALV, order(-.42, CX + .42, .02))
    frame(f, "curb-wall", CURB, CX, .293, .263, .02, .366, TE, GALV, order(-.293, CX + .293, .366))
    frame(f, "curb-liner", CURB, CX, .263, .243, .02, .366, BB, GALV, order(-.263, CX + .263, .367))
    frame(f, "curb-timber", CURB, CX, .2931, .243, .366, .4, OR, WOOD, order(-.2931, CX + .2931, .4))
    box(f, "curb-lap-right", CURB, CX + .222, CX + .246, .02, .366, -.298, -.293, CR, GALV)
    box(f, "curb-lap-front", CURB, CX + .293, CX + .298, .02, .366, .222, .246, CR, GALV)

    sling(f, (.304, .138), [(.304, .135), (.338, .334), (.34, .386), (.313, .424), (.264, .478), (.166, .546), (.13, .557)], .015, .006)
    for tag in ("left", "right"):
        eye(f, tag, [(-.13, 0), (-.104, .1), (-.05, .204), (0, .238), (.05, .204), (.104, .1), (.13, 0)], .015, .006)
    strap(f, [(.144, .305), (.344, .356), (.386, .354), (.42, .334), (.475, .287), (.528, .22), (.556, .196), (.569, .158), (.588, .09), (.6, 0)], .013, .006)
    f.write(decisions(("Hat, cage, wheel: the teal saucer with its mustard rim over a black cage of three hoops and eight wires, six orange paddles between two mustard rings, cream plate, mustard switch with an orange knob, black strap and orange lifting straps; the hollow teal curb with an orange rim.", "Hut, Korb, Rad: die petrolfarbene Untertasse mit senfgelbem Rand über einem schwarzen Korb aus drei Reifen und acht Drähten, sechs orangefarbene Schaufeln zwischen zwei senfgelben Ringen, cremefarbene Platte, senfgelber Schalter mit orangefarbenem Knebel, schwarzes Stahlband und orangefarbene Hebebänder; der hohle, petrolfarbene Sockel mit orangefarbenem Rand."),
                      ("Guard wires 16 mm instead of 4 mm, strap 26 mm and lifting straps 30 mm wide, paddles 26 mm, washers 56 mm, knob 62 mm, plate 32 mm high. Pen 0.13 mm.", "Korbdrähte 16 mm statt 4 mm, Stahlband 26 mm und Hebebänder 30 mm breit, Schaufeln 26 mm, Scheiben 56 mm, Knebel 62 mm, Platte 32 mm hoch. Stift 0,13 mm."),
                      ("Three mustard deck boards on orange blocks for five, so that the orange lifting straps stay readable when they lie on the empty deck, with the two gaps the lifting straps run through; stringers as one dark tie; washer and screw head are one rusty dot; three chalk patches and six grease runs.", "Drei senfgelbe Deckbretter auf orangefarbenen Klötzen für fünf, damit die orangefarbenen Hebebänder lesbar bleiben, wenn sie auf dem leeren Deck liegen, mit den zwei Fugen, durch die die Hebebänder laufen; Querhölzer als eine dunkle Lage; Scheibe und Schraubenkopf sind ein rostiger Punkt; drei Kreideflecken und sechs Fettläufer."),
                      ("Pinstripe, steel link, strap seal, motor cable, grip of the knob, flange holes, brackets, splits in the wood.", "Zierlinie, Stahlring, Plombe, Motorkabel, Griff des Knebels, Flanschlöcher, Halter, Risse im Holz.")),
            decisions(("Hollow hat, open cage with the paddle wheel inside, open curb: every hollow of the fan stays readable in the round.", "Hohler Hut, offener Korb mit dem Schaufelrad darin, offener Sockel: jeder Hohlraum des Ventilators bleibt räumlich lesbar."),
                      ("Hat shell 20 mm, curb liner 20 mm, flange 20 mm high, chalk patches 20 mm proud, straps 12 mm thick.", "Hutschale 20 mm, Innenhaut des Sockels 20 mm, Flansch 20 mm hoch, Kreideflecken 20 mm erhaben, Bänder 12 mm dick."),
                      ("Brackets merged into the flared top plate, hub and shaft are one spindle.", "Halter in der ausgestellten Tragplatte aufgegangen, Nabe und Welle sind eine Spindel."),
                      ("Strap under the deck, steel link, seal, cable to the motor.", "Band unter dem Deck, Stahlring, Plombe, Kabel zum Motor.")))


def s200():
    f = Fig(SLUG, FOLDER, 200, pen=.1)
    for j, x in enumerate((-.35, 0, .35), 1):
        box(f, f"foot-{j}", PAL, x - .05, x + .05, 0, .092, -.3, .3, BB, WOOD)
    box(f, "deck", PAL, -.4, .4, .092, .144, -.3, .3, MU, WOOD)
    for tag, a, b in (("left", .3, .312), ("right", -.312, -.3)):
        box(f, f"strap-side-{tag}", PAL, .13, .17, .092, .15, a, b, BB, BAND, order(a - .003, .401, .15))

    tray(f, "base-tray", .2975, .14, .144, .19, CR, order(-.2976, .2976, .19), 16)
    rotor(f, "wheel-shroud", [(-.02, .19), (.02, .2)], MU, (2.206, .206, .262), hollow=[(.02, .11), (-.02, .11)])
    vanes(f, 5, .14, .269, .345, .058, .023, 28, (2.2, .2, .35))
    rotor(f, "wheel-shaft", [(.09, .19), (.13, .05), (.15, .05)], BB, (2.05, .05, .36))
    wires(f, 8, 22.5, .272, .19, .39, .018)
    disc(f, "top-plate", UNIT, [(.376, .3), (.41, .335)], BB, GALV, (2.298, .298, .41))
    disc(f, "motor", UNIT, [(.41, .085), (.56, .075)], BB, MOTOR, (2.08, .08, .56))

    disc(f, "cowl", UNIT, [(.39, .362), (.44, .334), (.532, .236), (.594, .13), (.624, 0)], TE, ALU, (2.375, .375, .624), hollow=[(.588, 0), (.564, .112), (.508, .21), (.426, .296), (.39, .32)])
    disc(f, "cowl-rim", UNIT, [(.344, .375), (.392, .375)], MU, ALU, (2.376, .376, .6), hollow=[(.392, .325), (.344, .338)])
    patch(f, "chalk-patch-1", -116, .262, .508, 48, .108, .066, .034, CR)
    patch(f, "chalk-patch-2", 36, .262, .508, 48, .1, .064, .034, CR)

    box(f, "switch-box", UNIT, .2975, .352, .144, .304, -.047, .047, MU, CASE, order(-.0451, .352, .304))
    f.run("switch-knob", UNIT, [(.352, .24, .038, .038, 2), (.3855, .24, .03, .03, 2)], BB, CASE, order(-.038, .3855, .28))

    frame(f, "curb-flange", CURB, CX, .42, .235, 0, .04, MU, GALV, order(-.42, CX + .42, .04))
    frame(f, "curb-wall", CURB, CX, .293, .262, .04, .35, TE, GALV, order(-.293, CX + .293, .35))
    frame(f, "curb-liner", CURB, CX, .262, .235, .04, .35, BB, GALV, order(-.262, CX + .262, .351))
    frame(f, "curb-timber", CURB, CX, .2931, .235, .35, .4, OR, WOOD, order(-.2931, CX + .2931, .4))

    sling(f, (.306, .136), [(.306, .132), (.342, .338), (.342, .398), (.298, .454), (.17, .55), (.13, .56)], .021, .01)
    for tag in ("left", "right"):
        eye(f, tag, [(-.128, 0), (-.09, .124), (0, .232), (.09, .124), (.128, 0)], .021, .01)
    strap(f, [(.146, .306), (.344, .36), (.396, .356), (.448, .32), (.536, .225), (.572, .186), (.596, .1), (.609, 0)], .02, .01)
    f.write(decisions(("The sign: teal saucer with a mustard rim, black pegs around an orange wheel, black strap and orange slings, an open teal curb with an orange rim.", "Das Zeichen: petrolfarbene Untertasse mit senfgelbem Rand, schwarze Stäbe um ein orangefarbenes Rad, schwarzes Stahlband und orangefarbene Schlingen, ein offener petrolfarbener Sockel mit orangefarbenem Rand."),
                      ("Guard pegs 36 mm instead of 4 mm, strap 40 mm and lifting straps 42 mm wide, plate 46 mm high, rim 48 mm, curb flange 40 mm and wall 58 mm thick, chalk patches 0.2 m. Pen 0.1 mm.", "Korbstäbe 36 mm statt 4 mm, Stahlband 40 mm und Hebebänder 42 mm breit, Platte 46 mm hoch, Rand 48 mm, Sockelflansch 40 mm und Wand 58 mm dick, Kreideflecken 0,2 m. Stift 0,1 mm."),
                      ("Pallet as one mustard deck on three black feet rows, on which the orange slings stay readable; the cage is eight pegs without hoops; five broad paddles; switch and bracket are one block with a black knob; two chalk patches are the trace of use.", "Palette als ein senfgelbes Deck auf drei schwarzen Fußreihen, auf dem die orangefarbenen Schlingen lesbar bleiben; der Korb ist acht Stäbe ohne Reifen; fünf breite Schaufeln; Schalter und Blech sind ein Block mit schwarzem Knebel; zwei Kreideflecken sind die Gebrauchsspur."),
                      ("Hoops, posts, nozzle, screws, cables, dropping, grease runs, curb laps.", "Reifen, Stützen, Düse, Schrauben, Kabel, Klecks, Fettläufer, Blechstöße des Sockels.")),
            decisions(("Hollow hat on eight pegs, the wheel free inside, the curb an open square ring.", "Hohler Hut auf acht Stäben, das Rad frei darin, der Sockel ein offener quadratischer Ring."),
                      ("Hat shell 36 mm, curb wall 58 mm, straps 20 mm thick, patches 34 mm proud.", "Hutschale 36 mm, Sockelwand 58 mm, Bänder 20 mm dick, Flecken 34 mm erhaben."),
                      ("Hub, back plate and shaft are one dark cone above the paddles.", "Nabe, Rückscheibe und Welle sind ein dunkler Kegel über den Schaufeln."),
                      ("Brackets, posts, strap under the deck.", "Halter, Stützen, Band unter dem Deck.")))


def s500():
    f = Fig(SLUG, FOLDER, 500, pen=.1)
    box(f, "pallet", PAL, -.4, .4, 0, .144, -.3, .3, MU, WOOD)
    disc(f, "base", UNIT, [(.144, .2975), (.19, .2975)], BB, GALV, (2.2976, .2976, .19))
    f.stack("wheel", WHEEL, [(.19, 0, .185, .185, 2), (.37, 0, .2, .2, 2)], MU, GALV, (2.2, .2, .36))
    wires(f, 4, 0, .254, .17, .37, .043)
    disc(f, "cowl", UNIT, [(.36, .375), (.405, .375), (.489, .29), (.58, .16), (.624, .03)], TE, ALU, (2.375, .375, .624))
    box(f, "switch", UNIT, .29, .39, .15, .3, -.05, .05, OR, CASE, order(-.05, .39, .3))
    frame(f, "curb-flange", CURB, CX, .42, .2, 0, .08, MU, GALV, order(-.42, CX + .42, .08))
    frame(f, "curb-wall", CURB, CX, .285, .24, .08, .32, TE, GALV, order(-.285, CX + .285, .32))
    frame(f, "curb-liner", CURB, CX, .24, .2, .08, .32, BB, GALV, order(-.24, CX + .24, .321))
    frame(f, "curb-timber", CURB, CX, .2851, .2, .32, .4, OR, WOOD, order(-.2851, CX + .2851, .4))
    for tag in ("left", "right"):
        eye(f, tag, [(-.12, .0), (0, .21), (.12, 0)], .04, .02)
    strap(f, [(.144, .315), (.35, .364), (.4, .36), (.5, .286), (.582, .13), (.605, 0)], .04, .018)
    f.write(decisions(("Three masses: mustard pallet, teal saucer on black pegs with a mustard wheel between them, open teal curb with an orange rim on a mustard flange.", "Drei Massen: senfgelbe Palette, petrolfarbene Untertasse auf schwarzen Stäben mit senfgelbem Rad dazwischen, offener petrolfarbener Sockel mit orangefarbenem Rand auf senfgelbem Flansch."),
                      ("Strap and lifting eyes 80 mm wide, pegs 86 mm, curb wall 85 mm, flange 80 mm high, switch 100 mm; the outer sizes stay as built. Pen 0.1 mm.", "Stahlband und Hebeschlaufen 80 mm breit, Stäbe 86 mm, Sockelwand 85 mm, Flansch 80 mm hoch, Schalter 100 mm; die Außenmaße bleiben wie gebaut. Stift 0,1 mm."),
                      ("Pallet as one mustard block that carries the orange eyes, cage as four pegs, wheel as one drum, base as a round disc; of each lifting strap only the eye stays, because it folds up alone.", "Palette als ein senfgelber Block, der die orangefarbenen Schlaufen trägt, Korb als vier Stäbe, Rad als eine Trommel, Grundplatte als runde Scheibe; von jedem Hebeband bleibt nur die Schlaufe, weil sie sich allein aufstellt."),
                      ("Rim, chalk patches, paddles, legs of the lifting straps, knob.", "Rand, Kreideflecken, Schaufeln, Stränge der Hebebänder, Knebel.")),
            decisions(("Full hat on four pegs around the drum of the wheel; the curb stays an open ring.", "Voller Hut auf vier Stäben um die Radtrommel; der Sockel bleibt ein offener Ring."),
                      ("Strap 36 mm and eyes 40 mm thick, so that they stand out from the hat.", "Stahlband 36 mm und Schlaufen 40 mm dick, damit sie sich vom Hut abheben."),
                      ("The hat is a solid body, motor and top plate are inside it.", "Der Hut ist ein Vollkörper, Motor und Tragplatte liegen darin."),
                      ("Hollow of the hat, inlet, posts.", "Hohlraum des Hutes, Einlass, Stützen.")))


for scale in (s50, s100, s200, s500):
    scale()
