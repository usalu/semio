"""🎶️ Retro: used Highland bagpipes laid out on the dealer's shelf, every scale drawn for itself.

@see ../style-notes-retro.md
@see ../reports/used-bagpipes.md
"""
import sys
from pathlib import Path
K = Path(__file__).resolve().parents[1]
T2 = next(K.parents[2].glob("*11/*30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES"))
sys.path.insert(0, str(next(T2.glob("*retro/retro_c_kit.py")).parent))
import retro_c_kit as kit, own
from retro_c_kit import Fig, arc, blob, decisions
kit.STUDY = next(K.glob("*generated")) / "retro" / "study"
kit.CREATED = "2026-12-24"

SLUG, FOLDER = "used-bagpipes", "🪑️objects/used-bagpipes"
COVER, BALD, HIDE, WOOD, NICKEL, IVORY, WOOL, PLASTIC = "tartan-cover", "tartan-worn", "leather", "blackwood", "nickel-silver", "imitation-ivory", "cord-wool", "plastic-black"
OR, MU, TE, BB, CR = "burnt-orange-flat", "mustard-flat", "teal-flat", "brown-black", "cream"
BAG, CHEEK, CH, BP = "bag", "cheek-outer", "chanter", "blowpipe"
MID, MIDT, OUT, OUTT, BASS, BASM, BAST = "drones", "drones-top", "tenor-outer", "tenor-outer-top", "bass", "bass-mid", "bass-top"
REST = {BAG: (2.91, .262, .080), CHEEK: (2.911, .263, .081), CH: (2.63, .42, .060), BP: (3.20, .212, .065), MID: (3.222, -.030, .060), MIDT: (3.404, -.028, .061), OUT: (3.218, .050, .060), OUTT: (3.389, .107, .061), BASS: (3.257, -.100, .060), BASM: (3.465, -.105, .061), BAST: (3.761, -.110, .062), "tassel-a": (3.24, -.130, .025), "tassel-b": (3.241, -.150, .026)}
NOTES = {"en": "Retro rendition drawn by hand for each scale on the rig of the used Highland bagpipes: a teal bean of a bag with burnt-orange plaid bands and a mustard sawtooth fringe, brown-black lathe-turned pipes with cream or teal collars and mustard ferrules, bells with a teal throat, one burnt-orange cord across the fan of drones.", "de": "Retro-Fassung, für jeden Massstab von Hand auf dem Rig des gebrauchten Dudelsacks gezeichnet: ein petrolfarbener Bohnensack mit gebranntorangen Karobändern und senfgelben Zackenfransen, braunschwarze gedrechselte Pfeifen mit cremefarbenen oder petrolfarbenen Wülsten und senfgelben Zwingen, Becher mit petrolfarbenem Schlund, eine gebranntorange Kordel quer über den Fächer der Bordune."}


def at(bone, level):
    """🧭️ Paint order at rest of a part: the place of its bone in elevation, front and plan plus its level on that bone, one number or one per view."""
    e, f, p = REST[bone]
    a, b, c = level if isinstance(level, tuple) else (level,) * 3
    return (e + .0004 * a, f + .0004 * b, p + .0001 * c)


def turn(f, id, bone, profile, ink, material, level, role="body"):
    """🏺️ A solid turned part: half profile (along, radius) closed to the axis."""
    f.turned(id, bone, [(profile[0][0], 0)] + profile + [(profile[-1][0], 0)], ink, material, at(bone, level), role=role)


def cup(f, id, bone, outer, inner, ink, material, level):
    """🔔️ A hollow turned part: outer half profile and the inner one back; the drawing takes the outer one."""
    f.turned(id, bone, [(outer[0][0], 0)] + outer + [(outer[-1][0], 0)], ink, material, at(bone, level), d3=False)
    f.turned(id, bone, outer + inner, ink, material, 0, views=())


def throat(f, id, bone, skin, end, r, ink, level=9):
    """👄️ The lining of a bell: a thin skin in the body, the disc of the mouth in the drawing."""
    f.turned(id, bone, [(end - .0008, 0), (end - .0008, r), (end, r), (end, 0)], ink, WOOD, at(bone, level), d3=False)
    f.turned(id, bone, skin, ink, WOOD, 0, views=())


def bead(f, id, bone, a, b, r, neck, ink, material, level, role="body"):
    """💍️ A swelling collar between a and b: lathe bead of radius r over a neck."""
    turn(f, id, bone, [(a, neck), (a + .16 * (b - a), r * .92), (a + .5 * (b - a), r), (a + .84 * (b - a), r * .92), (b, neck)], ink, material, level, role)


def hose(f, id, bone, a, b, r, ink, material, level):
    turn(f, id, bone, [(a, r), (b, r)], ink, material, level)


def sack(f, id, rows, ink, level, side=None, share=0):
    """🎈️ One layer of the bag, rows of (along, half depth, half width, aside); the air carries it out by its share of the way of a cheek."""
    sections = [{"at": [u, 0, c], "rx": round(d, 5), "ry": round(w, 5), "exponent": 2.4, "rotation": [.5, .5, .5, .5]} for u, d, w, c in rows]
    weights = {"weights": [{"bone": f"cheek-{side}", "weight": share}] + ([{"bone": BAG, "weight": round(1 - share, 3)}] if share < 1 else [])} if side else {}
    f.shape(kit.VIEWS, {**f.base(id, BAG, ink, at(BAG, level)), "kind": "loft", "sections": sections, **weights})
    f.solid(id, "loft", BAG, ink, COVER, "body", {"sections": sections, "capStart": True, "capEnd": True, **weights})


def cut(rows, u):
    """🔪️ Half depth, half width and lateral place of a layer at one station."""
    for p, q in zip(rows, rows[1:]):
        if p[0] <= u <= q[0]:
            t = (u - p[0]) / (q[0] - p[0])
            return [a + (b - a) * t for a, b in zip(p[1:], q[1:])]


