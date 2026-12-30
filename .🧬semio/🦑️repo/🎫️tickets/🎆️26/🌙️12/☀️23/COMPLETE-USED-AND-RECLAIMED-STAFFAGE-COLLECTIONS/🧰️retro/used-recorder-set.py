"""🪈️ Retro: used recorder quartet standing on its peg board, every scale drawn for itself.

@see ../style-notes-retro.md
@see ../reports/used-recorder-set.md
"""
import sys
from pathlib import Path
K = Path(__file__).resolve().parents[1]
T2 = next(K.parents[2].glob("*11/*30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES"))
sys.path.insert(0, str(next(T2.glob("*retro/retro_c_kit.py")).parent))
import retro_c_kit as kit, own
from retro_c_kit import Fig, decisions
kit.STUDY = next(K.glob("*generated")) / "retro" / "study"
kit.CREATED = "2026-12-24"

SLUG, FOLDER = "used-recorder-set", "🪑️objects/used-recorder-set"
RACK, SO, AL, TN, BA, TK, BK, BO = "rack", "soprano", "alto", "tenor", "bass", "tenor-key", "bass-key", "bass-bocal"
PEAR, PEARW, MAPLE, MAPLEW, BRASS, BEECH, PAPER = "pear-lacquer", "pear-worn", "maple-stained", "maple-worn", "brass-tarnished", "beech-oiled", "paper-label"
OR, MU, TE, BB, CR = "burnt-orange-flat", "mustard-flat", "teal-flat", "brown-black", "cream"
AT = {SO: -.225, AL: -.075, TN: .075, BA: .225}
FOOT = .032
NOTES = {"en": "Retro rendition drawn by hand for each scale on the rig of the used recorder set: four lathe-turned pipes of rising height on a teal peg board, soprano and alto in mustard with burnt-orange worn beaks, tenor in burnt orange with a brown-black beak, the bass in burnt orange under a brown-black cap with a mustard crook, mustard keys, brown-black windows and finger holes, cream inventory stickers.", "de": "Retro-Fassung, für jeden Massstab von Hand auf dem Rig des gebrauchten Blockflötensatzes gezeichnet: vier gedrechselte Pfeifen steigender Höhe auf einem petrolfarbenen Zapfenbrett, Sopran und Alt senfgelb mit gebranntorangen abgegriffenen Schnäbeln, der Tenor gebranntorange mit braunschwarzem Schnabel, der Bass gebranntorange unter braunschwarzer Kappe mit senfgelbem S-Bogen, senfgelbe Klappen, braunschwarze Aufschnitte und Grifflöcher, cremefarbene Inventaraufkleber."}


def joint(f, id, bone, profile, ink, material, role="body"):
    """🏺️ One turned joint of a recorder: half profile (height above the foot end, radius)."""
    reach = max(r for _, r in profile)
    f.turned(id, bone, [(profile[0][0], 0)] + profile + [(profile[-1][0], 0)], ink, material, (2 + reach, AT[bone] + reach, FOOT + profile[-1][0]), role=role)


def beak(f, bone, sections, ink, material):
    """🐦️ The beak of a recorder cut away on the lip side: sections (height, half width along the row, half depth, shift towards the window)."""
    f.limb(bone + "-beak", bone, [(u, 0, a, b, 2, -s) for u, a, b, s in sections], ink, material, (2 + sections[0][2], AT[bone] + sections[0][1], FOOT + sections[-1][0]))


def face(f, id, bone, outline, near, far, ink, material):
    """🪟️ A plate on the window side of a recorder: outline (along the row from the axis, height above the foot end) between two depths in front of the axis."""
    x = AT[bone]
    f.slab(id, bone, [(x + a, FOOT + u) for a, u in outline], -near, -far, ink, material, (2.1 + near, x + max(a for a, _ in outline), FOOT + max(u for _, u in outline)))


def hole(f, id, bone, u, depth, r, ink=BB, material=None, back=False):
    """⚫️ A finger hole as a bead on the window side (or the thumb hole on the player's side) at a height above the foot end."""
    x, z = AT[bone], depth if back else -depth
    f.orb(id, bone, (x, FOOT + u, z), (r, r, .004), ink, material, (2.1 - z + .004 if not back else 1.9 - z, x + r, FOOT + u + r), steps=5)


def peg(f, bone, collar, pin, top):
    """📍️ A peg of the board with its collar, hidden inside the foot of its recorder until that is lifted off."""
    f.turned(f"peg-{bone}", f"peg-{bone}", [(0, 0), (0, collar), (.004, collar), (.005, collar - .001), (.005, pin), (top - .004, pin * .8), (top, pin * .45), (top, 0)], BB, BEECH, (2 + collar, AT[bone] + collar, .027 + top))


