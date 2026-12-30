"""🚲️ Retro: used 16-inch children's bicycle with stabiliser wheels, every scale drawn for itself.

@see ../style-notes-retro.md
@see ../reports/used-kids-bicycle.md
"""
import math
import sys
from pathlib import Path
K = Path(__file__).resolve().parents[1]
T2 = next(K.parents[2].glob("*11/*30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES"))
sys.path.insert(0, str(next(T2.glob("*retro/retro_c_kit.py")).parent))
import retro_c_kit as kit, own
from retro_c_kit import Fig, decisions
kit.STUDY = next(K.glob("*generated")) / "retro" / "study"
kit.CREATED = "2026-12-23"

SLUG, FOLDER = "used-kids-bicycle", "🪑️objects/used-kids-bicycle"
FR, ST, WF, WR, CK = "frame", "steer", "wheel-f", "wheel-r", "crank"
PAINT, CHROME, WIRE, RUBBER, PP, PVC, VINYL, TAPE, BARE = "painted-steel", "chromed-steel", "spoke-wire", "rubber", "polypropylene", "soft-pvc", "saddle-vinyl", "cloth-tape", "bare-steel"
OR, MU, TE, BB, CR = "burnt-orange-flat", "mustard-flat", "teal-flat", "brown-black", "cream"
AXLE = {WF: .43, WR: -.3}
NOTES = {"en": "Retro rendition drawn by hand for each scale on the rig of the used children's bicycle: a teal frame of tapered tubes, a burnt-orange fork, cranks, hubs and stabiliser wheels, a mustard chain case and riser handlebar, brown-black tyres with cream rims, one cream replacement grip.", "de": "Retro-Fassung, für jeden Massstab von Hand auf dem Rig des gebrauchten Kinderfahrrads gezeichnet: ein petrolfarbener Rahmen aus verjüngten Rohren, Gabel, Kurbeln, Naben und Stützräder in Gebranntorange, Kettenkasten und Bügellenker in Senf, braunschwarze Reifen mit cremefarbenen Felgen, ein cremefarbener Ersatzgriff."}


def rank(near, ahead, top):
    """🧭️ Paint order of a part: elevation by its near (lowest lateral) face, front by its forward face, plan by its top."""
    return (3 - near, ahead, top)


def spoke(bone, i, n, r0, r1, tube):
    """☀️ Stations of spoke i of n from the hub flange to the rim, laced to alternating sides."""
    a = math.tau * i / n + .26
    return [(AXLE[bone] + r0 * math.cos(a), .2025 + r0 * math.sin(a), .014 * (-1) ** i, tube), (AXLE[bone] + r1 * math.cos(a), .2025 + r1 * math.sin(a), 0, tube)]