def layers(f, core, puffs):
    """🫁️ The bag: its core and on either side the layers that the air carries out, as (share, rows)."""
    sack(f, "bag", core, TE, 0)
    for side in ("outer", "inner"):
        for share, rows in puffs:
            sack(f, f"puff-{side}-{round(share * 100)}", rows, TE, -3 + share, side, share)


def plaid(f, tag, u, half, ink, core, puffs, level):
    """🧣️ One band of the plaid round the bag and round every layer that the air carries out."""
    def hoop(id, rows, side=None, share=0):
        ends = [cut(rows, v) for v in (u - half, u, u + half)]
        sack(f, id, [(v, d + .0008, w + .0010, c) for v, (d, w, c) in zip((u - half, u, u + half), ends)], ink, level, side, share)
    hoop(f"plaid-{tag}", core)
    for side in ("outer", "inner"):
        for share, rows in puffs:
            hoop(f"plaid-{tag}-{side}-{round(share * 100)}", rows, side, share)


def swan(f, rows):
    """🦢️ The neck of the bag, rows of (along, aside, height, radius)."""
    f.path("neck", BAG, [(u, y, .213 + w, r) for u, w, y, r in rows], TE, COVER, at(BAG, .5))


def patch(f, id, outline, v0, v1, ink, level):
    f.board(id, CHEEK, outline, v0, v1, ink, BALD, at(CHEEK, level))


def fringe(f, tag, outline, ink):
    f.board(f"fringe-{tag}", BAG, outline, -.040, -.030, ink, COVER, (2.60, .055, .010))


def cord(f, rows, r):
    """🪢️ The garland through the three drones, rows of (along the middle drone, across the fan)."""
    f.path("cord", MID, [(-.060 + w, .030, .123 - u, r) for u, w in rows], OR, WOOL, (3.2485, -.112, .035))