def s50():
    f = Fig(SLUG, FOLDER, 50, pen=.13)
    f.slab("board", RACK, [(-.31, 0), (.31, 0), (.31, .02), (.303, .027), (-.303, .027), (-.31, .02)], -.1, .1, TE, BEECH, (2.1, .31, .027))
    f.board("rack-sticker", RACK, [(.27, -.09), (.35, -.09), (.35, -.062), (.342, -.055), (.27, -.055)], .027, .031, CR, PAPER, (2.09, .04, .031))
    f.slab("rack-scuff", RACK, [(-.306, .005), (-.16, .004), (-.175, .014), (-.22, .02), (-.27, .016), (-.306, .02)], -.103, -.1, MU, BEECH, (2.103, -.16, .02))
    peg(f, SO, .0145, .0045, .06)
    peg(f, AL, .021, .006, .08)
    peg(f, TN, .0265, .008, .11)
    peg(f, BA, .037, .011, .15)
    joint(f, "soprano-foot", SO, [(0, .015), (.003, .0165), (.008, .015), (.02, .0115), (.034, .0105), (.04, .015), (.051, .015), (.055, .012)], MU, PEAR)
    joint(f, "soprano-middle", SO, [(.055, .0105), (.205, .0125)], MU, PEAR)
    joint(f, "soprano-head", SO, [(.205, .0145), (.208, .016), (.217, .016), (.224, .0135), (.232, .0125), (.29, .014)], MU, PEAR)
    beak(f, SO, [(.29, .014, .014, 0), (.302, .013, .0125, .0015), (.313, .012, .0095, .0045), (.325, .011, .0053, .0087)], OR, PEARW)
    face(f, "soprano-window", SO, [(-.006, .2575), (.006, .2575), (.004, .2775), (-.004, .2775)], .016, .01, BB, PEAR)
    face(f, "soprano-sticker", SO, [(-.007, .238), (.007, .238), (.007, .254), (-.007, .254)], .0175, .011, CR, PAPER)
    for i, u in enumerate([.188, .166, .143, .116, .094, .073]):
        hole(f, f"soprano-hole-{i + 1}", SO, u, .0115, .005, material=PEAR)
    hole(f, "soprano-thumb-hole", SO, .196, .0115, .005, material=PEAR, back=True)
    joint(f, "alto-foot", AL, [(0, .0215), (.004, .023), (.011, .021), (.028, .0155), (.05, .0145), (.058, .0205), (.074, .0205), (.08, .017)], MU, PEAR)
    joint(f, "alto-middle", AL, [(.08, .014), (.3, .0165)], MU, PEAR)
    joint(f, "alto-head", AL, [(.3, .021), (.304, .0225), (.318, .0225), (.328, .0185), (.34, .0175), (.428, .019)], MU, PEAR)
    beak(f, AL, [(.428, .019, .019, 0), (.444, .0176, .017, .002), (.459, .0162, .0128, .0062), (.475, .0148, .0072, .0118)], OR, PEARW)
    face(f, "alto-window", AL, [(-.008, .385), (.008, .385), (.005, .411), (-.005, .411)], .021, .014, BB, PEAR)
    face(f, "alto-sticker", AL, [(-.009, .345), (.009, .345), (.009, .375), (-.009, .375)], .0225, .014, CR, PAPER)
    for i, u in enumerate([.275, .243, .209, .17, .138, .107]):
        hole(f, f"alto-hole-{i + 1}", AL, u, .0155, .006, material=PEAR)
    hole(f, "alto-thumb-hole", AL, .287, .0155, .006, material=PEAR, back=True)
    joint(f, "tenor-foot", TN, [(0, .027), (.006, .0285), (.015, .0265), (.04, .019), (.071, .018), (.083, .026), (.106, .026), (.115, .022)], OR, MAPLE)
    joint(f, "tenor-middle", TN, [(.115, .0175), (.415, .021)], OR, MAPLE)
    joint(f, "tenor-head", TN, [(.415, .0265), (.42, .028), (.439, .028), (.452, .023), (.468, .0215), (.585, .0235)], OR, MAPLE)
    beak(f, TN, [(.585, .0235, .0235, 0), (.605, .0218, .021, .0025), (.625, .02, .0159, .0076), (.645, .0183, .0089, .0146)], BB, MAPLEW)
    face(f, "tenor-window", TN, [(-.01, .5295), (.01, .5295), (.006, .5615), (-.006, .5615)], .0255, .018, BB, MAPLE)
    face(f, "tenor-sticker", TN, [(-.012, .49), (-.012, .515), (.012, .515), (.012, .478), (.005, .484), (.001, .474), (-.005, .486)], .0265, .017, CR, PAPER)
    for i, u in enumerate([.373, .33, .284, .231, .187, .145]):
        hole(f, f"tenor-hole-{i + 1}", TN, u, .019, .007, material=MAPLE)
    hole(f, "tenor-thumb-hole", TN, .39, .0195, .007, material=MAPLE, back=True)
    f.orb("tenor-key-saddle", TN, (.075, .127, -.027), (.006, .005, .005), BB, BRASS, (2.132, .081, .132), steps=5)
    f.orb("tenor-key-cup", TK, (.075, .09, -.025), (.012, .012, .006), MU, BRASS, (2.131, .087, .102), steps=5)
    f.path("tenor-key-lever", TK, [(.075, .133, -.032, .0035), (.075, .096, -.032, .005)], MU, BRASS, (2.137, .08, .133), n=4)
    joint(f, "bass-foot", BA, [(0, .0375), (.01, .039), (.024, .037), (.066, .026), (.118, .0245), (.137, .034), (.175, .034), (.19, .03)], OR, MAPLE)
    joint(f, "bass-middle", BA, [(.19, .0235), (.6, .028)], OR, MAPLE)
    joint(f, "bass-head", BA, [(.6, .0345), (.608, .036), (.635, .036), (.655, .03), (.678, .0285), (.85, .031)], OR, MAPLE)
    joint(f, "bass-cap", BA, [(.85, .033), (.856, .035), (.905, .035), (.92, .03), (.93, .017)], BB, MAPLE)
    f.path("bass-bocal", BO, [(.225, .95, 0, .005), (.225, .982, 0, .005), (.225, .996, .005, .005), (.225, 1.006, .014, .005), (.225, 1.011, .028, .005), (.225, 1.011, .045, .005), (.225, 1.006, .062, .0045), (.225, .997, .076, .004), (.225, .986, .088, .0035)], MU, BRASS, (1.95, .23, 1.016))
    f.orb("bass-strap-eye", BA, (.225, .532, .031), (.006, .007, .007), MU, BRASS, (1.962, .231, .539), steps=5)
    face(f, "bass-window", BA, [(-.013, .7675), (.013, .7675), (.008, .8075), (-.008, .8075)], .033, .024, BB, MAPLE)
    face(f, "bass-sticker", BA, [(-.016, .69), (.016, .69), (.016, .737), (.008, .745), (-.016, .745)], .034, .024, CR, PAPER)
    for i, u in enumerate([.545, .48, .415, .335, .27, .21]):
        hole(f, f"bass-hole-{i + 1}", BA, u, .0255, .008, material=MAPLE)
    hole(f, "bass-thumb-hole", BA, .565, .026, .008, material=MAPLE, back=True)
    f.orb("bass-key-saddle", BA, (.225, .192, -.035), (.007, .006, .006), BB, BRASS, (2.141, .232, .198), steps=5)
    f.orb("bass-key-cup", BK, (.225, .127, -.031), (.016, .016, .007), MU, BRASS, (2.138, .241, .143), steps=5)
    f.path("bass-key-lever", BK, [(.225, .199, -.04, .004), (.225, .138, -.04, .0065)], MU, BRASS, (2.146, .232, .199), n=4)
    drawn = decisions(
        ("An organ-pipe row of four turned recorders on a teal board: soprano and alto in mustard with burnt-orange beaks, tenor in burnt orange with a dark beak, the tall bass in burnt orange under a dark domed cap with a mustard crook bending back. Dark windows and finger holes, a cream sticker on every head, mustard keys low on tenor and bass.", "Eine Orgelpfeifenreihe aus vier gedrechselten Blockflöten auf einem petrolfarbenen Brett: Sopran und Alt senfgelb mit gebranntorangen Schnäbeln, der Tenor gebranntorange mit dunklem Schnabel, der hohe Bass gebranntorange unter einer dunklen gewölbten Kappe mit einem senfgelben, nach hinten gebogenen S-Bogen. Dunkle Aufschnitte und Grifflöcher, auf jedem Kopf ein cremefarbener Aufkleber, senfgelbe Klappen unten an Tenor und Bass."),
        ("Envelope 0.62 x 0.2 x 1.016 m. Every pipe keeps its bell rim, socket ring and head bulge, the waists are turned 2 to 5 mm thinner than the real joints (bass foot 49 mm instead of 54 mm) and the middle joints taper towards the foot; finger holes are beads of 10 to 16 mm (true 6 to 10 mm); the crook is a 10 mm tube thinning to 7 mm at the lip (true 6 mm); key levers are wedges of 7 to 13 mm (true 6 and 8 mm).", "Hüllmass 0,62 x 0,2 x 1,016 m. Jede Pfeife behält Becherrand, Zapfenwulst und Kopfwulst, die Taillen sind 2 bis 5 mm dünner gedrechselt als die echten Teile (Bassfuss 49 statt 54 mm) und die Mittelstücke verjüngen sich zum Fuss; die Grifflöcher sind Perlen von 10 bis 16 mm (wahr 6 bis 10 mm); der S-Bogen ist ein 10-mm-Rohr, das sich zur Lippe auf 7 mm verjüngt (wahr 6 mm); die Klappenhebel sind Keile von 7 bis 13 mm (wahr 6 und 8 mm)."),
        ("Window and labium ramp are one dark trapezoid per head; the worn beaks are the burnt-orange and dark tips; the stickers are cream plates, the tenor's torn off along its lower edge, the bass's and the board's with a cut corner; the scuffed front edge of the board is a ragged mustard strip of bare wood; each key is a cup, a wedge lever and a dark saddle; seven finger holes are six per pipe and a thumb hole behind.", "Aufschnitt und Labiumrampe sind je Kopf ein dunkles Trapez; die abgegriffenen Schnäbel sind die gebranntorangen und dunklen Spitzen; die Aufkleber sind cremefarbene Platten, der des Tenors an der Unterkante abgerissen, der des Basses und der des Bretts mit abgeschnittener Ecke; die abgewetzte Vorderkante des Bretts ist ein ausgefranster senfgelber Streifen blanken Holzes; jede Klappe ist ein Deckel, ein Keilhebel und ein dunkler Sattel; aus sieben Grifflöchern werden sechs je Pfeife und ein Daumenloch hinten."),
        ("Seventh holes and double holes, key touches, bores and windways, the chamfer of the long board edges, tenon lapping.", "Siebte Löcher und Doppellöcher, Klappendrücker, Bohrungen und Kernspalte, die Fase der langen Brettkanten, Zapfenwicklung."))
    modelled = decisions(
        ("The same cut-out in the round: 67 unlit solids on board, pegs, four recorders, two keys and the crook.", "Derselbe Scherenschnitt als Körper: 67 unbeleuchtete Volumen an Brett, Zapfen, vier Flöten, zwei Klappen und S-Bogen."),
        ("Joints, cap and pegs are lathe work about their bones; beaks are lofts cut away on the lip side; windows, stickers, board and scuff are extruded plates; holes, key cups, saddles and strap eye are beads; the crook is a tube through nine hand-set stations.", "Flötenteile, Kappe und Zapfen sind Drechselarbeit um ihre Knochen; die Schnäbel sind auf der Lippenseite abgeschrägte Lofts; Aufschnitte, Aufkleber, Brett und Abrieb sind extrudierte Platten; Löcher, Klappendeckel, Sättel und Gurtöse sind Perlen; der S-Bogen ist ein Rohr durch neun von Hand gesetzte Stationen."),
        ("Windows and stickers stand 2 to 4 mm proud of the heads, finger holes are beads half sunk into the wood.", "Aufschnitte und Aufkleber stehen 2 bis 4 mm vor den Köpfen, die Grifflöcher sind halb ins Holz versenkte Perlen."),
        ("Bores, windways and key touches have no solid.", "Bohrungen, Kernspalte und Klappendrücker haben kein Volumen."))
    f.write(drawn, modelled, NOTES)


