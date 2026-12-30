"""🚪️ Retro: reclaimed steel fire door in its corner frame, lashed upright to a timber transport frame on a pallet, every scale drawn for itself.

@see ../style-notes-retro.md
@see ../reports/reclaimed-fire-door.md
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

SLUG, FOLDER = "reclaimed-fire-door", "🧱️components/reclaimed-fire-door"
P, R, JH, JL, HD, LF, LV, ARM, LINK = "pallet", "rack", "jamb-hinge", "jamb-lock", "head", "leaf", "lever", "closer-arm", "closer-link"
STEEL, ALU, ZINC, NYLON, MORTAR, PINE, SAWN = "coated-sheet-steel", "closer-aluminium", "zinc-plated-steel", "black-polyamide", "old-mortar", "pallet-softwood", "sawn-softwood"
OR, MU, TE, BB, CR = "burnt-orange-flat", "mustard-flat", "teal-flat", "brown-black", "cream"
NOTES = {"en": "Retro rendition drawn by hand for each scale on the rig of the reclaimed fire door: a cream leaf with an orange rust band in a teal corner frame, a mustard closer box with a brown-black scissor arm, a brown-black lever, mustard and orange hinges, on a pallet and transport frame in burnt orange, mustard and brown-black.", "de": "Retro-Fassung, für jeden Massstab von Hand auf dem Rig der gebrauchten Feuerschutztür gezeichnet: ein cremefarbenes Blatt mit orangefarbenem Rostband in einer petrolfarbenen Eckzarge, ein senfgelber Schliesserkasten mit braunschwarzem Scherenarm, ein braunschwarzer Drücker, senfgelbe und orangefarbene Bänder, auf Palette und Transportgestell in Orange, Senfgelb und Braunschwarz."}


def order(z, x, y):
    """🧭️ Paint order of a part from its near lateral face (the elevation is seen from -z), its forward and its upper face."""
    return (2 - z, x, y)


def box(f, id, bone, x0, x1, y0, y1, z0, z1, ink, material, cut=0.0, **kw):
    """📦️ An upright plate seen in the elevation (ahead x0 to x1, up y0 to y1) between two lateral positions, its four corners cut by `cut`."""
    c = cut
    outline = [(x0, y0 + c), (x0 + c, y0), (x1 - c, y0), (x1, y0 + c), (x1, y1 - c), (x1 - c, y1), (x0 + c, y1), (x0, y1 - c)] if c else [(x0, y0), (x1, y0), (x1, y1), (x0, y1)]
    f.slab(id, bone, outline, z0, z1, ink, material, order(z0, x1, y1), **kw)


def s50():
    f = Fig(SLUG, FOLDER, 50)
    for i, (a, b) in enumerate([(-.4, -.3), (-.0725, .0725), (.3, .4)]):
        box(f, f"runner-{i}", P, 0, 1.2, 0, .022, a, b, MU, PINE, .006)
        for j, (x0, x1) in enumerate([(0, .145), (.5275, .6725), (1.055, 1.2)]):
            f.slab(f"block-{i}{j}", P, [(x0, .022), (x1, .022), (x1 - .008, .1), (x0 + .008, .1)], a, b, OR, PINE, order(a, x1, .1))
    for j, (x0, x1) in enumerate([(0, .145), (.5275, .6725), (1.055, 1.2)]):
        box(f, f"cross-{j}", P, x0, x1, .1, .122, -.4, .4, BB, PINE)
    for i, (a, b, ink) in enumerate([(-.4, -.255, OR), (-.2137, -.1137, MU), (-.0725, .0725, OR), (.1138, .2138, MU), (.255, .4, OR)]):
        box(f, f"deck-{i}", P, 0, 1.2, .122, .144, a, b, ink, PINE, .006)
    for i, x in enumerate([.05, 1.15]):
        f.stack(f"post-{i}", R, [(.144, x, .03, .04, 8), (1.2, x, .028, .035, 8), (2.25, x, .024, .028, 8)], OR, SAWN, order(.003, x + .03, 2.25), zc=.043)
        f.path(f"brace-{i}", R, [(.1 if i == 0 else 1.1, 1.46, .034, .02), (.1 if i == 0 else 1.1, .8, .19, .024), (.1 if i == 0 else 1.1, .172, .352, .028)], BB, SAWN, order(.01, .128 if i == 0 else 1.128, 1.48), n=5)
        x0, x1 = (.02, .1) if i == 0 else (1.1, 1.18)
        f.slab(f"cleat-{i}", R, [(x0, .144), (x1, .144), (x1, .178), (x1 - .012, .189), (x0 + .012, .189), (x0, .178)], -.125, -.065, MU, SAWN, order(-.125, x1, .189))
    box(f, "rail-top", R, .074, 1.126, 2.17, 2.25, .004, .043, MU, SAWN, .008)
    box(f, "rail-mid", R, .078, 1.122, 1, 1.08, .004, .043, MU, SAWN)
    box(f, "jamb-hinge", JH, .066, .118, .144, 2.186, -.065, .003, TE, STEEL)
    box(f, "jamb-hinge-stop", JH, .118, .142, .144, 2.11, -.026, .003, TE, STEEL)
    box(f, "jamb-lock", JL, 1.082, 1.134, .144, 2.186, -.065, .003, TE, STEEL)
    box(f, "jamb-lock-stop", JL, 1.058, 1.082, .144, 2.11, -.026, .003, TE, STEEL)
    box(f, "head", HD, .118, 1.082, 2.126, 2.186, -.065, .003, TE, STEEL)
    box(f, "head-stop", HD, .118, 1.082, 2.11, 2.126, -.026, .003, TE, STEEL)
    for i, (y0, y1) in enumerate([(.494, .604), (1.004, 1.074), (1.554, 1.684), (1.944, 2.004)]):
        f.slab(f"mortar-hinge-{i}", JH, [(.066, y0), (.066, y1), (.054, y1 - .012), (.048, (y0 + y1) / 2), (.055, y0 + .014)], -.05, -.004, CR, MORTAR, order(-.05, .066, y1))
    for i, (y0, y1) in enumerate([(.364, .454), (1.264, 1.404), (1.774, 1.854)]):
        f.slab(f"mortar-lock-{i}", JL, [(1.134, y0), (1.145, y0 + .012), (1.152, (y0 + y1) / 2), (1.144, y1 - .014), (1.134, y1)], -.05, -.004, CR, MORTAR, order(-.05, 1.152, y1))
    for i, (x0, x1) in enumerate([(.26, .37), (.74, .82)]):
        f.slab(f"mortar-head-{i}", HD, [(x0, 2.186), (x0 + .014, 2.198), ((x0 + x1) / 2, 2.204), (x1 - .012, 2.196), (x1, 2.186)], -.05, -.004, CR, MORTAR, order(-.05, x1, 2.204))
    box(f, "leaf-core", LF, .1205, 1.0795, .151, 2.123, -.065, -.028, CR, STEEL, role="detail")
    box(f, "leaf-lip", LF, .1075, 1.0925, .151, 2.136, -.082, -.065, CR, STEEL, role="detail")
    f.slab("rust-band", LF, [(.111, .155), (1.089, .155), (1.089, .2), (.95, .215), (.8, .196), (.6, .222), (.4, .2), (.25, .214), (.111, .19)], -.09, -.082, OR, STEEL, order(-.09, 1.089, .222))
    for i, (a, b) in enumerate([((.3, .52), (.62, .4)), ((.2, .9), (.34, 1.25)), ((.55, 1.3), (.9, 1.42)), ((.7, .62), (.95, .56)), ((.42, 1.9), (.6, 2))]):
        f.path(f"scratch-{i}", LF, [(a[0], a[1], -.084, .003), (b[0], b[1], -.084, .003)], BB, STEEL, order(-.091, max(a[0], b[0]), max(a[1], b[1])), slender=True)
    f.slab("sign-remnant", LF, [(.5, 1.694), (.7, 1.694), (.7, 1.74), (.66, 1.764), (.61, 1.75), (.56, 1.762), (.5, 1.745)], -.092, -.082, TE, STEEL, order(-.092, .7, 1.764))
    for i, (x, y) in enumerate([(.9, 1.9), (.98, 1.9), (.9, 1.97), (.98, 1.97)]):
        f.orb(f"fixing-hole-{i}", LF, (x, y, -.083), (.008, .008, .005), BB, STEEL, order(-.093, x + .008, y + .008))
    f.slab("closer-body", LF, [(.175, 2.066), (.185, 2.056), (.395, 2.056), (.405, 2.066), (.405, 2.116), (.175, 2.116)], -.127, -.082, MU, ALU, order(-.127, .405, 2.116))
    f.stack("closer-spindle", LF, [(2.116, .29, .012, .012, 2), (2.14, .29, .01, .01, 2)], BB, ZINC, order(-.1165, .302, 2.14), zc=-.1045)
    f.slab("closer-shoe", HD, [(.482, 2.138), (.532, 2.138), (.532, 2.164), (.526, 2.17), (.488, 2.17), (.482, 2.164)], -.095, -.065, MU, ZINC, order(-.095, .532, 2.17))
    f.path("closer-arm", ARM, [(.29, 2.131, -.1045, .014), (.4, 2.131, -.2, .011), (.507, 2.131, -.297, .009)], BB, ZINC, order(-.306, .516, 2.145), n=4)
    f.orb("closer-elbow", ARM, (.507, 2.138, -.297), (.012, .012, .012), MU, ZINC, order(-.309, .519, 2.15))
    f.path("closer-link", LINK, [(.507, 2.146, -.297, .008), (.507, 2.146, -.19, .009), (.507, 2.146, -.08, .01)], BB, ZINC, order(-.305, .517, 2.156), n=4)
    for i, y in enumerate([.401, 1.836]):
        f.stack(f"hinge-frame-{i}", JH, [(y, .086, .012, .012, 2), (y + .006, .086, .014, .014, 2), (y + .05, .086, .012, .012, 2)], MU, ZINC, order(-.1, .1, y + .05), zc=-.086)
        f.stack(f"hinge-leaf-{i}", LF, [(y + .05, .1, .012, .012, 2), (y + .094, .1, .014, .014, 2), (y + .1, .1, .009, .009, 2)], OR, ZINC, order(-.1, .114, y + .1), zc=-.086)
    for side, z0, z1, zn, zg in [("pull", -.092, -.082, (-.13, -.09), (-.152, -.128)), ("push", -.028, -.018, (-.02, .02), (.018, .042))]:
        f.slab(f"plate-{side}", LF, [(.9975, 1.082), (1.0055, 1.074), (1.0345, 1.074), (1.0425, 1.082), (1.0425, 1.236), (1.0345, 1.244), (1.0055, 1.244), (.9975, 1.236)], z0, z1, BB, NYLON, order(z0, 1.0425, 1.244))
        f.slab(f"lever-neck-{side}", LV, [(1.008, 1.182), (1.032, 1.182), (1.032, 1.206), (1.008, 1.206)], zn[0], zn[1], BB, NYLON, order(zn[0], 1.032, 1.206))
        f.slab(f"lever-grip-{side}", LV, [(1.034, 1.18), (1.034, 1.208), (.895, 1.201), (.89, 1.194), (.895, 1.187)], zg[0], zg[1], BB, NYLON, order(zg[0], 1.034, 1.208))
    f.orb("key-cylinder", LF, (1.02, 1.115, -.094), (.009, .009, .005), MU, ZINC, order(-.1, 1.029, 1.124))
    drawn = decisions(
        ("A tall cream door leaf in a teal corner frame standing on a pallet: mustard closer box with a dark scissor arm at the top hinge corner, a dark lever on its plate, orange posts showing beside the jambs under a mustard top rail, dark raking braces behind.", "Ein hohes cremefarbenes Türblatt in einer petrolfarbenen Eckzarge auf einer Palette: senfgelber Schliesserkasten mit dunklem Scherenarm an der oberen Bandecke, ein dunkler Drücker auf seinem Schild, orangefarbene Pfosten neben den Zargenholmen unter einem senfgelben Riegel, dahinter dunkle Streben."),
        ("Envelope 1.2 x 0.8 x 2.25 m. Posts taper from 80 x 60 mm at the foot to 56 x 48 mm at the top, braces from 56 mm at the foot to 40 mm; hinge barrels are 24 to 28 mm (true 18 mm) with a bead; the closer arm tapers from 28 to 18 mm (true 25 x 8 mm), the link is 16 to 20 mm; lever grips are wedges of 28 to 14 mm; pallet blocks are splayed by 8 mm.", "Hüllmass 1,2 x 0,8 x 2,25 m. Die Pfosten verjüngen sich von 80 x 60 mm am Fuss auf 56 x 48 mm oben, die Streben von 56 mm am Fuss auf 40 mm; die Bandrollen messen 24 bis 28 mm (wahr 18 mm) mit einem Wulst; der Schliesserarm verjüngt sich von 28 auf 18 mm (wahr 25 x 8 mm), die Lasche misst 16 bis 20 mm; die Drückergriffe sind Keile von 28 auf 14 mm; die Palettenklötze sind um 8 mm ausgestellt."),
        ("The frame section is a 52 mm block with a 24 mm stop per member; the rust is one ragged orange band along the bottom edge, five scratches are dark bars of 6 mm, the torn notice plate a teal plate with a ragged upper edge, the four fixing holes dark beads of 16 mm, the mortar nine cream lumps of up to 18 mm on the outer flanks of jambs and head (inside the hollow profile in reality); each hinge is a mustard frame barrel under an orange leaf barrel.", "Der Zargenquerschnitt ist ein 52-mm-Block mit einem 24-mm-Anschlag je Stab; der Rost ist ein ausgefranstes orangefarbenes Band an der Unterkante, fünf Kratzer sind dunkle Stäbe von 6 mm, das abgerissene Hinweisschild eine petrolfarbene Platte mit gerissener Oberkante, die vier Bohrlöcher dunkle Perlen von 16 mm, der Mörtel neun cremefarbene Brocken von bis zu 18 mm an den Aussenflanken von Holmen und Kopfstück (in Wirklichkeit im Hohlprofil); jedes Band ist eine senfgelbe Zargenrolle unter einer orangefarbenen Blattrolle."),
        ("Seal, strike plate, latch, screws, approval plate in the rebate, closer valves, sheet folds of the frame, nails and grain.", "Dichtung, Schliessblech, Falle, Schrauben, Zulassungsschild im Falz, Ventile des Schliessers, Blechkantungen der Zarge, Nägel und Maserung."))
    modelled = decisions(
        ("The same cut-out in the round: 73 unlit solids on pallet, transport frame, three frame members, leaf, lever and the two closer arms.", "Derselbe Scherenschnitt als Körper: 73 unbeleuchtete Volumen an Palette, Transportgestell, drei Zargenstäben, Blatt, Drücker und den zwei Schliesserarmen."),
        ("Plates extruded across the door for timber, frame, leaf, plates and levers; posts and hinge barrels stacked sections; braces and arms square bars through hand-set stations.", "Quer zur Tür extrudierte Platten für Holz, Zarge, Blatt, Schilder und Drücker; Pfosten und Bandrollen gestapelte Querschnitte; Streben und Arme Vierkantstäbe durch von Hand gesetzte Stationen."),
        ("Rust band, sign and plates stand 8 to 10 mm proud of the leaf, the fixing holes are beads on it.", "Rostband, Schild und Drückerschilder stehen 8 bis 10 mm vor dem Blatt, die Bohrlöcher sind Perlen darauf."),
        ("Seal, strike plate, latch, screws and the hollow of the frame profile have no solid.", "Dichtung, Schliessblech, Falle, Schrauben und der Hohlraum des Zargenprofils haben kein Volumen."))
    f.write(drawn, modelled, NOTES)


def s100():
    f = Fig(SLUG, FOLDER, 100, pen=.13)
    for i, (a, b) in enumerate([(-.4, -.3), (-.07, .07), (.3, .4)]):
        f.slab(f"skid-{i}", P, [(0, 0), (1.2, 0), (1.2, .1), (1.06, .1), (1.06, .03), (.67, .03), (.67, .1), (.53, .1), (.53, .03), (.14, .03), (.14, .1), (0, .1)], a, b, OR, PINE, order(a, 1.2, .1))
    for j, (x0, x1) in enumerate([(0, .14), (.53, .67), (1.06, 1.2)]):
        box(f, f"cross-{j}", P, x0, x1, .1, .122, -.4, .4, BB, PINE)
    for i, (a, b, ink) in enumerate([(-.4, -.26, OR), (-.21, -.11, MU), (-.07, .07, OR), (.11, .21, MU), (.26, .4, OR)]):
        box(f, f"deck-{i}", P, 0, 1.2, .122, .144, a, b, ink, PINE)
    for i, x in enumerate([.05, 1.15]):
        f.stack(f"post-{i}", R, [(.144, x, .03, .04, 8), (2.25, x, .025, .03, 8)], OR, SAWN, order(.003, x + .03, 2.25), zc=.043)
        f.path(f"brace-{i}", R, [(.1 if i == 0 else 1.1, 1.46, .034, .02), (.1 if i == 0 else 1.1, .174, .35, .028)], BB, SAWN, order(.01, .128 if i == 0 else 1.128, 1.48), n=5)
        x0, x1 = (.02, .1) if i == 0 else (1.1, 1.18)
        box(f, f"cleat-{i}", R, x0, x1, .144, .194, -.125, -.065, MU, SAWN)
    box(f, "rail-top", R, .075, 1.125, 2.17, 2.25, .004, .044, MU, SAWN)
    box(f, "rail-mid", R, .078, 1.122, 1, 1.08, .004, .044, MU, SAWN)
    box(f, "jamb-hinge", JH, .066, .118, .144, 2.186, -.065, .003, TE, STEEL)
    box(f, "jamb-hinge-stop", JH, .118, .142, .144, 2.11, -.027, .003, TE, STEEL)
    box(f, "jamb-lock", JL, 1.082, 1.134, .144, 2.186, -.065, .003, TE, STEEL)
    box(f, "jamb-lock-stop", JL, 1.058, 1.082, .144, 2.11, -.027, .003, TE, STEEL)
    box(f, "head", HD, .118, 1.082, 2.126, 2.186, -.065, .003, TE, STEEL)
    box(f, "head-stop", HD, .118, 1.082, 2.11, 2.126, -.027, .003, TE, STEEL)
    f.slab("mortar-hinge", JH, [(.066, 1.46), (.066, 1.68), (.05, 1.64), (.044, 1.56), (.052, 1.49)], -.055, -.005, CR, MORTAR, order(-.055, .066, 1.68))
    f.slab("mortar-lock", JL, [(1.134, 1.22), (1.15, 1.26), (1.156, 1.33), (1.148, 1.4), (1.134, 1.43)], -.055, -.005, CR, MORTAR, order(-.055, 1.156, 1.43))
    box(f, "leaf-core", LF, .1205, 1.0795, .151, 2.123, -.065, -.028, CR, STEEL, role="detail")
    box(f, "leaf-lip", LF, .1075, 1.0925, .151, 2.136, -.085, -.065, CR, STEEL, role="detail")
    f.slab("rust-band", LF, [(.112, .156), (1.088, .156), (1.088, .21), (.85, .235), (.55, .205), (.3, .24), (.112, .2)], -.1, -.085, OR, STEEL, order(-.1, 1.088, .24))
    for i, (a, b) in enumerate([((.28, .55), (.64, .4)), ((.52, 1.3), (.9, 1.44)), ((.2, .95), (.33, 1.3))]):
        f.path(f"scratch-{i}", LF, [(a[0], a[1], -.088, .005), (b[0], b[1], -.088, .005)], BB, STEEL, order(-.101, max(a[0], b[0]), max(a[1], b[1])), slender=True)
    f.slab("sign-remnant", LF, [(.48, 1.68), (.72, 1.68), (.72, 1.75), (.65, 1.78), (.57, 1.755), (.48, 1.775)], -.1, -.085, TE, STEEL, order(-.1, .72, 1.78))
    box(f, "closer-body", LF, .175, .405, 2.056, 2.116, -.127, -.085, MU, ALU)
    box(f, "closer-shoe", HD, .48, .534, 2.136, 2.172, -.095, -.065, MU, ZINC)
    f.path("closer-arm", ARM, [(.29, 2.126, -.1045, .014), (.507, 2.126, -.297, .01)], BB, ZINC, order(-.307, .517, 2.14), n=4)
    f.path("closer-link", LINK, [(.507, 2.146, -.297, .01), (.507, 2.146, -.08, .01)], BB, ZINC, order(-.307, .517, 2.156), n=4)
    for i, y in enumerate([.401, 1.836]):
        f.stack(f"hinge-{i}", JH, [(y, .09, .018, .018, 2), (y + .1, .09, .018, .018, 2)], MU, ZINC, order(-.104, .108, y + .1), zc=-.086)
    for side, zn, zg in [("pull", (-.13, -.085), (-.152, -.126)), ("push", (-.028, .02), (.016, .042))]:
        box(f, f"lever-neck-{side}", LV, 1.006, 1.034, 1.18, 1.208, zn[0], zn[1], BB, NYLON)
        f.slab(f"lever-grip-{side}", LV, [(1.034, 1.18), (1.034, 1.208), (.89, 1.204), (.89, 1.184)], zg[0], zg[1], BB, NYLON, order(zg[0], 1.034, 1.208))
    drawn = decisions(
        ("Poster cut: the cream leaf in its teal portal on comb-shaped orange skids, mustard closer box with a two-bar scissor, a dark lever, two mustard hinge blocks, orange posts and mustard rails.", "Plakatschnitt: das cremefarbene Blatt in seinem petrolfarbenen Portal auf kammförmigen orangefarbenen Kufen, senfgelber Schliesserkasten mit einer Schere aus zwei Stäben, ein dunkler Drücker, zwei senfgelbe Bandklötze, orangefarbene Pfosten und senfgelbe Riegel."),
        ("Envelope 1.2 x 0.8 x 2.25 m. The leaf overlap is drawn 20 mm (true 17 mm); hinges are 36 mm barrels of 100 mm (true 18 mm); closer arm 28 to 20 mm, link 20 mm (true 8 mm thick); lever necks and grips 28 and 26 mm (true 19 mm); posts taper from 80 x 60 to 60 x 50 mm.", "Hüllmass 1,2 x 0,8 x 2,25 m. Der Blattüberschlag ist 20 mm stark gezeichnet (wahr 17 mm); die Bänder sind 36-mm-Rollen von 100 mm (wahr 18 mm); Schliesserarm 28 bis 20 mm, Lasche 20 mm (wahr 8 mm stark); Drückerhals und Griff 28 und 26 mm (wahr 19 mm); die Pfosten verjüngen sich von 80 x 60 auf 60 x 50 mm."),
        ("Against 1:50: each runner and its three blocks are one comb-shaped skid; both halves of a hinge are one barrel; spindle, elbow and arm are one bar; scratches counted down from five to three of 10 mm, mortar lumps from nine to two of 220 mm standing 20 mm proud, the rust band grows to 85 mm, the torn plate to 240 mm.", "Gegenüber 1:50: jede Kufe und ihre drei Klötze sind eine kammförmige Kufe; beide Hälften eines Bandes sind eine Rolle; Achse, Gelenk und Arm sind ein Stab; Kratzer von fünf auf drei von 10 mm reduziert, Mörtelbrocken von neun auf zwei von 220 mm, die 20 mm vorstehen, das Rostband wächst auf 85 mm, das abgerissene Schild auf 240 mm."),
        ("Lever plates, key cylinder, fixing holes, mortar on the head, all chamfers.", "Drückerschilder, Schliesszylinder, Bohrlöcher, Mörtel am Kopfstück, alle Fasen."))
    modelled = decisions(
        ("The poster cut in the round: 44 unlit solids.", "Der Plakatschnitt als Körper: 44 unbeleuchtete Volumen."),
        ("Extruded combs for the skids, plates for deck, frame and leaf, tapered posts, square bars for braces and arms.", "Extrudierte Kämme für die Kufen, Platten für Deck, Zarge und Blatt, verjüngte Pfosten, Vierkantstäbe für Streben und Arme."),
        ("Rust band and torn plate stand 15 mm proud of the leaf.", "Rostband und abgerissenes Schild stehen 15 mm vor dem Blatt."),
        ("Plates, cylinder, holes and chamfers have no solid.", "Schilder, Zylinder, Löcher und Fasen haben kein Volumen."))
    f.write(drawn, modelled)


def s200():
    f = Fig(SLUG, FOLDER, 200, pen=.1)
    for i, (a, b) in enumerate([(-.4, -.3), (-.07, .07), (.3, .4)]):
        f.slab(f"skid-{i}", P, [(0, 0), (1.2, 0), (1.2, .1), (1.05, .1), (1.05, .05), (.68, .05), (.68, .1), (.52, .1), (.52, .05), (.15, .05), (.15, .1), (0, .1)], a, b, OR, PINE, order(a, 1.2, .1))
    box(f, "deck", P, 0, 1.2, .1, .144, -.4, .4, MU, PINE)
    for i, x in enumerate([.05, 1.15]):
        f.stack(f"post-{i}", R, [(.144, x, .03, .04, 8), (2.25, x, .027, .034, 8)], OR, SAWN, order(.003, x + .03, 2.25), zc=.043)
        f.path(f"brace-{i}", R, [(.1 if i == 0 else 1.1, 1.45, .04, .022), (.1 if i == 0 else 1.1, .18, .345, .03)], BB, SAWN, order(.01, .13 if i == 0 else 1.13, 1.48), n=5)
    box(f, "rail-top", R, .076, 1.124, 2.17, 2.25, .004, .054, MU, SAWN)
    box(f, "rail-mid", R, .078, 1.122, 1, 1.08, .004, .054, MU, SAWN)
    box(f, "jamb-hinge", JH, .066, .142, .144, 2.102, -.065, .003, TE, STEEL)
    box(f, "jamb-lock", JL, 1.058, 1.134, .144, 2.102, -.065, .003, TE, STEEL)
    box(f, "head", HD, .066, 1.134, 2.102, 2.178, -.065, .003, TE, STEEL)
    box(f, "leaf", LF, .1075, 1.0925, .151, 2.136, -.085, -.028, CR, STEEL, role="detail")
    box(f, "rust-band", LF, .115, 1.085, .158, .24, -.135, -.085, OR, STEEL)
    box(f, "closer-body", LF, .175, .405, 2.04, 2.116, -.137, -.085, MU, ALU)
    f.path("closer-arm", ARM, [(.29, 2.131, -.1045, .018), (.507, 2.131, -.297, .018)], BB, ZINC, order(-.315, .525, 2.149), n=4)
    f.path("closer-link", LINK, [(.507, 2.158, -.297, .018), (.507, 2.158, -.08, .018)], BB, ZINC, order(-.315, .525, 2.176), n=4)
    for i, y in enumerate([.401, 1.836]):
        f.stack(f"hinge-{i}", JH, [(y, .092, .025, .025, 2), (y + .1, .092, .025, .025, 2)], MU, ZINC, order(-.111, .117, y + .1), zc=-.086)
    for side, z0, z1 in [("pull", -.152, -.085), ("push", -.028, .042)]:
        f.slab(f"lever-{side}", LV, [(1.032, 1.174), (1.032, 1.214), (.892, 1.212), (.892, 1.176)], z0, z1, BB, NYLON, order(z0, 1.032, 1.214))
    drawn = decisions(
        ("Stencil: a cream slab in a teal portal on a mustard deck over orange combs, the mustard closer box with its dark scissor, a dark lever bar, two mustard hinge dots, orange posts under a mustard rail.", "Schablone: eine cremefarbene Platte in einem petrolfarbenen Portal auf einem senfgelben Deck über orangefarbenen Kämmen, der senfgelbe Schliesserkasten mit seiner dunklen Schere, ein dunkler Drückerbalken, zwei senfgelbe Bandpunkte, orangefarbene Pfosten unter einem senfgelben Riegel."),
        ("Envelope 1.2 x 0.8 x 2.25 m. The leaf is one 57 mm slab; closer arm and link are 36 mm bars (true 25 x 8 and 20 x 8 mm), as the realistic 1:200 widens them to 30 mm; levers are 36 x 67 mm bars (true 19 mm); hinges are 50 mm barrels (true 18 mm); the rails are 50 mm deep (true 40 mm), grown backwards; the runners under the blocks are 50 mm (true 22 mm); the rust band is 82 mm high and stands 50 mm proud; the closer box is 76 mm high (true 60 mm).", "Hüllmass 1,2 x 0,8 x 2,25 m. Das Blatt ist eine 57-mm-Platte; Schliesserarm und Lasche sind 36-mm-Stäbe (wahr 25 x 8 und 20 x 8 mm), so wie die realistische Fassung 1:200 sie auf 30 mm verbreitert; die Drücker sind Balken von 36 x 67 mm (wahr 19 mm); die Bänder sind 50-mm-Rollen (wahr 18 mm); die Riegel sind 50 mm tief (wahr 40 mm), nach hinten gewachsen; die Kufen unter den Klötzen messen 50 mm (wahr 22 mm); das Rostband ist 82 mm hoch und steht 50 mm vor; der Schliesserkasten ist 76 mm hoch (wahr 60 mm)."),
        ("Against 1:100: deck and cross boards are one mustard deck; face block and stop of each frame member are one bar; overlap and rebate body of the leaf are one slab; neck and grip of a lever are one bar per side; the rust band is a straight strip.", "Gegenüber 1:100: Deck- und Querbretter sind ein senfgelbes Deck; Block und Anschlag jedes Zargenstabs sind ein Stab; Überschlag und Falzkörper des Blattes sind eine Platte; Hals und Griff eines Drückers sind je Seite ein Balken; das Rostband ist ein gerader Streifen."),
        ("Cleats, closer shoe, mortar, scratches and the torn plate.", "Klötze am Fuss, Schliesserschuh, Mörtel, Kratzer und das abgerissene Schild."))
    modelled = decisions(
        ("The stencil in the round: 22 unlit solids.", "Die Schablone als Körper: 22 unbeleuchtete Volumen."),
        ("Three extruded combs under one deck plate, a portal of three bars around one slab, bars and barrels for the fittings.", "Drei extrudierte Kämme unter einer Deckplatte, ein Portal aus drei Stäben um eine Platte, Stäbe und Rollen für die Beschläge."),
        ("The fork openings of the pallet stay open; the scissor stays two bars on its own bones.", "Die Gabelöffnungen der Palette bleiben offen; die Schere bleibt zwei Stäbe an ihren eigenen Knochen."),
        ("Cleats, shoe, mortar and scratches have no solid.", "Klötze, Schuh, Mörtel und Kratzer haben kein Volumen."))
    f.write(drawn, modelled)


def s500():
    f = Fig(SLUG, FOLDER, 500, pen=.07)
    f.slab("pallet", P, [(0, 0), (1.2, 0), (1.2, .12), (1.176, .144), (.024, .144), (0, .12)], -.4, .4, OR, PINE, order(-.4, 1.2, .144))
    for i, (x0, x1) in enumerate([(.005, .08), (1.12, 1.195)]):
        box(f, f"post-{i}", R, x0, x1, .144, 2.25, .003, .083, MU, SAWN)
        xb = .118 if i == 0 else 1.082
        f.path(f"brace-{i}", R, [(xb, 1.44, .05, .0375), (xb, .2, .33, .0375)], OR, SAWN, order(.01, xb + .0375, 1.48), n=5)
    box(f, "rail-top", R, .08, 1.12, 2.17, 2.25, .003, .083, MU, SAWN)
    box(f, "jamb-hinge", JH, .066, .142, .144, 2.102, -.077, .003, TE, STEEL)
    box(f, "jamb-lock", JL, 1.058, 1.134, .144, 2.102, -.077, .003, TE, STEEL)
    box(f, "head", HD, .066, 1.134, 2.102, 2.178, -.077, .003, TE, STEEL)
    box(f, "leaf", LF, .142, 1.058, .144, 2.102, -.077, .003, CR, STEEL, role="detail", pen=.1)
    box(f, "closer", LF, .175, .532, 2.004, 2.102, -.262, -.077, MU, ALU)
    drawn = decisions(
        ("Pictogram: a cream leaf in a teal portal on an orange block, a mustard closer field at the top hinge corner, mustard posts and rail around it.", "Piktogramm: ein cremefarbenes Blatt in einem petrolfarbenen Portal auf einem orangefarbenen Block, ein senfgelbes Schliesserfeld an der oberen Bandecke, senfgelbe Pfosten und Riegel darum."),
        ("Envelope 1.2 x 0.8 x 2.25 m. Leaf and frame are drawn 80 mm thick (true 54 and 68 mm), grown towards the pull side as in the realistic 1:500; posts are 75 x 80 mm (true 60 x 80 mm), the top rail 80 mm deep (true 40 mm), braces 75 mm (true 40 mm); the closer field is 98 mm high (true 60 mm) and reaches 185 mm out for the folded arm.", "Hüllmass 1,2 x 0,8 x 2,25 m. Blatt und Zarge sind 80 mm stark gezeichnet (wahr 54 und 68 mm), zur Bandseite gewachsen wie in der realistischen Fassung 1:500; die Pfosten messen 75 x 80 mm (wahr 60 x 80 mm), der Riegel ist 80 mm tief (wahr 40 mm), die Streben 75 mm (wahr 40 mm); das Schliesserfeld ist 98 mm hoch (wahr 60 mm) und ragt für den gefalteten Arm 185 mm vor."),
        ("Against 1:200: combs and deck are one chamfered pallet block; the leaf stands flush in the portal; closer box, arm and link are one mustard field on the leaf; the timber changes ink so that three inks remain: posts and rail mustard, braces and pallet orange; the key line of the leaf is 0.05 mm.", "Gegenüber 1:200: Kämme und Deck sind ein gefaster Palettenblock; das Blatt steht bündig im Portal; Schliesserkasten, Arm und Lasche sind ein senfgelbes Feld am Blatt; das Holz wechselt die Farbe, damit drei Farben bleiben: Pfosten und Riegel senfgelb, Streben und Palette orange; die Konturlinie des Blattes misst 0,05 mm."),
        ("Mid rail, hinges, levers, rust band and every other trace of use.", "Mittelriegel, Bänder, Drücker, Rostband und jede andere Gebrauchsspur."))
    modelled = decisions(
        ("The pictogram in the round: 11 unlit solids in teal, burnt orange and mustard around a cream leaf.", "Das Piktogramm als Körper: 11 unbeleuchtete Volumen in Petrol, Orange und Senfgelb um ein cremefarbenes Blatt."),
        ("Extruded plates and two square braces.", "Extrudierte Platten und zwei Vierkantstreben."),
        ("The leaf keeps its own bone and still swings; the closer field rides on it.", "Das Blatt behält seinen eigenen Knochen und schwingt weiter; das Schliesserfeld fährt mit."),
        ("Mid rail, hinges, levers and traces have no solid.", "Mittelriegel, Bänder, Drücker und Spuren haben kein Volumen."))
    f.write(drawn, modelled)


if __name__ == "__main__":
    for scale in (s50, s100, s200, s500):
        scale()