def s50():
    f = Fig(SLUG, FOLDER, 50, pen=.13)
    core = [(-.310, .012, .030, 0), (-.301, .024, .064, 0), (-.280, .034, .096, 0), (-.240, .0385, .117, 0), (-.170, .0392, .127, 0), (-.080, .0392, .128, 0), (.010, .0392, .119, .002), (.080, .039, .100, .013), (.135, .0382, .078, .030), (.180, .0365, .057, .050), (.212, .033, .041, .074)]
    puffs = [(.33, [(-.306, .008, .026, 0), (-.298, .019, .052, 0), (-.278, .031, .090, 0), (-.240, .0365, .113, 0), (-.170, .0375, .123, 0), (-.080, .0375, .124, 0), (.010, .0375, .115, .002), (.080, .037, .095, .013), (.135, .035, .071, .030), (.180, .024, .047, .050), (.205, .014, .030, .068)]),
             (.67, [(-.290, .009, .032, 0), (-.275, .022, .066, 0), (-.240, .0355, .101, 0), (-.170, .0375, .115, 0), (-.080, .0375, .116, 0), (.010, .0375, .107, .002), (.080, .036, .085, .013), (.135, .024, .057, .030), (.170, .010, .032, .044)]),
             (1, [(-.262, .010, .032, 0), (-.235, .024, .070, 0), (-.170, .037, .090, 0), (-.080, .0375, .094, 0), (.010, .036, .085, .002), (.080, .024, .060, .013), (.115, .010, .032, .023)])]
    layers(f, core, puffs)
    swan(f, [(.140, .034, .040, .0385), (.188, .058, .040, .0385), (.222, .090, .039, .0372), (.243, .122, .0375, .0352), (.2495, .136, .0370, .0345)])
    for tag, u in [("tail", -.215), ("middle", -.090), ("neck", .035)]:
        plaid(f, tag, u, .015, OR, core, puffs, (2, -9, 2))
    for tag, u in [("thin-1", -.1525), ("thin-2", -.0275)]:
        plaid(f, tag, u, .005, MU, core, puffs, (2, -9, 2))
    f.limb("sett-core", BAG, [(-.286, .0315, .002, .006, 4), (-.240, .0378, .002, .006, 4), (-.170, .0385, .002, .006, 4), (.080, .0383, .002, .006, 4), (.150, .0370, .002, .006, 4), (.180, .0355, .002, .006, 4)], MU, COVER, at(BAG, 3))
    f.limb("sett-cheek", CHEEK, [(-.250, .0160, .003, .006, 4), (-.235, .0235, .003, .006, 4), (-.170, .0375, .003, .006, 4), (-.080, .0380, .003, .006, 4), (.010, .0365, .003, .006, 4), (.080, .0235, .003, .006, 4), (.105, .0140, .003, .006, 4)], MU, COVER, at(CHEEK, 3))
    patch(f, "worn-patch", blob([(-.190, -.008), (-.150, -.044), (-.092, -.053), (-.036, -.040), (-.014, .004), (-.036, .040), (-.080, .030), (-.122, .036), (-.166, .038)], n=4), .034, .0412, MU, 5)
    patch(f, "bald-patch", blob([(-.172, -.006), (-.142, -.032), (-.092, -.039), (-.046, -.028), (-.029, .004), (-.044, .024), (-.082, .015), (-.122, .022), (-.156, .023)], n=4), .036, .0422, CR, 6)
    fringe(f, "tail", [(-.244, .070), (-.244, .148), (-.231, .163), (-.218, .147), (-.203, .163), (-.188, .147), (-.173, .163), (-.158, .147), (-.143, .163), (-.128, .147), (-.119, .158), (-.113, .118), (-.106, .070)], MU)
    fringe(f, "neck", [(-.070, .070), (-.066, .121), (-.055, .147), (-.044, .163), (-.031, .147), (-.016, .163), (-.001, .147), (.014, .163), (.029, .147), (.044, .163), (.060, .147), (.060, .070)], MU)
    f.path("neck-collar", BAG, [(.2475, .037, .3455, .0368), (.2545, .036, .3620, .0358), (.2645, .033, .3870, .0315)], OR, HIDE, at(BAG, (-6, 4, -6)))
    f.path("neck-lashing", BAG, [(.2535, .0365, .3595, .0365), (.2577, .036, .3695, .0360)], BB, HIDE, at(BAG, (-5, 5, -5)))

    turn(f, "chanter-stock", CH, [(-.045, .0170), (.030, .0185)], BB, WOOD, 0)
    turn(f, "chanter-body", CH, [(.044, .0125), (.053, .0190), (.066, .0208), (.080, .0165), (.095, .0108), (.240, .0112), (.350, .0135), (.386, .0180), (.409, .0245)], BB, WOOD, 1)
    hose(f, "chanter-ferrule", CH, .027, .048, .0228, MU, NICKEL, 3)
    cup(f, "chanter-sole", CH, [(.408, .0275), (.411, .0300), (.418, .0300), (.420, .0285)], [(.420, .0130), (.408, .0130)], MU, IVORY, (-2, 5, -2))
    throat(f, "chanter-bore", CH, [(.4085, 0), (.4085, .0128), (.4100, .0128), (.4100, 0)], .4202, .0125, BB, (-3, 9, -3))
    for i, u in enumerate([.183, .245, .307]):
        hose(f, f"worn-ring-{i + 1}", CH, u - .005, u + .005, [.0118, .0121, .0133][i], OR, WOOD, 2)
    for i, (u, v) in enumerate([(.138, .0121), (.168, .0122), (.198, .0122), (.228, .0123), (.262, .0127), (.292, .0133), (.322, .0139)]):
        f.board(f"finger-hole-{i + 1}", CH, arc(u, 0, .0062, .0062, n=10), v - .004, v, CR, WOOD, at(CH, (5, -2, 5)))
    f.board("thumb-hole", CH, arc(.122, 0, .0062, .0062, n=10), -.0121, -.008, CR, WOOD, at(CH, (5, 5, -2)))

    turn(f, "blowpipe-stock", BP, [(0, .0165), (.090, .0180)], BB, WOOD, 0)
    turn(f, "blowpipe-tube", BP, [(.126, .0140), (.160, .0112), (.250, .0105), (.322, .0112)], BB, WOOD, 1)
    hose(f, "blowpipe-ferrule", BP, .088, .110, .0225, MU, NICKEL, 3)
    bead(f, "blowpipe-mount", BP, .109, .133, .0272, .0145, CR, IVORY, 4, "detail")
    turn(f, "blowpipe-tape", BP, [(.168, .0135), (.171, .0168), (.188, .0152), (.197, .0168), (.216, .0160), (.220, .0125)], OR, PLASTIC, 5)
    turn(f, "mouthpiece", BP, [(.334, .0080), (.350, .0098), (.376, .0068), (.390, .0066)], BB, PLASTIC, 6)
    hose(f, "blowpipe-tip", BP, .318, .337, .0115, MU, NICKEL, 7)

    for b, t in [(MID, MIDT), (OUT, OUTT)]:
        turn(f, f"{b}-stock", b, [(-.030, .0165), (.088, .0182)], BB, WOOD, 0)
        turn(f, f"{b}-bottom", b, [(.128, .0150), (.165, .0118), (.262, .0118)], BB, WOOD, 1)
        hose(f, f"{b}-pin", b, .270, .338, .0092, OR, WOOD, 0)
        hose(f, f"{b}-ferrule", b, .086, .109, .0228, MU, NICKEL, 3)
        bead(f, f"{b}-mount", b, .108, .134, .0278, .0150, CR, IVORY, 4, "detail")
        hose(f, f"{b}-waist", b, .258, .277, .0168, MU, NICKEL, 3)
        hose(f, f"{t}-ferrule", t, 0, .019, .0188, MU, NICKEL, 3)
        bead(f, f"{t}-mount", t, .018, .043, .0278, .0150, CR, IVORY, 4, "detail")
        turn(f, f"{t}-joint", t, [(.040, .0150), (.085, .0118), (.152, .0135)], BB, WOOD, 0)
        turn(f, f"{t}-knot", t, [(.043, .0140), (.0465, .0198), (.0505, .0165), (.0545, .0198), (.058, .0140)], OR, WOOL, 3)
    cup(f, "drones-bell", MIDT, [(.150, .0135), (.176, .0172), (.197, .0240), (.212, .0282), (.223, .0288)], [(.223, .0245), (.206, .0205), (.186, .0125)], BB, WOOD, 5)
    throat(f, "drones-throat", MIDT, [(.186, .0120), (.206, .0200), (.2315, .0238), (.2315, .0222), (.208, .0184), (.188, .0100)], .2322, .0230, TE)
    cup(f, "drones-cap", MIDT, [(.220, .0290), (.223, .0300), (.232, .0300)], [(.232, .0240), (.220, .0240)], MU, IVORY, 6)
    cup(f, "tenor-outer-bell", OUTT, [(.150, .0135), (.176, .0172), (.197, .0240), (.211, .0278), (.215, .0290), (.222, .0278)], [(.222, .0236), (.211, .0224), (.206, .0205), (.186, .0125)], BB, WOOD, 5)
    throat(f, "tenor-outer-throat", OUTT, [(.186, .0120), (.206, .0200), (.2212, .0232), (.2212, .0216), (.208, .0184), (.188, .0100)], .2222, .0226, TE)

    turn(f, "bass-stock", BASS, [(-.030, .0170), (.098, .0186)], BB, WOOD, 0)
    turn(f, "bass-bottom", BASS, [(.138, .0155), (.180, .0122), (.292, .0122)], BB, WOOD, 1)
    hose(f, "bass-pin", BASS, .300, .368, .0095, OR, WOOD, 0)
    hose(f, "bass-ferrule", BASS, .096, .119, .0232, MU, NICKEL, 3)
    bead(f, "bass-mount", BASS, .118, .145, .0285, .0155, CR, IVORY, 4, "detail")
    hose(f, "bass-waist", BASS, .287, .307, .0172, MU, NICKEL, 3)
    hose(f, "bass-mid-ferrule", BASM, 0, .020, .0192, MU, NICKEL, 3)
    bead(f, "bass-mid-mount", BASM, .019, .045, .0285, .0155, CR, IVORY, 4, "detail")
    turn(f, "bass-mid-joint", BASM, [(.042, .0155), (.095, .0122), (.230, .0126)], BB, WOOD, 0)
    turn(f, "bass-knot", BASM, [(.045, .0145), (.0485, .0202), (.0525, .0168), (.0565, .0202), (.060, .0145)], OR, WOOL, 3)
    hose(f, "bass-mid-waist", BASM, .226, .247, .0172, MU, NICKEL, 3)
    hose(f, "bass-mid-pin", BASM, .240, .312, .0095, OR, WOOD, 0)
    hose(f, "bass-top-ferrule", BAST, 0, .020, .0192, MU, NICKEL, 3)
    bead(f, "bass-top-mount", BAST, .019, .045, .0285, .0155, CR, IVORY, 4, "detail")
    turn(f, "bass-top-joint", BAST, [(.042, .0155), (.095, .0122), (.205, .0142)], BB, WOOD, 0)
    cup(f, "bass-bell", BAST, [(.203, .0142), (.234, .0182), (.260, .0252), (.277, .0286), (.291, .0290)], [(.291, .0248), (.270, .0210), (.246, .0130)], BB, WOOD, 5)
    throat(f, "bass-throat", BAST, [(.246, .0125), (.270, .0205), (.2995, .0240), (.2995, .0224), (.272, .0189), (.248, .0105)], .3002, .0232, TE)
    cup(f, "bass-cap", BAST, [(.287, .0290), (.290, .0300), (.300, .0300)], [(.300, .0242), (.287, .0242)], MU, IVORY, 6)

    cord(f, [(.346, .1135), (.333, .092), (.328, .058), (.334, .026), (.347, 0), (.337, -.026), (.335, -.062), (.350, -.096), (.373, -.1235)], .0050)
    for tag, (a, b, c) in {"a": (.198, .222, .300), "b": (.174, .198, .270)}.items():
        t = f"tassel-{tag}"
        f.limb(f"{t}-cord", t, [(0, 0, .005, .005, 2), (a + .004, 0, .005, .005, 2)], OR, WOOL, at(t, 0))
        f.limb(f"{t}-skirt", t, [(b - .006, 0, .0070, .0085, 3), (b + .020, 0, .0100, .0150, 3), (c, 0, .0122, .0245, 3)], OR, WOOL, at(t, 1))
        turn(f, f"{t}-knot", t, [(a, .0060), (a + .005, .0118), (a + .016, .0118), (b, .0070)], MU, WOOL, 2)
    drawn = decisions(
        ("A teal bean with burnt-orange and mustard plaid, a swan neck, brown-black lathe pipes in the rhythm mustard, cream, black, and one burnt-orange cord slung through the fan of three drones.", "Eine petrolfarbene Bohne mit gebranntorangem und senfgelbem Karo, ein Schwanenhals, braunschwarze gedrechselte Pfeifen im Takt Senf, Creme, Schwarz und eine gebranntorange Kordel durch den Fächer der drei Bordune."),
        ("Collars 54 to 57 mm instead of 43 mm across, ferrules 45 mm instead of 38 mm, joints waisted to 24 mm, tassels as 49 mm wedges; bells and sole keep 60 mm, so everything lies on the shelf.", "Wülste 54 bis 57 mm statt 43 mm breit, Zwingen 45 mm statt 38 mm, Rohre auf 24 mm tailliert, Quasten als 49 mm breite Keile; Becher und Sohle behalten 60 mm, damit alles auf dem Brett liegt."),
        ("The sett is three broad and two thin bands and one long line. Traces: the faded patch with its bald middle on the arm side, the torn gap in the sawtooth fringe, the dark bare rim where the outer tenor lost its cap, the tape on the blowpipe, three worn rings between the finger holes.", "Das Karo sind drei breite und zwei schmale Bänder und eine lange Linie. Spuren: die verblichene Stelle mit kahler Mitte auf der Armseite, die ausgerissene Lücke in den Zackenfransen, der dunkle blosse Rand am äusseren Tenor ohne Ringkappe, das Band am Anblasrohr, drei Abriebringe zwischen den Grifflöchern."),
        ("The combing of the joints and the cord ends.", "Die Kammrillen der Rohre und die Kordelenden."))
    modelled = decisions(
        ("The cut-out in the round: a soft bag that swells evenly and pipes turned on the lathe, in flat spot colours.", "Der Scherenschnitt in rund: ein weicher Sack, der gleichmässig anschwillt, und gedrechselte Pfeifen in flachen Schmuckfarben."),
        ("The same numbers as in the drawing; bag 78 mm thick when empty and 185 mm when blown.", "Dieselben Zahlen wie in der Zeichnung; Sack leer 78 mm und geblasen 185 mm dick."),
        ("Three layers a side carry the bag and its plaid outwards with the air. Bells and sole are hollow with a teal lining and a dark bore.", "Drei Schichten je Seite tragen Sack und Karo mit der Luft nach aussen. Becher und Sohle sind hohl mit petrolfarbenem Futter und dunkler Bohrung."),
        ("Reeds, bores inside the joints and the back of the patch.", "Rohrblätter, Bohrungen in den Rohren und die Rückseite der kahlen Stelle."))
    f.write(drawn, modelled, NOTES)