def s100():
    f = Fig(SLUG, FOLDER, 100, pen=.1)
    f.slab("board", RACK, [(-.31, 0), (.31, 0), (.31, .027), (-.31, .027)], -.1, .1, TE, BEECH, (2.1, .31, .027))
    f.board("rack-sticker", RACK, [(.27, -.095), (.35, -.095), (.35, -.055), (.27, -.055)], .027, .033, CR, PAPER, (2.095, .04, .033))
    for bone, collar, pin, top in [(SO, .0145, .008, .06), (AL, .021, .008, .08), (TN, .0265, .009, .11), (BA, .037, .011, .15)]:
        f.turned(f"peg-{bone}", f"peg-{bone}", [(0, 0), (0, collar), (.005, collar), (.005, pin), (top, pin), (top, 0)], BB, BEECH, (2 + collar, AT[bone] + collar, .027 + top))
    joint(f, "soprano-body", SO, [(0, .0165), (.009, .015), (.028, .011), (.04, .015), (.055, .015), (.066, .0105), (.205, .0125)], MU, PEAR)
    joint(f, "soprano-head", SO, [(.205, .016), (.218, .016), (.228, .013), (.29, .014)], MU, PEAR)
    beak(f, SO, [(.29, .014, .014, 0), (.308, .0125, .011, .003), (.325, .011, .0053, .0087)], OR, PEARW)
    face(f, "soprano-window", SO, [(-.008, .25), (.008, .25), (.006, .28), (-.006, .28)], .017, .009, BB, PEAR)
    joint(f, "alto-body", AL, [(0, .023), (.012, .021), (.04, .0145), (.057, .0205), (.08, .0205), (.092, .014), (.3, .0165)], MU, PEAR)
    joint(f, "alto-head", AL, [(.3, .0225), (.32, .0225), (.334, .0175), (.428, .019)], MU, PEAR)
    beak(f, AL, [(.428, .019, .019, 0), (.452, .017, .015, .004), (.475, .0148, .0072, .0118)], OR, PEARW)
    face(f, "alto-window", AL, [(-.01, .38), (.01, .38), (.007, .412), (-.007, .412)], .022, .013, BB, PEAR)
    joint(f, "tenor-body", TN, [(0, .0285), (.017, .0265), (.058, .018), (.082, .026), (.115, .026), (.128, .0175), (.415, .021)], OR, MAPLE)
    joint(f, "tenor-head", TN, [(.415, .028), (.442, .028), (.46, .0215), (.585, .0235)], OR, MAPLE)
    beak(f, TN, [(.585, .0235, .0235, 0), (.615, .021, .0187, .0048), (.645, .0183, .0089, .0146)], BB, MAPLEW)
    face(f, "tenor-window", TN, [(-.012, .525), (.012, .525), (.008, .562), (-.008, .562)], .027, .017, BB, MAPLE)
    face(f, "tenor-sticker", TN, [(-.015, .49), (-.015, .518), (.015, .518), (.015, .476)], .028, .016, CR, PAPER)
    f.path("tenor-key", TK, [(.075, .133, -.034, .008), (.075, .086, -.031, .012)], MU, BRASS, (2.143, .087, .133), n=4)
    joint(f, "bass-body", BA, [(0, .039), (.028, .037), (.095, .0245), (.134, .034), (.19, .034), (.203, .0235), (.6, .028)], OR, MAPLE)
    joint(f, "bass-head", BA, [(.6, .036), (.64, .036), (.666, .0285), (.85, .031)], OR, MAPLE)
    joint(f, "bass-cap", BA, [(.85, .035), (.912, .035), (.93, .02)], BB, MAPLE)
    f.path("bass-bocal", BO, [(.225, .95, 0, .01), (.225, .984, 0, .01), (.225, 1.002, .014, .01), (.225, 1.006, .04, .01), (.225, .996, .066, .01), (.225, .984, .084, .01)], MU, BRASS, (1.906, .235, 1.016))
    face(f, "bass-window", BA, [(-.015, .765), (.015, .765), (.01, .81), (-.01, .81)], .035, .023, BB, MAPLE)
    face(f, "bass-sticker", BA, [(-.018, .685), (.018, .685), (.018, .745), (-.018, .745)], .036, .023, CR, PAPER)
    f.path("bass-key", BK, [(.225, .199, -.043, .009), (.225, .122, -.039, .015)], MU, BRASS, (2.154, .24, .199), n=4)
    for bone, material, depth, r, heights in [(SO, PEAR, .011, .007, (.188, .143, .094)), (AL, PEAR, .015, .008, (.275, .209, .138)), (TN, MAPLE, .019, .009, (.373, .284, .187)), (BA, MAPLE, .025, .01, (.545, .415, .27))]:
        for i, u in enumerate(heights):
            hole(f, f"{bone}-hole-{i + 1}", bone, u, depth, r, material=material)
    drawn = decisions(
        ("Poster cut: four turned pipes of rising height on a teal board, two in mustard with burnt-orange beaks, two in burnt orange with a dark beak and a dark cap, a mustard crook and two mustard key wedges, dark windows and three dark holes per pipe.", "Plakatschnitt: vier gedrechselte Pfeifen steigender Höhe auf einem petrolfarbenen Brett, zwei senfgelb mit gebranntorangen Schnäbeln, zwei gebranntorange mit dunklem Schnabel und dunkler Kappe, ein senfgelber S-Bogen und zwei senfgelbe Klappenkeile, dunkle Aufschnitte und drei dunkle Löcher je Pfeife."),
        ("Envelope 0.62 x 0.2 x 1.016 m. The crook is drawn as a 20 mm tube (true 6 mm) and its bend lowered by 5 mm so that it stays under the real top; keys are wedges of 16 to 24 mm and 18 to 30 mm (true levers 6 and 8 mm, cups 20 and 28 mm); holes are beads of 14 to 20 mm (true 6 to 10 mm); windows are 16 to 30 mm wide and 30 to 45 mm high (true 10 to 20 mm wide); peg pins are 16 to 22 mm (true 7 to 20 mm).", "Hüllmass 0,62 x 0,2 x 1,016 m. Der S-Bogen ist als 20-mm-Rohr gezeichnet (wahr 6 mm) und sein Bogen um 5 mm gesenkt, damit er unter der wahren Oberkante bleibt; die Klappen sind Keile von 16 auf 24 mm und von 18 auf 30 mm (wahr Hebel 6 und 8 mm, Deckel 20 und 28 mm); die Löcher sind Perlen von 14 bis 20 mm (wahr 6 bis 10 mm); die Aufschnitte sind 16 bis 30 mm breit und 30 bis 45 mm hoch (wahr 10 bis 20 mm breit); die Zapfenstifte messen 16 bis 22 mm (wahr 7 bis 20 mm)."),
        ("Against 1:50: foot and middle joint of each pipe are one turned body; holes counted down from six to three per pipe and enlarged; cup, lever and saddle of a key are one wedge; stickers counted down from five to three (tenor, bass, board); the beaks have three sections; the board is a plain plate.", "Gegenüber 1:50: Fuss und Mittelstück jeder Pfeife sind ein gedrechselter Körper; Löcher von sechs auf drei je Pfeife reduziert und vergrössert; Deckel, Hebel und Sattel einer Klappe sind ein Keil; Aufkleber von fünf auf drei reduziert (Tenor, Bass, Brett); die Schnäbel haben drei Querschnitte; das Brett ist eine schlichte Platte."),
        ("Thumb holes, strap eye, the scuff of the board, stickers of soprano and alto, the cut corners.", "Daumenlöcher, Gurtöse, der Abrieb am Brett, die Aufkleber von Sopran und Alt, die abgeschnittenen Ecken."))
    modelled = decisions(
        ("The poster cut in the round: 39 unlit solids.", "Der Plakatschnitt als Körper: 39 unbeleuchtete Volumen."),
        ("Lathe work for bodies, heads, cap and pegs, lofts for beaks, plates for windows and stickers, beads for holes, square wedges for the keys, a tube through six stations for the crook.", "Drechselarbeit für Körper, Köpfe, Kappe und Zapfen, Lofts für die Schnäbel, Platten für Aufschnitte und Aufkleber, Perlen für die Löcher, Vierkantkeile für die Klappen, ein Rohr durch sechs Stationen für den S-Bogen."),
        ("Each key stays on its own bone and still tips; the crook rides on its bone at the cap.", "Jede Klappe bleibt an ihrem eigenen Knochen und kippt weiter; der S-Bogen fährt an seinem Knochen auf der Kappe mit."),
        ("Thumb holes, strap eye and scuff have no solid.", "Daumenlöcher, Gurtöse und Abrieb haben kein Volumen."))
    f.write(drawn, modelled)