def s50():
    f = Fig(SLUG, FOLDER, 50, pen=.13)
    for bone in (WF, WR):
        x, tag = AXLE[bone], bone[-1]
        f.wheel(f"tyre-{tag}", bone, .2025, .17, -.0235, .0235, BB, RUBBER, rank(-.0235, x + .2025, .405))
        f.wheel(f"rim-{tag}", bone, .172, .152, -.0125, .0125, CR, CHROME, rank(-.0125, x + .172, .3745), role="detail")
        for i in range(6):
            f.path(f"spoke-{tag}-{i + 1}", bone, spoke(bone, i, 6, .02, .154, .004), MU, WIRE, rank(-.018, x + .15, .35), role="detail", slender=True)
    f.wheel("hub-f", WF, .021, 0, -.045, .045, OR, CHROME, rank(-.045, .451, .2235))
    f.wheel("hub-r", WR, .027, 0, -.034, .048, OR, CHROME, rank(-.034, -.273, .2295))
    f.wheel("axle-r", WR, .007, 0, -.088, .088, MU, CHROME, rank(-.088, -.293, .2095))
    for tag, m in [("r", -1), ("l", 1)]:
        f.path(f"chainstay-{tag}", FR, [(-.012, .215, m * .026, .011), (-.3, .2025, m * .058, .007)], TE, PAINT, rank(m * .042 - .016, -.012, .226))
        f.path(f"seatstay-{tag}", FR, [(-.062, .3946, m * .016, .009), (-.3, .2025, m * .058, .006)], TE, PAINT, rank(m * .037 - .012, -.062, .4036))
        f.path(f"stab-wheel-{tag}", FR, [(-.3, .06, m * .204 - .014, .06), (-.3, .06, m * .204 + .014, .06)], OR, PVC, rank(m * .204 - .014, -.24, .12))
        f.path(f"stab-hub-{tag}", FR, [(-.3, .06, m * .2195 - .0015, .018), (-.3, .06, m * .2195 + .0015, .018)], MU, CHROME, rank(m * .2195 - .0015, -.282, .078), role="detail")
        f.turned(f"stab-strut-{tag}", f"stab-{tag}", [(0, 0), (0, .011), (.2, .007), (.2, 0)], MU, CHROME, rank(m * .135 - .08, -.289, .2135))
        f.path(f"fork-blade-{tag}", ST, [(.3113, .414, m * .05, .012), (.43, .2025, m * .05, .008)], OR, PAINT, rank(m * .05 - .012, .438, .426))
        f.path(f"riser-bar-{tag}", ST, [(.2664, .6431, 0, .011), (.2664, .6431, m * .05, .011), (.2234, .7552, m * .13, .011), (.2234, .7552, m * .25, .011)], MU, CHROME, rank(min(m * .25, 0) - .011, .2774, .7662))
        f.path(f"caliper-arm-{tag}", ST, [(.3286, .4249, m * .029, .006), (.3588, .3486, m * .029, .005)], MU, CHROME, rank(m * .029 - .006, .3648, .431), role="detail")
    f.path("bb-shell", FR, [(0, .215, -.034, .02), (0, .215, .034, .02)], TE, PAINT, rank(-.034, .02, .235))
    f.path("seat-tube", FR, [(0, .215, 0, .017), (-.078, .442, 0, .012)], TE, PAINT, rank(-.017, .017, .454))
    f.path("down-tube", FR, [(.2987, .4466, 0, .013), (0, .215, 0, .019)], TE, PAINT, rank(-.019, .3117, .4596))
    f.path("top-tube", FR, [(.2754, .5073, 0, .016), (-.0554, .3757, 0, .011)], TE, PAINT, rank(-.016, .2914, .5233))
    f.path("head-tube", FR, [(.307, .4252, 0, .017), (.2665, .5307, 0, .018)], TE, PAINT, rank(-.018, .325, .5487))
    f.slab("chain-case", FR, [(-.011, .127), (.02, .129), (.05, .143), (.073, .166), (.086, .196), (.088, .215), (.086, .236), (.073, .264), (.05, .287), (.02, .301), (-.011, .303), (-.287, .267), (-.31, .257), (-.326, .24), (-.331, .215), (-.331, .204), (-.316, .196), (-.297, .186), (-.289, .168), (-.262, .16)], -.05, -.034, MU, PP, rank(-.05, .088, .303))
    f.slab("case-break-raw", FR, [(-.331, .204), (-.316, .196), (-.297, .186), (-.289, .168), (-.262, .16), (-.262, .169), (-.282, .176), (-.29, .193), (-.312, .204), (-.331, .212)], -.0515, -.05, CR, PP, rank(-.0515, -.262, .212), role="detail")
    f.slab("case-crack", FR, [(-.293, .19), (-.268, .207), (-.243, .201), (-.243, .206), (-.27, .213), (-.297, .195)], -.0515, -.05, BB, PP, rank(-.0516, -.243, .213), role="detail")
    f.slab("case-scuff-1", FR, [(-.195, .265), (-.075, .268), (-.075, .274), (-.195, .271)], -.0515, -.05, CR, PP, rank(-.0515, -.075, .274), role="detail")
    f.slab("case-scuff-2", FR, [(.02, .169), (.07, .171), (.07, .177), (.02, .175)], -.0515, -.05, CR, PP, rank(-.0515, .07, .177), role="detail")
    for i, (x, y, z) in enumerate([(.118, .3065, -.0165), (.176, .3515, -.0155), (.072, .2708, -.0175), (.12, .4485, -.0135)]):
        f.orb(f"paint-chip-{i + 1}", FR, (x, y, z), (.01, .007, .003), OR, BARE, rank(z - .003, x + .01, y + .007), role="detail", steps=5)
    f.turned("steerer", ST, [(0, 0), (0, .012), (.235, .01), (.235, 0)], MU, CHROME, rank(-.012, .3113, .6335))
    f.path("fork-crown", ST, [(.3113, .414, -.05, .013), (.3113, .414, .05, .013)], OR, PAINT, rank(-.05, .3243, .427))
    f.path("stem", ST, [(.229, .6288, 0, .012), (.2664, .6431, 0, .011)], MU, CHROME, rank(-.012, .2774, .6541))
    f.path("grip-r", ST, [(.2234, .7552, -.25, .016), (.2234, .7552, -.155, .016)], BB, PVC, rank(-.25, .2394, .7712))
    f.path("grip-l", ST, [(.2234, .7552, .165, .019), (.2234, .7552, .25, .02)], CR, PVC, rank(.165, .2434, .7752), role="detail")
    f.orb("bell", ST, (.2167, .7727, .122), (.025, .019, .025), OR, CHROME, rank(.097, .2417, .7917))
    f.path("brake-lever", ST, [(.2457, .7584, -.148, .006), (.2704, .7582, -.236, .004)], BB, CHROME, rank(-.24, .2764, .7644), role="detail", slender=True)
    f.path("caliper-bridge", ST, [(.3286, .4249, -.034, .009), (.3286, .4249, .034, .009)], MU, CHROME, rank(-.034, .3376, .4339), role="detail")
    f.path("brake-cable", ST, [(.2501, .758, -.146, .003), (.2869, .7153, -.1, .003), (.3136, .5756, -.045, .003), (.3374, .4411, -.03, .003)], BB, PVC, rank(-.149, .3404, .761), role="detail", slender=True)
    f.wheel("spindle", CK, .009, 0, -.07, .052, OR, CHROME, rank(-.07, .009, .224))
    f.slab("crank-arm-r", CK, [(-.014, .202), (.11, .207), (.114, .215), (.11, .223), (-.014, .228)], -.07, -.058, OR, CHROME, rank(-.07, .114, .228))
    f.slab("crank-arm-l", CK, [(.014, .202), (-.11, .207), (-.114, .215), (-.11, .223), (.014, .228)], .04, .052, OR, CHROME, rank(.04, .014, .228))
    f.slab("pedal-body-r", "pedal-r", [(.058, .208), (.062, .204), (.138, .204), (.142, .208), (.142, .222), (.138, .226), (.062, .226), (.058, .222)], -.145, -.07, BB, PP, rank(-.145, .142, .226))
    f.slab("pedal-body-l", "pedal-l", [(-.142, .208), (-.138, .204), (-.062, .204), (-.058, .208), (-.058, .222), (-.062, .226), (-.138, .226), (-.142, .222)], .052, .127, BB, PP, rank(.052, -.058, .226))
    f.turned("seat-post", "seatpost", [(-.04, 0), (-.04, .011), (.045, .011), (.045, 0)], MU, CHROME, rank(-.011, -.054, .4955))
    f.slab("saddle-clamp", "saddle", [(-.118, .4785), (-.068, .4785), (-.072, .4965), (-.114, .4965)], -.015, .015, MU, CHROME, rank(-.015, -.068, .4965))
    f.run("saddle-body", "saddle", [(-.2028, .5145, .014, .055, 2.6), (-.1428, .5145, .022, .07, 2.6), (-.0528, .5125, .019, .038, 2.6), (.0172, .5115, .014, .02, 2.6)], BB, VINYL, rank(-.07, .0172, .5365), fine=2)
    f.run("saddle-tape", "saddle", [(-.1808, .5145, .0215, .066, 2.6), (-.1528, .5145, .0235, .0715, 2.6)], CR, TAPE, rank(-.0715, -.1528, .538), role="detail")
    drawn = decisions(
        ("A small bicycle cut from four inks, 22.7 mm long on paper: two brown-black tyres with cream rims and six mustard spokes each, a low teal frame of tapered tubes, a burnt-orange fork under a tall mustard riser handlebar, the big mustard chain case on the right and two burnt-orange stabiliser wheels splayed out on mustard struts.", "Ein kleines Fahrrad aus vier Farben geschnitten, 22,7 mm lang auf dem Papier: zwei braunschwarze Reifen mit cremefarbenen Felgen und je sechs senfgelben Speichen, ein tiefer petrolfarbener Rahmen aus verjüngten Rohren, eine gebranntorange Gabel unter einem hohen senfgelben Bügellenker, rechts der grosse senfgelbe Kettenkasten und zwei gebranntorange Stützräder, ausgestellt an senfgelben Streben."),
        ("Envelope kept at 1.135 x 0.5 x 0.79 m. Every tube tapers towards its tip, thinned inwards: down tube 38 to 26 mm, top tube 32 to 22 mm, seat tube 34 to 24 mm, chain stays 22 to 14 mm, seat stays 18 to 12 mm, fork blades 24 to 16 mm, struts 22 to 14 mm; crank arms are wedges of 26 to 16 mm, pedals blocks with 4 mm cut corners; pen 0.13 mm.", "Hüllmass 1,135 x 0,5 x 0,79 m gehalten. Jedes Rohr verjüngt sich zur Spitze, nach innen: Unterrohr 38 auf 26 mm, Oberrohr 32 auf 22 mm, Sitzrohr 34 auf 24 mm, Kettenstreben 22 auf 14 mm, Sitzstreben 18 auf 12 mm, Gabelscheiden 24 auf 16 mm, Stützstreben 22 auf 14 mm; die Kurbelarme sind Keile von 26 auf 16 mm, die Pedale Klötze mit 4 mm gebrochenen Ecken; Stift 0,13 mm."),
        ("Twenty spokes are six bars of 8 mm per wheel; the rim is a cream whitewall ring; the handlebar is one bent bar per side; the caliper is a bridge with two arms, lever and cable are thin dark bars. Traces of use: the corner broken out of the chain case with its raw cream edge, a dark crack and two cream scuff strokes, the thicker, shorter cream grip on the left that replaced the lost one, the cream tape band round the rear of the saddle and four burnt-orange paint chips of 20 x 14 mm on down tube and top tube.", "Zwanzig Speichen sind sechs Stäbe von 8 mm je Rad; die Felge ist ein cremefarbener Weisswandring; der Lenker ist ein gebogener Stab je Seite; die Bremszange ist eine Brücke mit zwei Armen, Hebel und Zug sind dünne dunkle Stäbe. Gebrauchsspuren: die aus dem Kettenkasten gebrochene Ecke mit ihrer rohen cremefarbenen Kante, ein dunkler Riss und zwei cremefarbene Schürfstriche, der dickere, kürzere cremefarbene Griff links, der den verlorenen ersetzt, das cremefarbene Klebeband um das Sattelende und vier gebranntorange Lackabplatzer von 20 x 14 mm an Unter- und Oberrohr."),
        ("Front axle, third scuff stroke, fourteen spokes per wheel, tube mitres, tyre tread, pedal reflectors.", "Vorderachse, dritter Schürfstrich, vierzehn Speichen je Rad, Rohrgehrungen, Reifenprofil, Pedalreflektoren."))
    modelled = decisions(
        ("The same cut-out in the round: 67 unlit solids, one per drawn part, on frame, steer, both wheels, crank, pedals, seat post, saddle and stabiliser struts, so steering, wheels and cranks turn.", "Derselbe Scherenschnitt als Körper: 67 unbeleuchtete Volumen, eines je gezeichnetem Teil, an Rahmen, Lenkung, beiden Rädern, Kurbel, Pedalen, Sattelstütze, Sattel und Stützstreben, sodass Lenkung, Räder und Kurbeln drehen."),
        ("Tubes are round tapered lofts, tyres, rims and hubs turned rings and discs, struts and steerer turned tapers, chain case, cranks and pedals extruded plates, the saddle a soft wedge loft.", "Rohre sind runde verjüngte Lofts, Reifen, Felgen und Naben gedrehte Ringe und Scheiben, Streben und Gabelschaft gedrehte Kegel, Kettenkasten, Kurbeln und Pedale extrudierte Platten, der Sattel ein weicher Keilloft."),
        ("Break edge, crack and scuffs are plates 1.5 mm proud of the chain case, paint chips flat beads on the tube, the tape a sleeve 1.5 mm proud of the saddle, the bell an ellipsoid.", "Bruchkante, Riss und Schürfstriche sind 1,5 mm vorstehende Platten auf dem Kettenkasten, die Lackabplatzer flache Perlen auf dem Rohr, das Klebeband eine 1,5 mm vorstehende Hülle um den Sattel, die Klingel ein Ellipsoid."),
        ("Front axle, the drivetrain inside the case, tread and reflectors have no solid.", "Vorderachse, der Antrieb im Kasten, Profil und Reflektoren haben kein Volumen."))
    f.write(drawn, modelled, NOTES)