def s100():
    f = Fig(SLUG, FOLDER, 100, pen=.1)
    core = [(-.310, .015, .036, 0), (-.288, .032, .088, 0), (-.230, .0388, .119, 0), (-.110, .0392, .128, 0), (.020, .0392, .117, .003), (.110, .0386, .088, .021), (.175, .0366, .059, .047), (.210, .033, .042, .072)]
    puffs = [(.5, [(-.300, .012, .034, 0), (-.280, .027, .074, 0), (-.230, .0368, .108, 0), (-.110, .0375, .121, 0), (.020, .0375, .109, .003), (.110, .034, .075, .021), (.180, .012, .034, .049)]),
             (1, [(-.262, .012, .036, 0), (-.225, .027, .076, 0), (-.110, .0375, .094, 0), (.020, .035, .083, .003), (.080, .024, .060, .013), (.112, .012, .036, .021)])]
    layers(f, core, puffs)
    swan(f, [(.140, .034, .040, .0385), (.200, .068, .040, .0380), (.236, .109, .0385, .0360), (.2480, .131, .0370, .0345)])
    for tag, u in [("tail", -.210), ("middle", -.085), ("neck", .040)]:
        plaid(f, tag, u, .018, OR, core, puffs, (2, -9, 2))
    f.limb("sett-core", BAG, [(-.270, .0325, .0025, .010, 4), (-.225, .0370, .0025, .010, 4), (-.110, .0378, .0025, .010, 4), (.110, .0370, .0025, .010, 4), (.178, .0350, .0025, .010, 4)], MU, COVER, at(BAG, 3))
    f.limb("sett-cheek", CHEEK, [(-.245, .0185, .003, .010, 4), (-.225, .0260, .003, .010, 4), (-.110, .0380, .003, .010, 4), (.020, .0355, .003, .010, 4), (.098, .0170, .003, .010, 4)], MU, COVER, at(CHEEK, 3))
    patch(f, "bald-patch", blob([(-.184, -.004), (-.146, -.042), (-.090, -.050), (-.030, -.034), (-.014, .008), (-.044, .036), (-.092, .024), (-.150, .036)], n=3), .034, .0422, CR, 5)
    fringe(f, "tail", [(-.244, .070), (-.244, .146), (-.225, .163), (-.203, .143), (-.181, .163), (-.159, .143), (-.138, .163), (-.118, .143), (-.110, .070)], MU)
    fringe(f, "neck", [(-.066, .070), (-.060, .140), (-.040, .163), (-.018, .143), (.004, .163), (.024, .143), (.044, .163), (.060, .146), (.060, .070)], MU)
    f.path("neck-collar", BAG, [(.2450, .037, .3400, .0372), (.2540, .036, .3610, .0360), (.2660, .033, .3900, .0320)], OR, HIDE, at(BAG, (-6, 4, -6)))

    turn(f, "chanter-stock", CH, [(-.045, .0170), (.030, .0190)], BB, WOOD, 0)
    turn(f, "chanter-body", CH, [(.046, .0140), (.062, .0212), (.088, .0130), (.230, .0122), (.345, .0142), (.398, .0230)], BB, WOOD, 1)
    hose(f, "chanter-ferrule", CH, .022, .052, .0240, MU, NICKEL, 3)
    cup(f, "chanter-sole", CH, [(.392, .0250), (.402, .0300), (.420, .0300)], [(.420, .0150), (.392, .0150)], MU, IVORY, (-2, 5, -2))
    throat(f, "chanter-bore", CH, [(.3985, 0), (.3985, .0148), (.4010, .0148), (.4010, 0)], .4204, .0145, BB, (-3, 9, -3))
    hose(f, "worn-ring", CH, .226, .256, .0137, OR, WOOD, 2)
    for i, (u, v) in enumerate([(.140, .0146), (.190, .0140), (.300, .0152)]):
        f.board(f"finger-hole-{i + 1}", CH, arc(u, 0, .0150, .0085, n=12), v - .006, v, CR, WOOD, at(CH, (5, -2, 5)))

    turn(f, "blowpipe-stock", BP, [(0, .0165), (.086, .0190)], BB, WOOD, 0)
    turn(f, "blowpipe-tube", BP, [(.136, .0145), (.180, .0118), (.300, .0115), (.352, .0104), (.390, .0066)], BB, WOOD, 1)
    hose(f, "blowpipe-ferrule", BP, .082, .112, .0238, MU, NICKEL, 3)
    bead(f, "blowpipe-mount", BP, .110, .140, .0290, .0170, TE, IVORY, 4)
    hose(f, "blowpipe-tape", BP, .182, .224, .0180, OR, PLASTIC, 5)

    for b, t in [(MID, MIDT), (OUT, OUTT)]:
        turn(f, f"{b}-stock", b, [(-.030, .0170), (.084, .0190)], BB, WOOD, 0)
        turn(f, f"{b}-bottom", b, [(.136, .0145), (.190, .0118), (.270, .0118)], BB, WOOD, 1)
        hose(f, f"{b}-ferrule", b, .080, .110, .0240, MU, NICKEL, 3)
        bead(f, f"{b}-mount", b, .108, .140, .0292, .0175, TE, IVORY, 4)
        hose(f, f"{b}-waist", b, .262, .297, .0180, MU, NICKEL, 3)
        bead(f, f"{t}-mount", t, 0, .033, .0292, .0175, TE, IVORY, 4)
        hose(f, f"{t}-knot", t, .032, .062, .0210, OR, WOOL, 3)
        turn(f, f"{t}-joint", t, [(.056, .0148), (.100, .0120), (.150, .0138)], BB, WOOD, 0)
    cup(f, "drones-bell", MIDT, [(.148, .0138), (.180, .0190), (.206, .0275)], [(.206, .0215), (.186, .0130)], BB, WOOD, 5)
    throat(f, "drones-throat", MIDT, [(.184, .0118), (.206, .0208), (.2305, .0228), (.2305, .0204), (.208, .0184), (.187, .0092)], .2324, .0215, TE)
    cup(f, "drones-cap", MIDT, [(.202, .0280), (.208, .0300), (.232, .0300)], [(.232, .0230), (.202, .0212)], MU, IVORY, 6)
    cup(f, "tenor-outer-bell", OUTT, [(.148, .0138), (.176, .0190), (.194, .0262), (.204, .0290), (.222, .0290)], [(.222, .0225), (.194, .0190), (.182, .0130)], BB, WOOD, 5)
    throat(f, "tenor-outer-throat", OUTT, [(.180, .0118), (.196, .0186), (.2205, .0222), (.2205, .0198), (.198, .0162), (.183, .0092)], .2224, .0212, TE)

    turn(f, "bass-stock", BASS, [(-.030, .0170), (.094, .0192)], BB, WOOD, 0)
    turn(f, "bass-bottom", BASS, [(.146, .0150), (.205, .0122), (.300, .0122)], BB, WOOD, 1)
    hose(f, "bass-ferrule", BASS, .090, .120, .0244, MU, NICKEL, 3)
    bead(f, "bass-mount", BASS, .118, .150, .0296, .0180, TE, IVORY, 4)
    hose(f, "bass-waist", BASS, .292, .327, .0184, MU, NICKEL, 3)
    bead(f, "bass-mid-mount", BASM, 0, .033, .0296, .0180, TE, IVORY, 4)
    hose(f, "bass-knot", BASM, .032, .062, .0214, OR, WOOL, 3)
    turn(f, "bass-mid-joint", BASM, [(.056, .0150), (.110, .0122), (.244, .0126)], BB, WOOD, 0)
    hose(f, "bass-mid-waist", BASM, .237, .272, .0184, MU, NICKEL, 3)
    bead(f, "bass-top-mount", BAST, 0, .033, .0296, .0180, TE, IVORY, 4)
    turn(f, "bass-top-joint", BAST, [(.030, .0155), (.095, .0122), (.205, .0145)], BB, WOOD, 0)
    cup(f, "bass-bell", BAST, [(.203, .0145), (.240, .0200), (.272, .0282)], [(.272, .0218), (.248, .0130)], BB, WOOD, 5)
    throat(f, "bass-throat", BAST, [(.246, .0118), (.272, .0211), (.2985, .0230), (.2985, .0206), (.274, .0187), (.249, .0092)], .3004, .0218, TE)
    cup(f, "bass-cap", BAST, [(.268, .0282), (.274, .0300), (.300, .0300)], [(.300, .0232), (.268, .0214)], MU, IVORY, 6)

    cord(f, [(.343, .1130), (.328, .086), (.324, .052), (.340, 0), (.330, -.045), (.342, -.090), (.371, -.1230)], .0095)
    for tag, (b, c) in {"a": (.205, .300), "b": (.180, .270)}.items():
        t = f"tassel-{tag}"
        f.limb(f"{t}-cord", t, [(0, 0, .0095, .0095, 2), (b, 0, .0095, .0095, 2)], OR, WOOL, at(t, 0))
        f.limb(f"{t}-skirt", t, [(b - .012, 0, .0110, .0135, 3), (b + .020, 0, .0118, .0180, 3), (c, 0, .0124, .0260, 3)], MU, WOOL, at(t, 1))
    drawn = decisions(
        ("Teal bean with three burnt-orange bands and one mustard line, black pipes with teal collars between mustard ferrules, one cord with two mustard tassels.", "Petrolfarbene Bohne mit drei gebranntorangen Bändern und einer senfgelben Linie, schwarze Pfeifen mit petrolfarbenen Wülsten zwischen senfgelben Zwingen, eine Kordel mit zwei senfgelben Quasten."),
        ("Collars 30 mm long and 58 mm across, ferrules 30 mm long, caps and sole 28 to 30 mm long, joints 24 mm, cord and tassel cords 19 mm instead of 8 mm.", "Wülste 30 mm lang und 58 mm breit, Zwingen 30 mm lang, Kappen und Sohle 28 bis 30 mm lang, Rohre 24 mm, Kordel und Quastenschnüre 19 mm statt 8 mm."),
        ("Lower ferrule and tuning pin are one mustard waist, upper ferrule and collar one bead (teal instead of cream, so that the pipe does not break on the paper), tassel knot and skirt one wedge, mouthpiece and tube one taper. Seven finger holes became three, three worn rings one. The bald patch, the torn fringe, the bare rim and the tape stay.", "Untere Zwinge und Stimmzapfen sind eine senfgelbe Taille, obere Zwinge und Wulst eine Perle (petrolfarben statt creme, damit die Pfeife auf dem Papier nicht abreisst), Quastenknoten und Rock ein Keil, Mundstück und Rohr ein Kegel. Aus sieben Grifflöchern wurden drei, aus drei Abriebringen einer. Kahle Stelle, gerissene Fransen, blosser Rand und Klebeband bleiben."),
        ("Thin plaid bands, the faded edge of the patch, thumb hole, lashing of the neck, bare tuning pins.", "Schmale Karobänder, der verblichene Rand der Stelle, Daumenloch, Bindung am Hals, blosse Stimmzapfen."))
    modelled = decisions(
        ("A soft swelling bag and lathe-turned pipes with one bead per joint.", "Ein weicher, anschwellender Sack und gedrechselte Pfeifen mit einer Perle je Gelenk."),
        ("The numbers of the drawing of this scale, thickenings included.", "Die Zahlen der Zeichnung dieses Massstabs, mit den Verdickungen."),
        ("Two layers a side instead of three; bells and sole stay hollow with a lining, the dark bore of the bells is the end of the joint.", "Zwei Schichten je Seite statt drei; Becher und Sohle bleiben hohl mit Futter, die dunkle Bohrung der Becher ist das Ende des Rohrs."),
        ("Thin bands, pins, thumb hole, tassel knots.", "Schmale Bänder, Zapfen, Daumenloch, Quastenknoten."))
    f.write(drawn, modelled)