def s200():
    f = Fig(SLUG, FOLDER, 200, pen=.07)
    f.slab("board", RACK, [(-.31, 0), (.31, 0), (.31, .032), (-.31, .032)], -.1, .1, TE, BEECH, (2.1, .31, .032))
    f.board("rack-sticker", RACK, [(.26, -.098), (.36, -.098), (.36, -.048), (.26, -.048)], .032, .042, CR, PAPER, (2.098, .05, .042))
    joint(f, "soprano-body", SO, [(0, .02), (.03, .018), (.205, .018)], MU, PEAR)
    joint(f, "soprano-head", SO, [(.205, .02), (.225, .018), (.29, .018)], MU, PEAR)
    beak(f, SO, [(.29, .018, .018, 0), (.325, .014, .009, .008)], OR, PEARW)
    joint(f, "alto-body", AL, [(0, .023), (.036, .018), (.08, .0205), (.085, .018), (.3, .018)], MU, PEAR)
    joint(f, "alto-head", AL, [(.3, .0225), (.326, .019), (.428, .019)], MU, PEAR)
    beak(f, AL, [(.428, .019, .019, 0), (.475, .0148, .009, .01)], OR, PEARW)
    joint(f, "tenor-body", TN, [(0, .0285), (.052, .019), (.115, .025), (.12, .019), (.415, .0215)], OR, MAPLE)
    joint(f, "tenor-head", TN, [(.415, .028), (.449, .0225), (.585, .0235)], OR, MAPLE)
    beak(f, TN, [(.585, .0235, .0235, 0), (.645, .0183, .009, .0145)], BB, MAPLEW)
    f.board("tenor-key", TK, [(-.05, -.018), (-.05, .018), (.006, .012), (.006, -.012)], -.003, .011, MU, BRASS, (2.141, .093, .133))
    joint(f, "bass-body", BA, [(0, .039), (.085, .026), (.19, .033), (.196, .025), (.6, .0285)], OR, MAPLE)
    joint(f, "bass-head", BA, [(.6, .036), (.65, .03), (.85, .031)], OR, MAPLE)
    joint(f, "bass-cap", BA, [(.85, .035), (.905, .035), (.93, .024)], BB, MAPLE)
    f.path("bass-bocal", BO, [(.225, .945, 0, .018), (.225, .982, 0, .018), (.225, .998, .03, .018), (.225, .98, .062, .018), (.225, .962, .078, .018)], MU, BRASS, (1.904, .243, 1.016))
    face(f, "bass-sticker", BA, [(-.02, .68), (.02, .68), (.02, .75), (-.02, .75)], .04, .022, CR, PAPER)
    f.board("bass-key", BK, [(-.085, -.022), (-.085, .022), (.006, .014), (.006, -.014)], -.004, .012, MU, BRASS, (2.15, .247, .198))
    drawn = decisions(
        ("Stencil: four pipes of rising height on a teal board, two mustard with burnt-orange tips, two burnt orange with a dark tip and a dark cap, the mustard crook hooked over the bass and two mustard key plates.", "Schablone: vier Pfeifen steigender Höhe auf einem petrolfarbenen Brett, zwei senfgelb mit gebranntorangen Spitzen, zwei gebranntorange mit dunkler Spitze und dunkler Kappe, der senfgelbe S-Bogen als Haken über dem Bass und zwei senfgelbe Klappenplatten."),
        ("Envelope 0.62 x 0.2 x 1.016 m. The board is 32 mm thick (true 27 mm) as in the realistic 1:200, so every pipe starts 5 mm higher inside it; soprano and alto are thickened to 36 mm at the middle joint (true 24 and 32 mm), the tenor to 38 mm (true 39 mm, kept); the crook is a 36 mm tube (true 6 mm) reaching 78 mm back instead of 88 mm; the keys are plates of 36 x 56 mm and 44 x 91 mm, 14 and 16 mm proud; the beak tips keep 18 mm in depth (true 11 to 18 mm).", "Hüllmass 0,62 x 0,2 x 1,016 m. Das Brett ist 32 mm stark (wahr 27 mm) wie in der realistischen Fassung 1:200, jede Pfeife beginnt also 5 mm höher in ihm; Sopran und Alt sind am Mittelstück auf 36 mm verdickt (wahr 24 und 32 mm), der Tenor auf 38 mm (wahr 39 mm, belassen); der S-Bogen ist ein 36-mm-Rohr (wahr 6 mm), das 78 statt 88 mm nach hinten reicht; die Klappen sind Platten von 36 x 56 mm und 44 x 91 mm, die 14 und 16 mm vorstehen; die Schnabelspitzen behalten 18 mm Tiefe (wahr 11 bis 18 mm)."),
        ("Against 1:100: bell, waist and socket of each body are four or five profile points; the beaks have two sections; each key is one plate; stickers counted down from three to two (bass, board), enlarged to 40 x 70 mm and 100 x 50 mm.", "Gegenüber 1:100: Becher, Taille und Zapfen jedes Körpers sind vier oder fünf Profilpunkte; die Schnäbel haben zwei Querschnitte; jede Klappe ist eine Platte; Aufkleber von drei auf zwei reduziert (Bass, Brett), auf 40 x 70 mm und 100 x 50 mm vergrössert."),
        ("Pegs, windows, finger holes, the sticker of the tenor.", "Zapfen, Aufschnitte, Grifflöcher, der Aufkleber des Tenors."))
    modelled = decisions(
        ("The stencil in the round: 18 unlit solids.", "Die Schablone als Körper: 18 unbeleuchtete Volumen."),
        ("Lathe work for bodies, heads and cap, two-section lofts for the beaks, plates for board, keys and stickers, one tube for the crook.", "Drechselarbeit für Körper, Köpfe und Kappe, Lofts aus zwei Querschnitten für die Schnäbel, Platten für Brett, Klappen und Aufkleber, ein Rohr für den S-Bogen."),
        ("The gaps between the pipes stay open; keys and crook keep their own bones.", "Die Lücken zwischen den Pfeifen bleiben offen; Klappen und S-Bogen behalten ihre eigenen Knochen."),
        ("Pegs, windows and holes have no solid.", "Zapfen, Aufschnitte und Löcher haben kein Volumen."))
    f.write(drawn, modelled)