def s100():
    f = Fig(SLUG, FOLDER, 100, pen=.1)
    for bone in (WF, WR):
        x, tag = AXLE[bone], bone[-1]
        f.wheel(f"tyre-{tag}", bone, .2025, .17, -.0235, .0235, BB, RUBBER, rank(-.0235, x + .2025, .405), n=22)
        f.wheel(f"rim-{tag}", bone, .172, .15, -.0125, .0125, CR, CHROME, rank(-.0125, x + .172, .3745), role="detail", n=22)
        for i in range(3):
            f.path(f"spoke-{tag}-{i + 1}", bone, spoke(bone, 2 * i, 6, .02, .152, .006), MU, WIRE, rank(-.02, x + .15, .35), role="detail", slender=True)
    f.wheel("hub-f", WF, .022, 0, -.06, .06, OR, CHROME, rank(-.06, .452, .2245), n=16)
    f.wheel("hub-r", WR, .027, 0, -.064, .064, OR, CHROME, rank(-.064, -.273, .2295), n=16)
    for tag, m in [("r", -1), ("l", 1)]:
        f.path(f"chainstay-{tag}", FR, [(-.012, .215, m * .028, .011), (-.3, .2025, m * .058, .01)], TE, PAINT, rank(m * .043 - .016, -.012, .226))
        f.path(f"seatstay-{tag}", FR, [(-.062, .395, m * .018, .01), (-.3, .2025, m * .058, .01)], TE, PAINT, rank(m * .038 - .013, -.062, .405))
        f.path(f"stab-wheel-{tag}", FR, [(-.3, .06, m * .204 - .014, .06), (-.3, .06, m * .204 + .014, .06)], OR, PVC, rank(m * .204 - .014, -.24, .12))
        f.turned(f"stab-strut-{tag}", f"stab-{tag}", [(0, 0), (0, .012), (.2, .01), (.2, 0)], MU, CHROME, rank(m * .135 - .08, -.288, .2145))
        f.path(f"fork-blade-{tag}", ST, [(.3113, .414, m * .05, .013), (.43, .2025, m * .05, .01)], OR, PAINT, rank(m * .05 - .013, .44, .427))
        f.path(f"riser-bar-{tag}", ST, [(.2272, .6335, 0, .011), (.2664, .6431, m * .05, .011), (.2234, .7552, m * .13, .011), (.2234, .7552, m * .25, .011)], MU, CHROME, rank(min(m * .25, 0) - .011, .2774, .7662))
    f.path("bb-shell", FR, [(0, .215, -.034, .02), (0, .215, .034, .02)], TE, PAINT, rank(-.034, .02, .235))
    f.path("seat-tube", FR, [(0, .215, 0, .016), (-.078, .442, 0, .012)], TE, PAINT, rank(-.016, .016, .454))
    f.path("down-tube", FR, [(.299, .447, 0, .013), (0, .215, 0, .018)], TE, PAINT, rank(-.018, .312, .46))
    f.path("top-tube", FR, [(.275, .507, 0, .015), (-.055, .376, 0, .011)], TE, PAINT, rank(-.015, .29, .522))
    f.path("head-tube", FR, [(.307, .425, 0, .017), (.2665, .531, 0, .017)], TE, PAINT, rank(-.017, .324, .548))
    f.slab("chain-case", FR, [(-.01, .127), (.04, .137), (.075, .17), (.088, .215), (.075, .26), (.04, .293), (-.01, .303), (-.287, .267), (-.32, .25), (-.331, .215), (-.331, .205), (-.3, .185), (-.288, .165), (-.26, .16)], -.054, -.034, MU, PP, rank(-.054, .088, .303))
    f.slab("case-break-raw", FR, [(-.331, .205), (-.3, .185), (-.288, .165), (-.26, .16), (-.262, .172), (-.283, .18), (-.293, .196), (-.331, .217)], -.057, -.054, CR, PP, rank(-.057, -.26, .217), role="detail")
    for i, (x, y, z) in enumerate([(.118, .3065, -.0185), (.12, .449, -.0145)]):
        f.orb(f"paint-chip-{i + 1}", FR, (x, y, z), (.015, .011, .004), OR, BARE, rank(z - .004, x + .015, y + .011), role="detail", steps=5)
    f.path("steerer", ST, [(.3113, .414, 0, .012), (.2272, .6335, 0, .011)], MU, CHROME, rank(-.012, .3233, .6445))
    f.path("fork-crown", ST, [(.3113, .414, -.05, .013), (.3113, .414, .05, .013)], OR, PAINT, rank(-.05, .3243, .427))
    f.path("grip-r", ST, [(.2234, .7552, -.25, .017), (.2234, .7552, -.155, .017)], BB, PVC, rank(-.25, .2404, .7722))
    f.path("grip-l", ST, [(.2234, .7552, .165, .019), (.2234, .7552, .25, .02)], CR, PVC, rank(.165, .2434, .7752), role="detail")
    f.orb("bell", ST, (.2167, .7727, .122), (.025, .019, .025), OR, CHROME, rank(.097, .2417, .7917), steps=5)
    f.wheel("spindle", CK, .01, 0, -.073, .055, OR, CHROME, rank(-.073, .01, .225), n=12)
    f.slab("crank-arm-r", CK, [(-.014, .203), (.112, .204), (.112, .226), (-.014, .227)], -.074, -.054, OR, CHROME, rank(-.074, .112, .227))
    f.slab("crank-arm-l", CK, [(.014, .203), (-.112, .204), (-.112, .226), (.014, .227)], .035, .055, OR, CHROME, rank(.035, .014, .227))
    f.slab("pedal-body-r", "pedal-r", [(.058, .204), (.142, .204), (.142, .226), (.058, .226)], -.145, -.074, BB, PP, rank(-.145, .142, .226))
    f.slab("pedal-body-l", "pedal-l", [(-.142, .204), (-.058, .204), (-.058, .226), (-.142, .226)], .055, .127, BB, PP, rank(.055, -.058, .226))
    f.turned("seat-post", "seatpost", [(-.04, 0), (-.04, .011), (.057, .011), (.057, 0)], MU, CHROME, rank(-.011, -.054, .507))
    f.run("saddle-body", "saddle", [(-.2028, .5145, .015, .056, 2.6), (-.1328, .5145, .022, .068, 2.6), (.0172, .5115, .015, .02, 2.6)], BB, VINYL, rank(-.068, .0172, .5365), fine=2)
    f.run("saddle-tape", "saddle", [(-.184, .5145, .021, .065, 2.6), (-.152, .5145, .023, .0695, 2.6)], CR, TAPE, rank(-.0695, -.152, .5375), role="detail")
    drawn = decisions(
        ("The bicycle as a poster, 11.4 mm long: brown-black tyres with cream rims and three mustard spokes, the low teal frame, the burnt-orange fork under the mustard riser handlebar, the mustard chain case and two burnt-orange stabiliser wheels.", "Das Fahrrad als Plakat, 11,4 mm lang: braunschwarze Reifen mit cremefarbenen Felgen und drei senfgelben Speichen, der tiefe petrolfarbene Rahmen, die gebranntorange Gabel unter dem senfgelben Bügellenker, der senfgelbe Kettenkasten und zwei gebranntorange Stützräder."),
        ("Envelope kept. Thickened to at least 20 mm so they print, towards the inside: chain stays and seat stays from 14 to 20 mm, struts from 14 to 20 mm at the tip, fork blade tips from 16 to 20 mm, crank arms from 12 to 20 mm, spindle to 20 mm, the chain case from 16 to 20 mm; main tubes keep their tapers of 26 to 36 mm; pen 0.1 mm.", "Hüllmass gehalten. Auf mindestens 20 mm verstärkt, damit sie drucken, nach innen: Ketten- und Sitzstreben von 14 auf 20 mm, Stützstreben an der Spitze von 14 auf 20 mm, Gabelenden von 16 auf 20 mm, Kurbelarme von 12 auf 20 mm, Tretlagerwelle auf 20 mm, der Kettenkasten von 16 auf 20 mm; die Hauptrohre behalten ihre Verjüngungen von 26 bis 36 mm; Stift 0,1 mm."),
        ("Merged against 1:50: the stem into the handlebar bends, saddle clamp into the seat post, rear axle into a longer hub, stabiliser hubs into their wheels. Counted down: spokes 6 to 3 per wheel (12 mm thick), paint chips 4 to 2 (enlarged to 30 x 22 mm). The broken corner stays in the outline of the chain case with its raw edge, the cream replacement grip and the cream saddle tape (32 mm wide) stay.", "Gegenüber 1:50 verschmolzen: der Vorbau in die Lenkerbögen, Sattelkloben in die Sattelstütze, Hinterachse in eine längere Nabe, Stützradnaben in ihre Räder. Heruntergezählt: Speichen 6 auf 3 je Rad (12 mm stark), Lackabplatzer 4 auf 2 (vergrössert auf 30 x 22 mm). Die gebrochene Ecke bleibt im Umriss des Kettenkastens mit ihrer rohen Kante, der cremefarbene Ersatzgriff und das cremefarbene Sattelband (32 mm breit) bleiben."),
        ("Brake lever, cable and caliper, crack and scuff strokes on the chain case, corner cuts of the pedals and everything 1:50 already omits.", "Bremshebel, Zug und Zange, Riss und Schürfstriche am Kettenkasten, Eckschnitte der Pedale und alles, was 1:50 schon weglässt."))
    modelled = decisions(
        ("46 unlit solids, one per drawn part, on the same bones as the drawing.", "46 unbeleuchtete Volumen, eines je gezeichnetem Teil, an denselben Knochen wie die Zeichnung."),
        ("Tubes are round tapered lofts of at least 20 mm, tyres, rims and hubs turned rings and discs, chain case, cranks and pedals extruded plates of 20 mm and more.", "Rohre sind runde verjüngte Lofts von mindestens 20 mm, Reifen, Felgen und Naben gedrehte Ringe und Scheiben, Kettenkasten, Kurbeln und Pedale extrudierte Platten ab 20 mm."),
        ("The break edge is a plate 3 mm proud of the case, the two paint chips are flat beads, the tape a sleeve 1.5 mm proud of the saddle.", "Die Bruchkante ist eine 3 mm vorstehende Platte, die zwei Lackabplatzer sind flache Perlen, das Klebeband eine 1,5 mm vorstehende Hülle."),
        ("Brake, crack and scuffs have no solid.", "Bremse, Riss und Schürfstriche haben kein Volumen."))
    f.write(drawn, modelled)