def s200():
    f = Fig(SLUG, FOLDER, 200, pen=.1)
    core = [(-.310, .019, .044, 0), (-.268, .036, .101, 0), (-.140, .0392, .127, 0), (.010, .0392, .119, .002), (.120, .0382, .083, .025), (.205, .034, .046, .066)]
    puffs = [(.5, [(-.297, .015, .042, 0), (-.262, .031, .090, 0), (-.140, .0375, .120, 0), (.010, .0375, .111, .002), (.120, .032, .070, .025), (.176, .015, .040, .048)]),
             (1, [(-.255, .015, .046, 0), (-.210, .029, .078, 0), (-.140, .0375, .092, 0), (.010, .0355, .084, .002), (.106, .015, .044, .020)])]
    layers(f, core, puffs)
    swan(f, [(.145, .036, .040, .0385), (.212, .078, .040, .0375), (.2430, .121, .0370, .0350)])
    for tag, u in [("tail", -.165), ("neck", .020)]:
        plaid(f, tag, u, .027, OR, core, puffs, (2, -9, 2))
    patch(f, "bald-patch", [(-.128, -.030), (-.092, -.056), (-.040, -.046), (-.016, -.004), (-.036, .042), (-.092, .046), (-.128, .020)], .032, .0424, CR, 5)
    fringe(f, "tail", [(-.244, .070), (-.244, .150), (-.210, .163), (-.177, .146), (-.144, .163), (-.118, .150), (-.112, .070)], OR)
    fringe(f, "neck", [(-.062, .070), (-.056, .150), (-.028, .163), (.004, .146), (.034, .163), (.060, .150), (.060, .070)], OR)
    f.path("neck-collar", BAG, [(.2400, .037, .3290, .0375), (.2540, .036, .3610, .0368), (.2665, .034, .3910, .0338)], OR, HIDE, at(BAG, (-6, 4, -6)))
    turn(f, "chanter-pipe", CH, [(-.045, .0180), (.040, .0205), (.062, .0215), (.095, .0180), (.330, .0180), (.374, .0220)], BB, WOOD, 0)
    bead(f, "chanter-mount", CH, .028, .078, .0292, .0215, TE, IVORY, 2)
    cup(f, "chanter-sole", CH, [(.366, .0220), (.386, .0300), (.420, .0300)], [(.420, .0165), (.366, .0165)], OR, IVORY, (-2, 5, -2))
    throat(f, "chanter-bore", CH, [(.3990, 0), (.3990, .0163), (.4040, .0163), (.4040, 0)], .4206, .0160, BB, (-3, 9, -3))
    f.limb("blowpipe-pipe", BP, [(0, 0, .0180, .0180, 2), (.110, 0, .0190, .0190, 2), (.250, .0020, .0180, .0180, 2), (.390, .0095, .0155, .0155, 2)], BB, WOOD, at(BP, 0))
    bead(f, "blowpipe-mount", BP, .086, .138, .0292, .0205, TE, IVORY, 2)
    for b, t in [(MID, MIDT), (OUT, OUTT)]:
        turn(f, f"{b}-pipe", b, [(-.030, .0180), (.090, .0200), (.150, .0180), (.297, .0180)], BB, WOOD, 0)
        bead(f, f"{b}-mount", b, .086, .138, .0296, .0205, TE, IVORY, 2)
        bead(f, f"{t}-mount", t, -.006, .046, .0296, .0205, TE, IVORY, 2)
    cup(f, "drones-bell", MIDT, [(.030, .0180), (.140, .0180), (.186, .0262)], [(.186, .0190), (.160, .0120)], BB, WOOD, 5)
    cup(f, "drones-cap", MIDT, [(.180, .0265), (.196, .0300), (.232, .0300)], [(.232, .0215), (.180, .0186)], OR, IVORY, 6)
    throat(f, "drones-throat", MIDT, [(.166, .0118), (.186, .0183), (.2300, .0212), (.2300, .0174), (.189, .0146), (.169, .0080)], .2326, .0205, TE)
    cup(f, "tenor-outer-bell", OUTT, [(.030, .0180), (.140, .0180), (.190, .0275), (.222, .0290)], [(.222, .0215), (.190, .0190), (.160, .0120)], BB, WOOD, 5)
    throat(f, "tenor-outer-throat", OUTT, [(.166, .0118), (.189, .0183), (.2205, .0210), (.2205, .0172), (.192, .0146), (.169, .0080)], .2226, .0205, TE)
    turn(f, "bass-pipe", BASS, [(-.030, .0180), (.098, .0200), (.160, .0180), (.327, .0180)], BB, WOOD, 0)
    bead(f, "bass-mount", BASS, .094, .146, .0298, .0205, TE, IVORY, 2)
    turn(f, "bass-mid-pipe", BASM, [(.020, .0180), (.272, .0180)], BB, WOOD, 0)
    bead(f, "bass-mid-mount", BASM, -.006, .046, .0298, .0205, TE, IVORY, 2)
    bead(f, "bass-top-mount", BAST, -.006, .046, .0298, .0205, TE, IVORY, 2)
    cup(f, "bass-bell", BAST, [(.030, .0180), (.196, .0180), (.254, .0268)], [(.254, .0190), (.226, .0120)], BB, WOOD, 5)
    cup(f, "bass-cap", BAST, [(.246, .0268), (.262, .0300), (.300, .0300)], [(.300, .0218), (.246, .0186)], OR, IVORY, 6)
    throat(f, "bass-throat", BAST, [(.232, .0118), (.254, .0183), (.2980, .0214), (.2980, .0176), (.257, .0146), (.235, .0080)], .3006, .0208, TE)
    drawn = decisions(
        ("A stencil: teal bean with two burnt-orange bands, swan neck, black pipes with teal beads, two burnt-orange caps.", "Eine Schablone: petrolfarbene Bohne mit zwei gebranntorangen Bändern, Schwanenhals, schwarze Pfeifen mit petrolfarbenen Perlen, zwei gebranntorange Kappen."),
        ("Pipes 36 mm instead of 24 to 27 mm thick, beads 52 mm long, caps and sole 52 to 54 mm long, bands 54 mm wide; the blowpipe rises by 10 mm at its tip so that it lies on the shelf.", "Pfeifen 36 mm statt 24 bis 27 mm dick, Perlen 52 mm lang, Kappen und Sohle 52 bis 54 mm lang, Bänder 54 mm breit; das Anblasrohr steigt an der Spitze um 10 mm, damit es auf dem Brett liegt."),
        ("Ferrules and collars are one bead, joints and pins one pipe, the mustard went into the burnt orange. The bald patch lies between the bands; the gap in the fringe and the missing cap of the outer tenor stay.", "Zwingen und Wülste sind eine Perle, Rohre und Zapfen eine Pfeife, das Senfgelb ging im Gebranntorange auf. Die kahle Stelle liegt zwischen den Bändern; die Lücke in den Fransen und die fehlende Kappe des äusseren Tenors bleiben."),
        ("Cord, tassels, finger holes, worn rings, tape, the long line of the sett.", "Kordel, Quasten, Grifflöcher, Abriebringe, Klebeband, die lange Linie des Karos."))
    modelled = decisions(
        ("Swelling bag, one turned pipe per moving joint, hollow bells.", "Anschwellender Sack, eine gedrechselte Pfeife je beweglichem Gelenk, hohle Becher."),
        ("The numbers of the drawing of this scale.", "Die Zahlen der Zeichnung dieses Massstabs."),
        ("Two layers a side with six stations at most; bells and sole are open rings with a teal lining or a dark floor.", "Zwei Schichten je Seite mit höchstens sechs Stationen; Becher und Sohle sind offene Ringe mit petrolfarbenem Futter oder dunklem Boden."),
        ("Everything under 50 mm that has no mass of its own.", "Alles unter 50 mm ohne eigene Masse."))
    f.write(drawn, modelled)