def s500():
    f = Fig(SLUG, FOLDER, 500, pen=.07)
    f.slab("board", RACK, [(-.31, 0), (.31, 0), (.31, .032), (-.31, .032)], -.1, .1, TE, BEECH, (2.1, .31, .032))
    for bone, ink, material, tip, worn, top in [(SO, MU, PEAR, OR, PEARW, .325), (AL, MU, PEAR, OR, PEARW, .475), (TN, OR, MAPLE, BB, MAPLEW, .645), (BA, OR, MAPLE, BB, MAPLE, .93)]:
        x = AT[bone]
        f.stack(f"{bone}-body", bone, [(.032, x, .07, .04, 6), (FOOT + top - .09, x, .052, .04, 6)], ink, material, (2.04, x + .07, FOOT + top - .09))
        f.stack(f"{bone}-beak" if bone != BA else "bass-cap", bone, [(FOOT + top - .09, x, .052, .04, 6), (FOOT + top, x, .04, .04, 6)], tip, worn, (2.04, x + .052, FOOT + top))
    drawn = decisions(
        ("Pictogram: four tapering organ pipes of rising height on a teal bar, two mustard with burnt-orange tips, two burnt orange with dark tips.", "Piktogramm: vier sich verjüngende Orgelpfeifen steigender Höhe auf einem petrolfarbenen Balken, zwei senfgelb mit gebranntorangen Spitzen, zwei gebranntorange mit dunklen Spitzen."),
        ("Envelope 0.62 x 0.2 x 0.962 m. Inside the widening the realistic 1:500 states (150 mm along the row, 80 mm deep instead of 28 to 78 mm) each pipe is a block 80 mm deep that tapers from 140 mm at the board to 104 mm under its tip and 80 mm at the top, so the four stand 10 mm apart at the foot and open upwards; the tips are 90 mm high (the realistic 1:500 draws 75 mm); the board is 32 mm thick.", "Hüllmass 0,62 x 0,2 x 0,962 m. Innerhalb der Verbreiterung, die die realistische Fassung 1:500 angibt (150 mm in der Reihe, 80 mm tief statt 28 bis 78 mm), ist jede Pfeife ein 80 mm tiefer Block, der sich von 140 mm am Brett auf 104 mm unter der Spitze und 80 mm oben verjüngt; die vier stehen am Fuss 10 mm auseinander und öffnen sich nach oben; die Spitzen sind 90 mm hoch (die realistische Fassung 1:500 zeichnet 75 mm); das Brett ist 32 mm stark."),
        ("Against 1:200: body and head of each pipe are one tapered block, beak or cap its tip in the worn ink; the bass keeps its dark cap as the fourth tip.", "Gegenüber 1:200: Körper und Kopf jeder Pfeife sind ein verjüngter Block, Schnabel oder Kappe seine Spitze in der abgegriffenen Farbe; der Bass behält seine dunkle Kappe als vierte Spitze."),
        ("The crook (a 6 mm tube that would have to be drawn 80 mm thick), keys, stickers.", "Der S-Bogen (ein 6-mm-Rohr, das 80 mm stark gezeichnet werden müsste), Klappen, Aufkleber."))
    modelled = decisions(
        ("The pictogram in the round: 9 unlit solids.", "Das Piktogramm als Körper: 9 unbeleuchtete Volumen."),
        ("One plate for the board, two stacked boxy lofts per pipe.", "Eine Platte für das Brett, zwei gestapelte kantige Lofts je Pfeife."),
        ("Every pipe keeps its own bone, so the four still lift off and lean to the players.", "Jede Pfeife behält ihren eigenen Knochen, die vier heben sich also weiterhin ab und neigen sich zu den Spielenden."),
        ("Crook, keys and stickers have no solid.", "S-Bogen, Klappen und Aufkleber haben kein Volumen."))
    f.write(drawn, modelled)


if __name__ == "__main__":
    for scale in (s50, s100, s200, s500):
        scale()