def s200():
    f = Fig(SLUG, FOLDER, 200, pen=.1)
    for bone in (WF, WR):
        x, tag = AXLE[bone], bone[-1]
        f.wheel(f"wheel-ring-{tag}", bone, .2025, .152, -.0235, .0235, BB, RUBBER, rank(-.0235, x + .2025, .405), n=14)
        f.wheel(f"hub-{tag}", bone, .025, 0, -.06, .06, OR, CHROME, rank(-.06, x + .025, .2275), n=10)
    for tag, m in [("r", -1), ("l", 1)]:
        f.path(f"chainstay-{tag}", FR, [(-.012, .215, m * .05, .018), (-.3, .2025, m * .05, .018)], TE, PAINT, rank(m * .05 - .018, -.012, .233))
        f.path(f"seatstay-{tag}", FR, [(-.062, .395, m * .05, .018), (-.3, .2025, m * .05, .018)], TE, PAINT, rank(m * .05 - .018, -.062, .413))
        f.path(f"stab-wheel-{tag}", FR, [(-.3, .06, m * .2 - .018, .06), (-.3, .06, m * .2 + .018, .06)], OR, PVC, rank(m * .2 - .018, -.24, .12))
        f.turned(f"stab-strut-{tag}", f"stab-{tag}", [(0, 0), (0, .018), (.19, .018), (.19, 0)], MU, CHROME, rank(m * .135 - .08, -.282, .2205))
        f.path(f"fork-blade-{tag}", ST, [(.3113, .414, m * .045, .018), (.43, .2025, m * .045, .018)], OR, PAINT, rank(m * .045 - .018, .448, .432))
        f.path(f"riser-bar-{tag}", ST, [(.2272, .6335, 0, .018), (.222, .752, m * .13, .018), (.222, .752, m * .25, .018)], MU, CHROME, rank(min(m * .25, 0) - .018, .283, .77))
    f.path("seat-tube", FR, [(0, .215, 0, .018), (-.078, .442, 0, .018)], TE, PAINT, rank(-.018, .018, .46))
    f.path("down-tube", FR, [(.299, .447, 0, .018), (0, .215, 0, .02)], TE, PAINT, rank(-.02, .317, .465))
    f.path("top-tube", FR, [(.275, .507, 0, .018), (-.055, .376, 0, .018)], TE, PAINT, rank(-.018, .293, .525))
    f.path("head-tube", FR, [(.307, .425, 0, .02), (.2665, .531, 0, .02)], TE, PAINT, rank(-.02, .327, .551))
    f.slab("chain-case", FR, [(-.01, .125), (.047, .138), (.085, .185), (.09, .215), (.085, .245), (.047, .292), (-.01, .305), (-.29, .268), (-.331, .24), (-.331, .215), (-.29, .185), (-.275, .155)], -.07, -.034, MU, PP, rank(-.07, .09, .305))
    f.orb("paint-chip", FR, (.12, .308, -.018), (.025, .018, .005), OR, BARE, rank(-.023, .145, .326), role="detail", steps=3)
    f.path("steerer", ST, [(.3113, .414, 0, .018), (.2272, .6335, 0, .018)], MU, CHROME, rank(-.018, .3293, .6515))
    f.orb("bell", ST, (.2167, .77, .122), (.026, .022, .026), OR, CHROME, rank(.096, .2427, .792), steps=3)
    f.slab("crank-arm-r", CK, [(-.018, .197), (.115, .197), (.115, .233), (-.018, .233)], -.1, -.07, OR, CHROME, rank(-.1, .115, .233))
    f.slab("crank-arm-l", CK, [(.018, .197), (-.115, .197), (-.115, .233), (.018, .233)], .035, .065, OR, CHROME, rank(.035, .018, .233))
    f.slab("pedal-body-r", "pedal-r", [(.055, .197), (.145, .197), (.145, .233), (.055, .233)], -.15, -.1, BB, PP, rank(-.15, .145, .233))
    f.slab("pedal-body-l", "pedal-l", [(-.145, .197), (-.055, .197), (-.055, .233), (-.145, .233)], .065, .127, BB, PP, rank(.065, -.055, .233))
    f.turned("seat-post", "seatpost", [(-.04, 0), (-.04, .018), (.057, .018), (.057, 0)], MU, CHROME, rank(-.018, -.047, .513))
    f.run("saddle-body", "saddle", [(-.2028, .5145, .02, .064, 2.6), (.0172, .5115, .016, .02, 2.6)], BB, VINYL, rank(-.064, .0172, .5345))
    drawn = decisions(
        ("The stencil, 5.7 mm long: two brown-black wheel rings with burnt-orange hubs, a teal frame of four tubes and four stays, a burnt-orange fork, the mustard riser handlebar with the orange bell, the mustard chain case and two burnt-orange stabiliser wheels on mustard struts.", "Die Schablone, 5,7 mm lang: zwei braunschwarze Radringe mit gebranntorangen Naben, ein petrolfarbener Rahmen aus vier Rohren und vier Streben, eine gebranntorange Gabel, der senfgelbe Bügellenker mit der orangen Klingel, der senfgelbe Kettenkasten und zwei gebranntorange Stützräder an senfgelben Streben."),
        ("Envelope kept. Every tube, stay, blade, strut, the steerer, the seat post and the handlebar is drawn 36 mm thick (head and down tube 40 mm) so it prints, thickened towards the inside; stays and blades are moved to 50 and 45 mm beside the wheel plane; crank arms are 36 x 30 mm, the chain case is 36 mm thick, stabiliser wheels 36 mm wide; pen 0.1 mm.", "Hüllmass gehalten. Jedes Rohr, jede Strebe und Gabelscheide, der Gabelschaft, die Sattelstütze und der Lenker sind 36 mm stark gezeichnet (Steuer- und Unterrohr 40 mm), damit sie drucken, nach innen verstärkt; Streben und Gabelscheiden sind auf 50 und 45 mm neben die Radebene gerückt; die Kurbelarme sind 36 x 30 mm, der Kettenkasten 36 mm stark, die Stützräder 36 mm breit; Stift 0,1 mm."),
        ("Merged against 1:100: tyre and rim into one wheel ring, grips into the handlebar ends, fork crown and bottom bracket shell into their tubes, spindle into the crank arms, each handlebar side into one bend. The broken corner stays as a notch of 55 x 30 mm in the outline of the chain case; one paint chip stays, enlarged to a burnt-orange band of 50 x 36 mm on the down tube; the bell stays as the one orange accent on the bar.", "Gegenüber 1:100 verschmolzen: Reifen und Felge zu einem Radring, die Griffe in die Lenkerenden, Gabelkopf und Tretlagergehäuse in ihre Rohre, die Welle in die Kurbelarme, jede Lenkerseite zu einem Bogen. Die gebrochene Ecke bleibt als Kerbe von 55 x 30 mm im Umriss des Kettenkastens; ein Lackabplatzer bleibt, vergrössert zu einem gebranntorangen Band von 50 x 36 mm am Unterrohr; die Klingel bleibt als der eine orange Akzent am Lenker."),
        ("Spokes, cream rims, replacement grip, saddle tape, raw break edge and everything 1:100 already omits.", "Speichen, cremefarbene Felgen, Ersatzgriff, Sattelband, rohe Bruchkante und alles, was 1:100 schon weglässt."))
    modelled = decisions(
        ("30 unlit solids, one per drawn part, on frame, steer, wheels, crank, pedals, seat post, saddle and struts.", "30 unbeleuchtete Volumen, eines je gezeichnetem Teil, an Rahmen, Lenkung, Rädern, Kurbel, Pedalen, Sattelstütze, Sattel und Streben."),
        ("Tubes are round lofts of 36 to 40 mm, wheel rings and hubs turned, chain case, cranks and pedals extruded plates, the saddle one wedge loft.", "Rohre sind runde Lofts von 36 bis 40 mm, Radringe und Naben gedreht, Kettenkasten, Kurbeln und Pedale extrudierte Platten, der Sattel ein Keilloft."),
        ("The paint chip is a flat bead 5 mm proud of the down tube, the bell an ellipsoid of 52 mm.", "Der Lackabplatzer ist eine flache, 5 mm vorstehende Perle am Unterrohr, die Klingel ein Ellipsoid von 52 mm."),
        ("Spokes, rims, grips and tape have no solid.", "Speichen, Felgen, Griffe und Band haben kein Volumen."))
    f.write(drawn, modelled)