def s500():
    f = Fig(SLUG, FOLDER, 500, pen=.1)
    core = [(-.310, .034, .056, 0), (-.225, .0390, .114, 0), (-.060, .0392, .127, 0), (.100, .0390, .096, .018), (.205, .037, .052, .066)]
    puffs = [(.5, [(-.296, .020, .046, 0), (-.225, .0345, .096, 0), (-.060, .0375, .120, 0), (.100, .034, .084, .018), (.172, .020, .046, .046)]),
             (1, [(-.246, .020, .052, 0), (-.170, .036, .086, 0), (-.060, .0378, .092, 0), (.040, .033, .076, .006), (.106, .020, .050, .020)])]
    layers(f, core, puffs)
    swan(f, [(.150, .038, .040, .0392), (.220, .090, .040, .0390), (.262, .172, .039, .0385)])
    plaid(f, "middle", -.060, .052, OR, core, puffs, (2, -9, 2))
    f.limb("chanter-pipe", CH, [(-.015, .0090, .0385, .0385, 2), (.300, .0090, .0385, .0385, 2), (.420, .0100, .0398, .0398, 2)], BB, WOOD, at(CH, 0))
    f.limb("blowpipe-pipe", BP, [(0, 0, .0390, .0390, 2), (.390, .0330, .0385, .0385, 2)], BB, WOOD, at(BP, 0))
    f.limb("drones-pipe", MID, [(-.015, .0090, .0385, .0385, 2), (.420, .0090, .0385, .0385, 2), (.527, .0100, .0398, .0398, 2)], OR, WOOD, at(MID, 0))
    f.limb("tenor-outer-pipe", OUT, [(-.015, .0090, .0385, .0385, 2), (.420, .0090, .0385, .0385, 2), (.517, .0100, .0398, .0398, 2)], BB, WOOD, at(OUT, 0))
    f.limb("bass-pipe", BASS, [(-.015, .0090, .0385, .0385, 2), (.790, .0090, .0385, .0385, 2)], BB, WOOD, at(BASS, 0))
    f.limb("bass-cap", BASS, [(.785, .0092, .0388, .0388, 2), (.895, .0100, .0398, .0398, 2)], OR, WOOD, at(BASS, 2))
    drawn = decisions(
        ("A pictogram: a teal bean with one burnt-orange band and the swan neck, black pipes, the middle drone in burnt orange so that the fan stays readable.", "Ein Piktogramm: eine petrolfarbene Bohne mit einem gebranntorangen Band und dem Schwanenhals, schwarze Pfeifen, die mittlere Bordun in Gebranntorange, damit der Fächer lesbar bleibt."),
        ("Every pipe 77 to 80 mm thick instead of 24 to 57 mm so that it prints; the axes rise by 9 to 33 mm, so that the pipes lie on the shelf. Band 104 mm and bass cap 110 mm long.", "Jede Pfeife 77 bis 80 mm statt 24 bis 57 mm dick, damit sie druckt; die Achsen steigen um 9 bis 33 mm, damit die Pfeifen auf dem Brett liegen. Band 104 mm und Basskappe 110 mm lang."),
        ("Each pipe is one bar; the bass keeps its bright end, the outer tenor has none, as on the used instrument.", "Jede Pfeife ist ein Stab; der Bass behält sein helles Ende, der äussere Tenor hat keines, wie am gebrauchten Instrument."),
        ("Collars, ferrules, bells, fringe, bald patch, collar of the neck.", "Wülste, Zwingen, Becher, Fransen, kahle Stelle, Kragen am Hals."))
    modelled = decisions(
        ("One soft bag that still swells and five bars.", "Ein weicher Sack, der weiter anschwillt, und fünf Stäbe."),
        ("The numbers of the drawing of this scale.", "Die Zahlen der Zeichnung dieses Massstabs."),
        ("Two layers a side with five stations; the bars are closed.", "Zwei Schichten je Seite mit fünf Stationen; die Stäbe sind geschlossen."),
        ("Everything under 100 mm.", "Alles unter 100 mm."))
    f.write(drawn, modelled)


for scale in (s50, s100, s200, s500):
    scale()
