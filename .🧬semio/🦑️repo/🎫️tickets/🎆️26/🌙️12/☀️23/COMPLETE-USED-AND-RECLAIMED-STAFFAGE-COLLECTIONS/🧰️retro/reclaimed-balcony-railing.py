"""🌀️ Retro: reclaimed wrought-iron balcony railing leaning on its timber A-rest, every scale drawn for itself.

@see ../style-notes-retro.md
@see ../reports/reclaimed-balcony-railing.md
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

SLUG, FOLDER = "reclaimed-balcony-railing", "🧱️components/reclaimed-balcony-railing"
REST, BA, BB_, PANEL, FRIEZE, INFILL = "rest", "bearer-a", "bearer-b", "panel", "frieze", "infill"
IRON, RAIL, CUT, PINE, BEAR = "wrought-iron-painted", "handrail-iron", "wrought-iron-cut", "softwood-rest", "softwood-bearer"
OR, MU, TE, BB, CR = "burnt-orange-flat", "mustard-flat", "teal-flat", "brown-black", "cream"
PZ, UP = -.24511, .1
NOTES = {"en": "Retro rendition drawn by hand for each scale on the rig of the reclaimed balcony railing: a brown-black frame of rails, stiles and tapered balusters, a frieze of rings alternating teal and burnt orange under a teal handrail with a mustard worn crown, teal back-to-back C-scrolls that thin towards their volutes, mustard collars, burnt-orange cut lugs, rust runs and paint flakes, on an A-rest with burnt-orange near legs, mustard far legs and brown-black back rails, tie boards and bearers.", "de": "Retro-Fassung, für jeden Massstab von Hand auf dem Rig des gebrauchten Balkongeländers gezeichnet: ein braunschwarzer Rahmen aus Gurten, Pfosten und verjüngten Stäben, ein Fries aus abwechselnd petrolfarbenen und gebranntorangen Ringen unter einem petrolfarbenen Handlauf mit senfgelb abgegriffenem Scheitel, petrolfarbene Rücken an Rücken stehende C-Schnörkel, die zu ihren Voluten dünner werden, senfgelbe Bunde, gebranntorange abgetrennte Laschen, Rostläufer und Lackabplatzungen, auf einem A-Bock mit gebranntorangen vorderen Beinen, senfgelben hinteren Beinen und braunschwarzen Rückenlatten, Zangenbrettern und Lagerhölzern."}
BAYS = [.1587 + .2314 * i for i in range(10)]
BALUSTERS = [.2744 + .2314 * i for i in range(9)]


def order(z, x, y):
    """🧭️ Paint order of a part from its near lateral face (the elevation is seen from -z), its forward and its upper face."""
    return (2 - z, x, y)


def bar(f, id, bone, outline, half, ink, material, ahead=0.0, **kw):
    """🔩️ A flat piece of the panel: face outline (along the panel, height above its lower edge) of half depth `half`, set `ahead` of the panel plane towards the viewer of the elevation."""
    f.slab(id, bone, [(x, y + UP) for x, y in outline], PZ - half - ahead, PZ + half - ahead, ink, material, order(PZ - half - ahead, max(x for x, _ in outline), UP + max(y for _, y in outline)), **kw)


def rect(x0, x1, y0, y1, cut=0.0):
    """🔲️ A face outline with its corners cut by `cut`."""
    c = cut
    return [(x0, y0 + c), (x0 + c, y0), (x1 - c, y0), (x1, y0 + c), (x1, y1 - c), (x1 - c, y1), (x0 + c, y1), (x0, y1 - c)] if c else [(x0, y0), (x1, y0), (x1, y1), (x0, y1)]


def ring(x, y, outer, inner, n):
    """⭕️ A forged ring as one outline, open by a 3 mm saw cut where it sits on the frieze rail."""
    gap = math.degrees(.0015 / inner)
    return arc(x, y, outer, outer, -90 + gap, 270 - gap, n) + arc(x, y, inner, inner, 270 - gap, -90 + gap, n)


def scroll(x, side, y0, y1, off, r0, r1, turn, bend, w0, w1, n):
    """🌀️ A C-scroll as one outline: its straight back `off` beside the bay axis `x`, a volute at each end around the heights y0 and y1 curling to `side`, radius r0 shrinking to r1 over `turn` degrees (`bend` holds the outer turn wide), half bar width w0 thinning to w1 at the tips."""
    upper = []
    for i in range(n + 1):
        t = i / n
        a, r = math.radians(180 - turn * t), r0 - (r0 - r1) * t ** bend
        upper.append((off + r0 + r * math.cos(a), y1 + r * math.sin(a), w0 - (w0 - w1) * t))
    line = [(a, y0 + y1 - y, w) for a, y, w in reversed(upper)] + upper
    left, right = [], []
    for i, (a, y, w) in enumerate(line):
        p, q = line[max(i - 1, 0)], line[min(i + 1, len(line) - 1)]
        k = math.hypot(q[0] - p[0], q[1] - p[1])
        nx, ny = -(q[1] - p[1]) / k, (q[0] - p[0]) / k
        left.append((x + side * (a + nx * w), y + ny * w))
        right.append((x + side * (a - nx * w), y - ny * w))
    return left + right[::-1]


def leg(f, id, x, stations, ink, **kw):
    """🪜️ A raked leg of the A-rest through level cuts: (height, lateral centre, half thickness across, half width along the panel)."""
    f._loft(id, REST, [f.section(REST, (x, y, z), hz, hx, 12, kit.Z, kit.X) for y, z, hz, hx in stations], ink, PINE, order(min(z - hz for _, z, hz, _ in stations), x + max(hx for *_, hx in stations), stations[-1][0]), "body", kit.VIEWS, True, kw)


def rest(f, tie=True, far=MU):
    """🔺️ The A-rest of the sizes it has at 1:50 to 1:200: two bearers, four raked legs thinning to the foot, two back rails and, where kept, two tie boards."""
    for bone, x in [(BA, .4), (BB_, 2.0)]:
        f.slab(bone, bone, rect(x - .05, x + .05, 0, .1, .01), -.45, .45, BB, BEAR, order(-.45, x + .05, .1))
    for tag, x in [("a", .4), ("b", 2.0)]:
        leg(f, f"leg-near-{tag}", x, [(.1, -.194, .026, .03), (.846, -.0307, .0307, .04), (1.135, -.004, .004, .04)], OR)
        leg(f, f"leg-far-{tag}", x, [(.1, .194, .026, .03), (.846, .0307, .0307, .04), (1.135, .004, .004, .04)], far)
    f.slab("back-rail-upper", REST, rect(.3, 2.1, .884, .984, .012), .038, .064, BB, PINE, order(.038, 2.1, .984))
    f.slab("back-rail-lower", REST, rect(.3, 2.1, .1, .2, .012), .205, .231, BB, PINE, order(.205, 2.1, .2))
    if tie:
        for tag, x in [("a", .348), ("b", 2.052)]:
            f.stack(f"tie-{tag}", REST, [(.45, x, .012, .1456, 12), (.55, x, .012, .1244, 12)], BB, PINE, order(-.1456, x + .012, .55))


def s50():
    f = Fig(SLUG, FOLDER, 50, pen=.13)
    rest(f)
    f.run("handrail", FRIEZE, [(.03, 1.083, .008, .016, 3), (.07, 1.083, .014, .025, 3), (2.33, 1.083, .014, .025, 3), (2.37, 1.083, .008, .016, 3)], TE, RAIL, order(PZ - .025, 2.37, 1.097), zc=PZ)
    f.run("handrail-wear", FRIEZE, [(.52, 1.0965, .0015, .006, 2), (.8, 1.0965, .0035, .014, 2), (1.6, 1.0965, .0035, .014, 2), (1.93, 1.0965, .0015, .006, 2)], MU, RAIL, order(PZ - .026, 1.93, 1.1), zc=PZ)
    bar(f, "top-rail", FRIEZE, rect(.012, 2.388, .97, .98), .02, BB, IRON)
    bar(f, "frieze-rail", FRIEZE, rect(.05, 2.35, .847, .857), .02, BB, IRON)
    bar(f, "bottom-rail", PANEL, rect(.012, 2.388, 0, .01), .02, BB, IRON)
    bar(f, "stile-0", INFILL, [(.028, .01), (.052, .01), (.048, .97), (.032, .97)], .01, BB, IRON)
    bar(f, "stile-1", INFILL, [(2.348, .01), (2.372, .01), (2.368, .97), (2.352, .97)], .01, BB, IRON)
    for i, x in enumerate(BALUSTERS):
        bar(f, f"baluster-{i}", INFILL, [(x - .008, .01), (x + .008, .01), (x + .006, .847), (x - .006, .847)], .007, BB, IRON)
    for i in range(20):
        bar(f, f"ring-{i:02d}", FRIEZE, ring(.1075 + .115 * i, .9135, .0565, .0465, 16), .015, OR if i % 2 else TE, IRON)
    for i, x in enumerate(BAYS):
        bar(f, f"scroll-l-{i:02d}", INFILL, scroll(x, -1, .131, .728, .006, .046, .015, 420, 1.6, .006, .003, 16), .015, TE, IRON)
        bar(f, f"scroll-r-{i:02d}", INFILL, scroll(x, 1, .131, .728, .006, .046, .015, 420, 1.6, .006, .003, 16), .015, TE, IRON)
    for i, x in enumerate(BAYS):
        bar(f, f"collar-centre-{i}", INFILL, rect(x - .015, x + .015, .4175, .4415, .006), .02, MU, IRON)
    for i, x in enumerate(BALUSTERS):
        bar(f, f"collar-upper-{i}", INFILL, rect(x - .021, x + .021, .7185, .7405, .006), .02, MU, IRON)
        bar(f, f"collar-lower-{i}", INFILL, rect(x - .021, x + .021, .1185, .1405, .006), .02, MU, IRON)
    for i, (k, low, tip) in enumerate([(1, .6, .002), (4, .55, -.003), (6, .64, .001)]):
        x = BALUSTERS[k]
        bar(f, f"rust-run-{i}", INFILL, [(x - .006, .7185), (x + .006, .7185), (x + tip + .002, low + .03), (x + tip, low), (x + tip - .002, low + .04)], .002, OR, IRON, ahead=.009)
    for i, (x, y, h) in enumerate([(.04, .3, .022), (.04, .58, .016), (2.36, .44, .026)]):
        f.orb(f"paint-flake-{i}", INFILL, (x, y + UP, PZ - .009), (.007, h, .004), OR, IRON, order(PZ - .013, x + .007, y + UP + h), steps=5)
    bar(f, "lug-top-l", PANEL, [(0, .966), (.022, .966), (.022, .984), (.008, .984)], .02, OR, CUT)
    bar(f, "lug-top-r", PANEL, [(2.4, .966), (2.392, .984), (2.378, .984), (2.378, .966)], .02, OR, CUT)
    bar(f, "lug-bottom-l", PANEL, [(0, 0), (.022, 0), (.022, .016), (.009, .016)], .02, OR, CUT)
    bar(f, "lug-bottom-r", PANEL, [(2.4, 0), (2.391, .016), (2.378, .016), (2.378, 0)], .02, OR, CUT)
    for tag, x in [("l", .018), ("r", 2.382)]:
        f.orb(f"lead-remnant-{tag}", PANEL, (x, .012 + UP, PZ), (.01, .011, .026), MU, CUT, order(PZ - .026, x + .01, .023 + UP), steps=5)
    drawn = decisions(
        ("A long wrought-iron panel leaning on a timber A-rest: a dark frame of rails, stiles and balusters, a frieze of twenty rings alternating teal and burnt orange under a teal handrail with a mustard worn crown, and in every bay two teal C-scrolls back to back, tied by mustard collars. Burnt-orange cut lugs stick out at the four corners.", "Ein langes schmiedeeisernes Feld, an einen hölzernen A-Bock gelehnt: ein dunkler Rahmen aus Gurten, Pfosten und Stäben, ein Fries aus zwanzig abwechselnd petrolfarbenen und gebranntorangen Ringen unter einem petrolfarbenen Handlauf mit senfgelb abgegriffenem Scheitel, und in jedem Feld zwei petrolfarbene C-Schnörkel Rücken an Rücken, von senfgelben Bunden gehalten. An den vier Ecken ragen gebranntorange abgetrennte Laschen heraus."),
        ("Envelope 2.4 x 0.9 x 1.135 m. Scroll bars are 12 mm at the back and thin to 6 mm at the volute tip (true 8 mm throughout), the volutes keep their true reach of 100 mm and turn one and a sixth times; balusters taper from 16 mm at the bottom rail to 12 mm (true 14 mm), stiles from 24 to 16 mm (true 20 mm); rails are 10 mm (true 8 and 10 mm); rings are 113 mm with a 10 mm bar; the handrail is a lens of 28 x 50 mm that thins to 16 x 32 mm at both ends; the legs of the rest thin from 80 mm at the apex to 60 mm at the foot.", "Hüllmass 2,4 x 0,9 x 1,135 m. Die Schnörkelstäbe messen am Rücken 12 mm und werden zur Volutenspitze 6 mm dünn (wahr durchgehend 8 mm), die Voluten behalten ihre wahre Ausladung von 100 mm und drehen eine und eine Sechstel Windung; die Stäbe verjüngen sich von 16 mm am Untergurt auf 12 mm (wahr 14 mm), die Pfosten von 24 auf 16 mm (wahr 20 mm); die Gurte messen 10 mm (wahr 8 und 10 mm); die Ringe messen 113 mm mit einem 10-mm-Stab; der Handlauf ist eine Linse von 28 x 50 mm, die an beiden Enden auf 16 x 32 mm dünner wird; die Beine des Bocks werden von 80 mm am Scheitel auf 60 mm am Fuss dünner."),
        ("The worn crown of the handrail is a mustard strip of 28 mm over the middle 1.4 m; rust runs are three burnt-orange wedges under upper collars, 80 to 170 mm long; paint flakes are three burnt-orange beads on the stiles; the four lugs are burnt-orange stubs with an oblique cut, the two lower ones with a mustard lump of lead; each ring is one outline open by a 3 mm saw cut on the frieze rail; collars are 30 and 42 mm plates with cut corners; the back rails of the rest are upright boards, not tilted with the legs.", "Der abgegriffene Scheitel des Handlaufs ist ein senfgelber Streifen von 28 mm über die mittleren 1,4 m; die Rostläufer sind drei gebranntorange Keile unter oberen Bunden, 80 bis 170 mm lang; die Lackabplatzungen sind drei gebranntorange Perlen an den Pfosten; die vier Laschen sind gebranntorange Stummel mit schrägem Schnitt, die zwei unteren mit einem senfgelben Bleiklumpen; jeder Ring ist ein Umriss, auf dem Friesgurt durch einen 3-mm-Sägeschnitt geöffnet; die Bunde sind Platten von 30 und 42 mm mit abgeschnittenen Ecken; die Rückenlatten des Bocks sind stehende Bretter, nicht mit den Beinen geneigt."),
        ("All rivet heads, the moulding lines of the handrail, timber grain, nails of the rest.", "Alle Nietköpfe, die Profillinien des Handlaufs, Holzmaserung, Nägel des Bocks."))
    modelled = decisions(
        ("The same cut-out in the round: 106 unlit solids on the rest, the two bearers and the three bones of the panel, which leans 12 degrees against the near legs in the stored pose.", "Derselbe Scherenschnitt als Körper: 106 unbeleuchtete Volumen an Bock, den zwei Lagerhölzern und den drei Knochen des Feldes, das in der Lagerpose 12 Grad an den vorderen Beinen lehnt."),
        ("Rails, stiles, balusters, rings, scrolls, collars and lugs are plates extruded through the panel, 14 to 40 mm deep; the handrail and its worn crown are lens bars along the panel; legs are lofts through three level cuts, tie boards stacked sections, bearers and back rails plates.", "Gurte, Pfosten, Stäbe, Ringe, Schnörkel, Bunde und Laschen sind durch das Feld extrudierte Platten, 14 bis 40 mm tief; der Handlauf und sein abgegriffener Scheitel sind Linsenstäbe entlang des Feldes; die Beine sind Lofts durch drei waagrechte Schnitte, die Zangenbretter gestapelte Querschnitte, Lagerhölzer und Rückenlatten Platten."),
        ("Collars stand 5 mm proud of the scrolls on both faces, rust runs 4 mm proud of their baluster; flakes and lead lumps are beads.", "Die Bunde stehen beidseits 5 mm vor den Schnörkeln, die Rostläufer 4 mm vor ihrem Stab; Abplatzungen und Bleiklumpen sind Perlen."),
        ("Rivet heads and moulding lines have no solid.", "Nietköpfe und Profillinien haben kein Volumen."))
    f.write(drawn, modelled, NOTES)


def s100():
    f = Fig(SLUG, FOLDER, 100, pen=.1)
    rest(f)
    f.run("handrail", FRIEZE, [(.03, 1.084, .016, .025, 3), (2.37, 1.084, .016, .025, 3)], TE, RAIL, order(PZ - .025, 2.37, 1.1), zc=PZ)
    f.run("handrail-wear", FRIEZE, [(.6, 1.095, .005, .015, 2), (1.8, 1.095, .005, .015, 2)], MU, RAIL, order(PZ - .026, 1.8, 1.1), zc=PZ)
    bar(f, "frieze-rail", FRIEZE, rect(.05, 2.35, .837, .857), .02, BB, IRON)
    bar(f, "bottom-rail", PANEL, rect(0, 2.4, 0, .02), .02, BB, IRON)
    bar(f, "stile-0", INFILL, rect(.03, .054, .02, .968), .012, BB, IRON)
    bar(f, "stile-1", INFILL, rect(2.346, 2.37, .02, .968), .012, BB, IRON)
    for i, x in enumerate(BALUSTERS):
        bar(f, f"baluster-{i}", INFILL, rect(x - .01, x + .01, .02, .837), .01, BB, IRON)
    for i in range(20):
        bar(f, f"ring-{i:02d}", FRIEZE, ring(.1075 + .115 * i, .9125, .0555, .0355, 10), .015, OR if i % 2 else TE, IRON)
    for i, x in enumerate(BAYS):
        bar(f, f"scroll-l-{i:02d}", INFILL, scroll(x, -1, .135, .724, .01, .044, .027, 270, 1, .01, .007, 8), .015, TE, IRON)
        bar(f, f"scroll-r-{i:02d}", INFILL, scroll(x, 1, .135, .724, .01, .044, .027, 270, 1, .01, .007, 8), .015, TE, IRON)
    for i, x in enumerate(BAYS):
        bar(f, f"collar-centre-{i}", INFILL, rect(x - .022, x + .022, .4145, .4445), .022, MU, IRON)
    for tag, x0, x1 in [("l", 0, .03), ("r", 2.37, 2.4)]:
        bar(f, f"lug-top-{tag}", PANEL, rect(x0, x1, .95, .98), .02, OR, CUT)
        bar(f, f"lug-bottom-{tag}", PANEL, rect(x0, x1, .02, .05), .02, OR, CUT)
    drawn = decisions(
        ("Poster cut: the dark barred frame with its teal and burnt-orange ring frieze under the teal handrail with a mustard crown, two teal C-scrolls per bay around a mustard collar, burnt-orange lug blocks at the corners, on the A-rest.", "Plakatschnitt: der dunkle Stabrahmen mit seinem petrolfarbenen und gebranntorangen Ringfries unter dem petrolfarbenen Handlauf mit senfgelbem Scheitel, zwei petrolfarbene C-Schnörkel je Feld um einen senfgelben Bund, gebranntorange Laschenklötze an den Ecken, auf dem A-Bock."),
        ("Envelope 2.4 x 0.9 x 1.135 m. Scroll bars are 20 mm at the back and 14 mm at the tip (true 8 mm), the volutes turn three quarters; balusters are 20 mm (true 14 mm), stiles 24 mm (true 20 mm), frieze and bottom rail 20 mm (true 8 and 10 mm); rings are 111 mm with a 20 mm bar (true 10 mm); handrail and top rail are one lens of 32 x 50 mm; the centre collars are 44 x 30 mm (true 26 x 20 mm); lugs are 30 mm blocks (true 12 mm stubs).", "Hüllmass 2,4 x 0,9 x 1,135 m. Die Schnörkelstäbe messen am Rücken 20 mm und an der Spitze 14 mm (wahr 8 mm), die Voluten drehen drei Viertel; die Stäbe messen 20 mm (wahr 14 mm), die Pfosten 24 mm (wahr 20 mm), Fries- und Untergurt 20 mm (wahr 8 und 10 mm); die Ringe messen 111 mm mit einem 20-mm-Stab (wahr 10 mm); Handlauf und Obergurt sind eine Linse von 32 x 50 mm; die mittleren Bunde messen 44 x 30 mm (wahr 26 x 20 mm); die Laschen sind 30-mm-Klötze (wahr 12-mm-Stummel)."),
        ("Against 1:50: handrail and top rail are one bar; the volutes lose a third of a turn; collars counted down from twenty-eight to the ten where two backs meet; the worn crown is a plain strip of 1.2 m; balusters and stiles are straight bars; the lugs are blocks without the oblique cut.", "Gegenüber 1:50: Handlauf und Obergurt sind ein Stab; die Voluten verlieren eine Drittelwindung; Bunde von achtundzwanzig auf die zehn reduziert, an denen zwei Rücken zusammentreffen; der abgegriffene Scheitel ist ein schlichter Streifen von 1,2 m; Stäbe und Pfosten sind gerade Stäbe; die Laschen sind Klötze ohne schrägen Schnitt."),
        ("Collars at the balusters, rust runs, paint flakes, lead lumps, the thinned ends of the handrail.", "Bunde an den Stäben, Rostläufer, Lackabplatzungen, Bleiklumpen, die verjüngten Enden des Handlaufs."))
    modelled = decisions(
        ("The poster cut in the round: 79 unlit solids.", "Der Plakatschnitt als Körper: 79 unbeleuchtete Volumen."),
        ("Plates extruded through the panel for frame, rings, scrolls, collars and lugs, two lens bars for handrail and crown, lofts for the legs.", "Durch das Feld extrudierte Platten für Rahmen, Ringe, Schnörkel, Bunde und Laschen, zwei Linsenstäbe für Handlauf und Scheitel, Lofts für die Beine."),
        ("The collars stand 7 mm proud of the scrolls on both faces.", "Die Bunde stehen beidseits 7 mm vor den Schnörkeln."),
        ("Rust runs, flakes and lead lumps have no solid.", "Rostläufer, Abplatzungen und Bleiklumpen haben kein Volumen."))
    f.write(drawn, modelled)


def lyre(x):
    """🎻️ Two C-scrolls back to back as one stencil outline of a bay: a spine with a round lobe at each of its four corners."""
    half = [(.022, .752)] + arc(.06, .725, .036, .036, 150, -150, 7) + [(.022, .7), (.022, .159)] + arc(.06, .134, .036, .036, 150, -150, 7) + [(.022, .107)]
    return [(x + a, y) for a, y in half] + [(x - a, y) for a, y in reversed(half)]


def s200():
    f = Fig(SLUG, FOLDER, 200, pen=.07)
    rest(f, tie=False, far=OR)
    bar(f, "handrail", FRIEZE, rect(.03, 2.37, .964, 1), .025, TE, RAIL)
    bar(f, "frieze-rail", FRIEZE, rect(.058, 2.342, .82, .856), .02, BB, IRON)
    bar(f, "bottom-rail", PANEL, rect(0, 2.4, 0, .036), .02, BB, IRON)
    bar(f, "stile-0", INFILL, rect(.022, .058, .036, .964), .018, BB, IRON)
    bar(f, "stile-1", INFILL, rect(2.342, 2.378, .036, .964), .018, BB, IRON)
    for i, x in enumerate(BALUSTERS):
        bar(f, f"baluster-{i}", INFILL, rect(x - .018, x + .018, .036, .82), .018, BB, IRON)
    for i, x in enumerate(BAYS):
        bar(f, f"ring-{i}", FRIEZE, arc(x, .91, .054, .054, n=12), .015, OR, IRON)
        bar(f, f"scroll-pair-{i}", INFILL, lyre(x), .015, TE, IRON)
    drawn = decisions(
        ("Stencil: a dark barred frame under a teal handrail band, one burnt-orange disc per bay in the frieze and one teal lyre per bay for the two scrolls, on a burnt-orange A-rest with dark rails and bearers.", "Schablone: ein dunkler Stabrahmen unter einem petrolfarbenen Handlaufband, im Fries je Feld eine gebranntorange Scheibe und je Feld eine petrolfarbene Leier für die zwei Schnörkel, auf einem gebranntorangen A-Bock mit dunklen Latten und Lagerhölzern."),
        ("Envelope 2.4 x 0.9 x 1.135 m. Every bar of the frame is drawn 36 mm (true 8 to 20 mm); the handrail band is 36 x 50 mm; the discs are 108 mm (true rings of 115 mm with a 10 mm bar); each lyre is a 44 mm spine with four lobes of 72 mm reaching 96 mm to each side, as far as the true volutes.", "Hüllmass 2,4 x 0,9 x 1,135 m. Jeder Stab des Rahmens ist 36 mm stark gezeichnet (wahr 8 bis 20 mm); das Handlaufband misst 36 x 50 mm; die Scheiben messen 108 mm (wahr Ringe von 115 mm mit einem 10-mm-Stab); jede Leier ist ein 44-mm-Steg mit vier Lappen von 72 mm, die je Seite 96 mm ausladen, so weit wie die wahren Voluten."),
        ("Against 1:100: the twenty rings are ten discs, one over each bay; the two scrolls of a bay are one lyre; handrail and crown are one teal band; three inks remain beside cream: the far legs turn burnt orange.", "Gegenüber 1:100: die zwanzig Ringe sind zehn Scheiben, je eine über jedem Feld; die zwei Schnörkel eines Feldes sind eine Leier; Handlauf und Scheitel sind ein petrolfarbenes Band; neben Creme bleiben drei Farben: die hinteren Beine werden gebranntorange."),
        ("Collars, lugs, tie boards, the worn crown.", "Bunde, Laschen, Zangenbretter, der abgegriffene Scheitel."))
    modelled = decisions(
        ("The stencil in the round: 42 unlit solids.", "Die Schablone als Körper: 42 unbeleuchtete Volumen."),
        ("Plates extruded through the panel, lofts for the four legs.", "Durch das Feld extrudierte Platten, Lofts für die vier Beine."),
        ("The bays stay open around lyre and baluster; the panel keeps its three bones and still leans, lifts and travels.", "Die Felder bleiben um Leier und Stab offen; das Feld behält seine drei Knochen und lehnt, hebt und fährt weiterhin."),
        ("Collars, lugs and tie boards have no solid.", "Bunde, Laschen und Zangenbretter haben kein Volumen."))
    f.write(drawn, modelled)


def s500():
    f = Fig(SLUG, FOLDER, 500, pen=.07)
    for bone, x in [(BA, .4), (BB_, 2.0)]:
        f.slab(bone, bone, rect(x - .05, x + .05, 0, .1), -.45, .45, BB, BEAR, order(-.45, x + .05, .1))
    for tag, x in [("a", .4), ("b", 2.0)]:
        f.stack(f"trestle-{tag}", REST, [(.1, x, .04, .22, 12), (1.135, x, .04, .01, 12)], OR, PINE, order(-.22, x + .04, 1.135))
    f.slab("back-rail", REST, rect(.44, 1.96, .1, .2), .21, .29, BB, PINE, order(.21, 1.96, .2))
    f.slab("top-band", FRIEZE, [(.03, .849 + UP), (2.37, .849 + UP), (2.37, 1 + UP), (.03, 1 + UP)], PZ - .05, PZ + .025, TE, RAIL, order(PZ - .05, 2.37, 1.1))
    bar(f, "bottom-rail", PANEL, rect(0, 2.4, 0, .08), .02, BB, IRON)
    bar(f, "stile-0", INFILL, rect(0, .08, .08, .849), .02, BB, IRON)
    bar(f, "stile-1", INFILL, rect(2.32, 2.4, .08, .849), .02, BB, IRON)
    for i in range(6):
        x = .37857 + .32857 * i
        bar(f, f"baluster-{i}", INFILL, rect(x - .04, x + .04, .08, .849), .02, BB, IRON)
    drawn = decisions(
        ("Pictogram: a dark comb of bars under a teal top band, leaning on two burnt-orange trestle wedges over dark bearers.", "Piktogramm: ein dunkler Kamm aus Stäben unter einem petrolfarbenen Kopfband, an zwei gebranntorange Bockkeile über dunklen Lagerhölzern gelehnt."),
        ("Envelope 2.4 x 0.9 x 1.135 m. The top band stands for handrail and frieze, 151 mm high and 75 mm deep as the realistic 1:500 widens it; bottom rail, both stiles and the six typified balusters are drawn 80 mm (true 10 to 20 mm), the stiles moved to the ends of the panel; each trestle is a filled wedge 80 mm thick; the back rail is 80 mm deep (the realistic 1:500 draws 75 mm).", "Hüllmass 2,4 x 0,9 x 1,135 m. Das Kopfband steht für Handlauf und Fries, 151 mm hoch und 75 mm tief, wie die realistische Fassung 1:500 es verbreitert; Untergurt, beide Pfosten und die sechs typisierten Stäbe sind 80 mm stark gezeichnet (wahr 10 bis 20 mm), die Pfosten an die Feldenden gerückt; jeder Bock ist ein gefüllter Keil von 80 mm; die Rückenlatte ist 80 mm tief (die realistische Fassung 1:500 zeichnet 75 mm)."),
        ("Against 1:200: handrail, frieze rail and discs are one teal band; nine balusters are six; the lyres are gone; the two legs of a trestle are one wedge, the two back rails one.", "Gegenüber 1:200: Handlauf, Friesgurt und Scheiben sind ein petrolfarbenes Band; aus neun Stäben werden sechs; die Leiern entfallen; die zwei Beine eines Bocks sind ein Keil, die zwei Rückenlatten eine."),
        ("Scrolls, rings and every trace of use.", "Schnörkel, Ringe und jede Gebrauchsspur."))
    modelled = decisions(
        ("The pictogram in the round: 15 unlit solids in teal, burnt orange and brown-black.", "Das Piktogramm als Körper: 15 unbeleuchtete Volumen in Petrol, Gebranntorange und Braunschwarz."),
        ("Plates for band, bars, bearers and back rail, two stacked wedges for the trestles.", "Platten für Band, Stäbe, Lagerhölzer und Rückenlatte, zwei gestapelte Keile für die Böcke."),
        ("The panel keeps its bones and still leans 12 degrees on the trestles in the stored pose.", "Das Feld behält seine Knochen und lehnt in der Lagerpose weiterhin 12 Grad an den Böcken."),
        ("Scrolls, rings and traces have no solid.", "Schnörkel, Ringe und Spuren haben kein Volumen."))
    f.write(drawn, modelled)


if __name__ == "__main__":
    for scale in (s50, s100, s200, s500):
        scale()