def s500():
    f = Fig(SLUG, FOLDER, 500, pen=.07)
    for bone in (WF, WR):
        x, tag = AXLE[bone], bone[-1]
        f.wheel(f"wheel-ring-{tag}", bone, .2025, .1225, -.04, .04, BB, RUBBER, rank(-.04, x + .2025, .405), n=10)
    f.slab("frame-plate", FR, [(.268, .526), (.302, .44), (.02, .175), (-.3, .163), (-.3, .242), (-.122, .466), (-.05, .466), (-.016, .376)], -.04, .04, TE, PAINT, rank(-.04, .302, .526))
    for tag, m in [("r", -1), ("l", 1)]:
        f.path(f"stab-wheel-{tag}", FR, [(-.3, .06, m * .21 - .04, .06), (-.3, .06, m * .21 + .04, .06)], OR, PVC, rank(m * .21 - .04, -.24, .12))
        f.turned(f"stab-strut-{tag}", f"stab-{tag}", [(0, 0), (0, .04), (.15, .04), (.15, 0)], OR, CHROME, rank(m * .12 - .09, -.26, .2425))
    f.path("fork", ST, [(.43, .2025, 0, .04), (.3113, .414, 0, .04), (.2272, .7, 0, .04)], OR, PAINT, rank(-.04, .47, .74))
    f.path("handlebar", ST, [(.2234, .745, -.25, .04), (.2234, .745, .25, .04)], OR, CHROME, rank(-.25, .2634, .785))
    f.wheel("pedal-bar", CK, .04, 0, -.145, .127, BB, CHROME, rank(-.145, .04, .255), n=8)
    f.run("saddle-block", "saddle", [(-.188, .495, .0375, .045, 4), (.002, .5, .03, .03, 4)], BB, VINYL, rank(-.045, .002, .5325))
    drawn = decisions(
        ("The pictogram, 2.3 mm long: two brown-black wheel rings, a teal frame wedge between them, a burnt-orange fork bar with a cross bar on top, two burnt-orange stabiliser discs and a brown-black saddle block.", "Das Piktogramm, 2,3 mm lang: zwei braunschwarze Radringe, dazwischen ein petrolfarbener Rahmenkeil, ein gebranntoranger Gabelstab mit einem Querstab obenauf, zwei gebranntorange Stützradscheiben und ein braunschwarzer Sattelklotz."),
        ("Envelope kept. Widened to 80 mm for print, inside the widening of the realistic 1:500: wheel rings (47 mm tyres), stabiliser wheels (28 mm), handlebar (22 mm), struts (18 mm), fork and steerer (20 to 22 mm), pedal bar; the frame is a plate 80 mm thick; pen 0.07 mm.", "Hüllmass gehalten. Für den Druck auf 80 mm verbreitert, innerhalb der Verbreiterung des realistischen 1:500: Radringe (47-mm-Reifen), Stützräder (28 mm), Lenker (22 mm), Streben (18 mm), Gabel und Gabelschaft (20 bis 22 mm), Pedalstab; der Rahmen ist eine 80 mm starke Platte; Stift 0,07 mm."),
        ("Merged against 1:200: all frame tubes and stays into one wedge plate, fork blades and steerer into one bent bar, both handlebar sides into one cross bar, cranks and pedals into one pedal bar, seat post into the saddle block, hubs into the rings. Inks reduced to brown-black, teal and burnt orange.", "Gegenüber 1:200 verschmolzen: alle Rahmenrohre und Streben zu einer Keilplatte, Gabelscheiden und Gabelschaft zu einem gebogenen Stab, beide Lenkerseiten zu einem Querstab, Kurbeln und Pedale zu einem Pedalstab, die Sattelstütze in den Sattelklotz, die Naben in die Ringe. Farben reduziert auf Braunschwarz, Petrol und Gebranntorange."),
        ("Chain case, bell, hubs, every trace of use, mustard and cream.", "Kettenkasten, Klingel, Naben, jede Gebrauchsspur, Senf und Creme."))
    modelled = decisions(
        ("11 unlit solids, one per drawn part: two wheel rings, frame plate, two stabiliser discs, two struts, fork bar, handlebar, pedal bar, saddle block.", "11 unbeleuchtete Volumen, eines je gezeichnetem Teil: zwei Radringe, Rahmenplatte, zwei Stützradscheiben, zwei Streben, Gabelstab, Lenker, Pedalstab, Sattelklotz."),
        ("Rings and pedal bar are turned, the frame an extruded wedge plate, fork, handlebar and struts round bars of 80 mm, the saddle a wedge loft.", "Ringe und Pedalstab sind gedreht, der Rahmen eine extrudierte Keilplatte, Gabel, Lenker und Streben Rundstäbe von 80 mm, der Sattel ein Keilloft."),
        ("Nothing is proud of another surface: every solid is a mass of at least 80 mm.", "Nichts steht über eine andere Fläche vor: jedes Volumen ist eine Masse von mindestens 80 mm."),
        ("Chain case, bell, hubs and traces of use have no solid.", "Kettenkasten, Klingel, Naben und Gebrauchsspuren haben kein Volumen."))
    f.write(drawn, modelled)


SCALES = {50: s50, 100: s100, 200: s200, 500: s500}
if __name__ == "__main__":
    for scale in SCALES.values():
        scale()
