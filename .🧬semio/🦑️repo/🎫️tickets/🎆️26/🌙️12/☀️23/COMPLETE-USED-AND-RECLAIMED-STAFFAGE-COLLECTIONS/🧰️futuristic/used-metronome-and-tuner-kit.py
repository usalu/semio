"""⏱️ A pyramid metronome glows on a quiet navy piano: the closed cover is the one cyan light, opened it bares a magenta weight on a dark rod, and a winged music stand waits on three blades.

See ../styles-brief.md and ../style-notes-futuristic.md.
"""
import sys
from pathlib import Path
K = next(p for p in Path(__file__).resolve().parents if (p / "slot.py").is_file())
sys.path.insert(0, str(K.parents[2] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️futuristic"))
from plant_studio import Plant
from bench_c import octa, r4
from fine_lines import fine_lines
from paint_order import paint_order

TONES = dict(D="hull-deep", H="hull", L="hull-lift", V="visor", O="holo", C="cyan", M="magenta")


def outline(points):
    """🪢 The convex outline of flat points, counter-clockwise."""
    points = sorted(set(points))
    turn = lambda o, a, b: (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0])
    lower, upper = [], []
    for chain, run in ((lower, points), (upper, reversed(points))):
        for q in run:
            while len(chain) > 1 and turn(chain[-2], chain[-1], q) <= 1e-9:
                chain.pop()
            chain.append(q)
    return lower[:-1] + upper[:-1]


def gem(sheet, bone, sid, swatch, mat, v0, v1, low, high):
    """💎 One convex polyhedron between two level rings (u, w) on an upright bone, and its true outline in every view."""
    n, area = len(low), sum(a[0] * b[1] - b[0] * a[1] for a, b in zip(low, low[1:] + low[:1]))
    if area > 0:
        low, high = low[::-1], high[::-1]
    local = [[u, v0, w] for u, w in low] + [[u, v1, w] for u, w in high]
    faces = [[0, i + 1, i] for i in range(1, n - 1)] + [[n, n + i, n + i + 1] for i in range(1, n - 1)]
    faces += [t for i in range(n) for j in [(i + 1) % n] for t in ([i, j, n + j], [i, n + j, n + i])]
    sheet._solid(bone, sid, swatch, mat, "body", {"kind": "polyhedron", "vertices": [[r4(c) for c in p] for p in local], "triangles": faces})
    order, origin = sheet._order(bone, local, 0), sheet.fig.frames[bone]["o"][2]
    for view, i, j, k, sweep, shift in (("e", 0, 1, 2, "w", origin), ("f", 1, 2, 0, "u", 0), ("p", 0, 2, 1, "v", 0)):
        depth = [p[k] for p in local]
        sheet._shape(bone, sid, swatch, "body", order, {"kind": "poly", "points": [[r4(a), r4(b)] for a, b in outline([(p[i], p[j]) for p in local])], "closed": True, "solid": {"kind": "extruded", "sweep": sweep, "z0": r4(shift + min(depth)), "z1": r4(shift + max(depth))}}, view)


def turned(plant, design):
    """🗼 `post` (v0 v1 r) is an upright octagonal tube, `spire` (v0 half cut v1 half cut) a pyramid step with cut corners, `wall` (v0 v1, lower ring, upper ring) a leaning wall, `blade` (half width, then distance and height from the foot of the stand) the same leg on its three bones."""
    for line in design.strip().splitlines():
        label, *cells = line.split("|")
        kind, bone, name, finish = label.split()
        tone, _, mat = finish.partition("@")
        for sheet, cell in zip(plant.sheets, cells, strict=True):
            if cell.strip() == "-":
                continue
            values = list(map(float, cell.split()))
            swatch = TONES[tone]
            if kind == "post":
                v0, v1, r = values
                sheet.slab(bone, name, swatch, octa(0, 0, r), v0, v1, role="body", mat=mat)
            elif kind == "blade":
                half, *pairs = values
                points = [((r - .021) * .92796 + (.105 - y) * .37267, (r - .021) * .37267 + (y - .105) * .92796) for r, y in zip(pairs[::2], pairs[1::2])]
                for leg in ("leg-1", "leg-2", "leg-3"):
                    sheet.plate(leg, f"{leg}-{name}", swatch, points, -half, half, role="body", mat=mat)
            elif kind == "spire":
                v0, h0, c0, v1, h1, c1 = values
                ring = lambda h, c: [(h, c - h), (h, h - c), (h - c, h), (c - h, h), (-h, h - c), (-h, c - h), (c - h, -h), (h - c, -h)]
                gem(sheet, bone, name, swatch, mat, v0, v1, ring(h0, c0), ring(h1, c1))
            else:
                v0, v1, *pairs = values
                points = list(zip(pairs[::2], pairs[1::2]))
                gem(sheet, bone, name, swatch, mat, v0, v1, points[:len(points) // 2], points[len(points) // 2:])


s = Plant("used-metronome-and-tuner-kit", "piano-lacquer", "brass-works", "🪑️objects")
s.cut("""
cross piano cheek-left H|-.725 -.69 0 .26 .03 .29 1.185 .29 1.185 -.07 .82 -.07 .76 -.13 .76 -.255 .735 -.28 .60 -.28 .60 -.12 .55 -.07 0 -.07|-.725 -.685 0 .25 .04 .29 1.185 .29 1.185 -.07 .84 -.07 .76 -.15 .76 -.24 .72 -.28 .60 -.28 .60 -.13 .54 -.07 0 -.07|-.725 -.675 0 .24 .05 .29 1.18 .29 1.18 -.07 .86 -.07 .76 -.17 .76 -.23 .71 -.28 0 -.28 0 -.23 .54 -.225 .60 -.18 .60 -.12 .55 -.07 0 -.07|-
cross piano cheek-right H|.69 .725 0 .26 .03 .29 1.185 .29 1.185 -.07 .82 -.07 .76 -.13 .76 -.255 .735 -.28 .60 -.28 .60 -.12 .55 -.07 0 -.07|.685 .725 0 .25 .04 .29 1.185 .29 1.185 -.07 .84 -.07 .76 -.15 .76 -.24 .72 -.28 .60 -.28 .60 -.13 .54 -.07 0 -.07|.675 .725 0 .24 .05 .29 1.18 .29 1.18 -.07 .86 -.07 .76 -.17 .76 -.23 .71 -.28 0 -.28 0 -.23 .54 -.225 .60 -.18 .60 -.12 .55 -.07 0 -.07|-
cross piano inlay-left D|-.732 -.725 .10 .20 .14 .24 1.09 .24 1.13 .20 1.13 .02 1.09 -.02 .14 -.02 .10 .02|-|-|-
cross piano inlay-right D|.725 .732 .10 .20 .14 .24 1.09 .24 1.13 .20 1.13 .02 1.09 -.02 .14 -.02 .10 .02|.725 .737 .12 .18 .18 .24 1.05 .24 1.11 .18 1.11 .04 1.05 -.02 .18 -.02 .12 .04|-|-
cross piano case H|-|-|-|-.725 .725 0 .24 .05 .29 1.135 .29 1.135 -.07 0 -.07
slab piano lid-front L|1.185 1.21 -.735 .095 -.735 -.065 -.715 -.085 .715 -.085 .735 -.065 .735 .095|1.185 1.21 -.735 .26 -.735 -.045 -.695 -.085 .695 -.085 .735 -.045 .735 .26 .695 .30 -.695 .30|1.18 1.21 -.725 .23 -.725 -.02 -.665 -.08 .665 -.08 .725 -.02 .725 .23 .665 .29 -.665 .29|1.135 1.21 -.725 .21 -.725 .01 -.645 -.07 .645 -.07 .725 .01 .725 .21 .645 .29 -.645 .29
slab piano lid-rear H|1.185 1.21 -.735 .095 .735 .095 .735 .28 .715 .30 -.715 .30 -.735 .28|-|-|-
facet piano front-panel D|-.07 -.05 -.69 0 .69 0 .69 1.185 -.69 1.185|-.07 -.04 -.685 0 .685 0 .685 1.185 -.685 1.185|-.07 -.02 -.675 0 .675 0 .675 1.18 -.675 1.18|-
facet piano upper-field H|-.077 -.07 -.62 .85 -.58 .81 .58 .81 .62 .85 .62 1.10 .58 1.14 -.58 1.14 -.62 1.10|-.082 -.07 -.61 .87 -.55 .81 .55 .81 .61 .87 .61 1.08 .55 1.14 -.55 1.14 -.61 1.08|-.08 -.07 -.58 .90 -.50 .82 .50 .82 .58 .90 .58 1.04 .50 1.12 -.50 1.12 -.58 1.04|-
facet piano lower-field H|-.077 -.07 -.62 .21 -.58 .17 .58 .17 .62 .21 .62 .51 .58 .55 -.58 .55 -.62 .51|-.082 -.07 -.61 .18 -.55 .12 .55 .12 .61 .18 .61 .48 .55 .54 -.55 .54 -.61 .48|-|-
facet piano toe-rail L|-.085 -.07 -.69 0 .69 0 .69 .09 .66 .12 -.66 .12 -.69 .09|-|-|-
facet piano back D|.265 .29 -.69 0 .69 0 .69 1.185 -.69 1.185|.26 .29 -.685 0 .685 0 .685 1.185 -.685 1.185|.24 .29 -.675 0 .675 0 .675 1.18 -.675 1.18|-
cross piano fallboard L|-.69 .69 .64 -.07 .64 -.262 .655 -.277 .672 -.277 .76 -.125 .76 -.07|-.685 .685 .60 -.07 .60 -.28 .655 -.28 .672 -.263 .76 -.14 .76 -.07|-.675 .675 .60 -.07 .60 -.28 .66 -.28 .69 -.25 .76 -.16 .76 -.07|-.725 .725 .675 -.07 .675 -.28 .71 -.28 .78 -.21 .78 -.07
cross piano keybed H|-.69 .69 .60 -.07 .60 -.28 .64 -.28 .64 -.07|-|-|-
facet piano keyslip-worn O@lacquer-worn|-.284 -.28 -.43 .603 .41 .603 .38 .637 -.40 .637|-.29 -.28 -.46 .60 .44 .60 .40 .64 -.42 .64|-.29 -.28 -.60 .60 .58 .60 .53 .65 -.55 .65|-
cross piano keyslip-band O@lacquer-worn|-|-|-|-.725 .725 .60 -.07 .60 -.28 .675 -.28 .675 -.07
cross piano leg-left L|-.725 -.675 0 -.28 0 -.235 .56 -.225 .60 -.185 .60 -.28|-.725 -.665 0 -.28 0 -.23 .55 -.22 .60 -.17 .60 -.28|-|-.725 -.65 0 -.28 0 -.205 .60 -.205 .60 -.28
cross piano leg-right L|.675 .725 0 -.28 0 -.235 .56 -.225 .60 -.185 .60 -.28|.665 .725 0 -.28 0 -.23 .55 -.22 .60 -.17 .60 -.28|-|.65 .725 0 -.28 0 -.205 .60 -.205 .60 -.28
slab piano pedal-left O|.048 .064 -.095 -.07 -.095 -.158 -.083 -.17 -.057 -.17 -.045 -.158 -.045 -.07|.042 .066 -.115 -.07 -.115 -.15 -.095 -.17 -.055 -.17 -.035 -.15 -.035 -.07|-|-
slab piano pedal-right O|.048 .064 .045 -.07 .045 -.158 .057 -.17 .083 -.17 .095 -.158 .095 -.07|.042 .066 .035 -.07 .035 -.15 .055 -.17 .095 -.17 .115 -.15 .115 -.07|-|-
slab piano pale-square O@lacquer-worn|1.206 1.212 -.39 .02 -.215 .01 -.205 .195 -.225 .21 -.38 .20|1.202 1.214 -.40 .01 -.205 0 -.19 .20 -.215 .22 -.385 .21|1.202 1.218 -.42 -.01 -.19 -.03 -.17 .20 -.21 .24 -.40 .23|-
slab metronome plinth D@walnut-case|0 .015 -.0575 -.0495 -.0495 -.0575 .0315 -.0575 .0575 -.0315 .0575 .0495 .0495 .0575 -.0495 .0575 -.0575 .0495|0 .02 -.0575 -.0425 -.0425 -.0575 .0275 -.0575 .0575 -.0275 .0575 .0425 .0425 .0575 -.0425 .0575 -.0575 .0425|-|-
slab metronome plinth-chip C@walnut-case|0 .008 .0315 -.0575 .0475 -.0575 .0575 -.0475 .0575 -.0315|-|-|-
facet metronome scale-plate O|-.013 -.005 -.044 .015 .044 .015 .0208 .18 -.0208 .18|-|-|-
facet metronome pivot D|-.025 -.013 -.008 .045 -.005 .042 .005 .042 .008 .045 .008 .051 .005 .054 -.005 .054 -.008 .051|-|-|-
facet metronome winding-key O|.004 .02 .042 .056 .060 .056 .060 .048 .066 .046 .072 .052 .072 .068 .066 .074 .060 .072 .060 .064 .042 .064|-|-|-
facet cover cover C@walnut-case|-.006 .004 -.036 .002 .036 .002 .045 .012 .0215 .166 -.0215 .166 -.045 .012|-.012 .004 -.040 .004 .040 .004 .050 .014 .0225 .167 -.0225 .167 -.050 .014|-|-
facet cover cover-notch D@walnut-case|-.010 -.006 0 .130 .010 .140 0 .150 -.010 .140|-|-|-
facet pendulum rod D@plated-steel|-.0015 .0035 0 -.004 .108 -.004 .112 0 .108 .004 0 .004|-|-|-
facet pendulum rod-rubbed C@steel-rubbed|-.004 -.0015 .086 -.007 .109 -.007 .109 .007 .086 .007|-|-|-
facet weight weight M|-.009 .004 -.012 -.013 .012 -.008 .012 .008 -.012 .013|-|-|-
slab fork fork C@plated-steel|-.003 .005 0 -.005 .034 -.005 .046 -.013 .120 -.013 .120 -.005 .052 -.005 .052 .005 .120 .005 .120 .013 .046 .013 .034 .005 0 .005|-.003 .010 0 -.009 .026 -.009 .044 -.021 .120 -.021 .120 -.007 .056 -.007 .056 .007 .120 .007 .120 .021 .044 .021 .026 .009 0 .009|-|-
facet stand clamp-wing O@plated-steel|-.006 .006 .014 .611 .026 .611 .034 .601 .040 .607 .040 .629 .034 .635 .026 .623 .014 .623|-|-|-
facet desk desk-head D@plated-steel|-.026 .014 -.020 -.014 -.010 -.024 .010 -.024 .020 -.014 .020 .014 -.020 .014|-|-.034 .02 -.027 -.03 .027 -.03 .027 .04 -.027 .04|-
facet desk desk-spine D@plated-steel|-.027 -.013 -.014 .014 .014 .014 .014 .236 0 .25 -.014 .236|-.030 .008 -.018 -.022 .018 -.022 .018 .232 0 .25 -.018 .232|-|-
facet leaf-r wing-right V@plated-steel|-.002 .002 0 0 0 -.235 .205 -.235 .25 -.19 .25 -.156 .08 -.156 .064 -.140 .25 -.140 .25 -.076 .08 -.076 .064 -.060 .25 -.060 .25 0|-.004 .004 0 0 0 -.235 .20 -.235 .25 -.185 .25 -.132 .10 -.132 .072 -.104 .25 -.104 .25 0|-.008 .008 0 .014 0 -.235 .18 -.235 .25 -.165 .25 .014|-.015 .015 0 .014 0 -.235 .15 -.235 .25 -.135 .25 .014
facet leaf-l wing-left V@plated-steel|-.002 .002 0 0 0 .235 .205 .235 .25 .19 .25 .156 .08 .156 .064 .140 .25 .140 .25 .076 .08 .076 .064 .060 .25 .060 .25 0|-.004 .004 0 0 0 .235 .20 .235 .25 .185 .25 .132 .10 .132 .072 .104 .25 .104 .25 0|-.008 .008 0 -.014 0 .235 .18 .235 .25 .165 .25 -.014|-.015 .015 0 -.014 0 .235 .15 .235 .25 .135 .25 -.014
cross leaf-r ledge-right H@plated-steel|0 .004 0 0 0 -.035 -.215 -.035 -.235 -.015 -.235 0|0 .006 0 0 0 -.036 -.205 -.036 -.235 -.006 -.235 0|0 .012 .014 0 .014 -.04 -.205 -.04 -.235 -.01 -.235 0|-
cross leaf-l ledge-left H@plated-steel|0 .004 0 0 0 -.035 .215 -.035 .235 -.015 .235 0|0 .006 0 0 0 -.036 .205 -.036 .235 -.006 .235 0|0 .012 -.014 0 -.014 -.04 .205 -.04 .235 -.01 .235 0|-
cross leaf-r ledge-worn-right C@steel-rubbed|.004 .007 -.03 -.033 -.205 -.033 -.185 -.010 -.05 -.010|.006 .012 -.03 -.034 -.20 -.034 -.18 -.010 -.05 -.010|-|-
cross leaf-l ledge-worn-left C@steel-rubbed|.004 .007 .03 -.033 .205 -.033 .185 -.010 .05 -.010|.006 .012 .03 -.034 .20 -.034 .18 -.010 .05 -.010|-|-
""")
turned(s, """
wall metronome shell-left H@walnut-case|.015 .18 -.052 -.036 -.045 -.043 -.045 .045 -.052 .040 -.0245 -.017 -.0212 -.0203 -.0212 .0212 -.0245 .0189|-|-|-
wall metronome shell-right H@walnut-case|.015 .18 .052 -.036 .045 -.043 .045 .045 .052 .040 .0245 -.017 .0212 -.0203 .0212 .0212 .0245 .0189|-|-|-
wall metronome shell-back H@walnut-case|.015 .18 -.045 .045 .045 .045 .040 .052 -.040 .052 -.0212 .0212 .0212 .0212 .0189 .0245 -.0189 .0245|-|-|-
spire metronome body H@walnut-case|-|.02 .052 .014 .188 .023 .006|-|-
spire metronome foot D@walnut-case|-|-|0 .0575 .016 .04 .0575 .016|-
spire metronome pyramid C@walnut-case|-|-|.04 .053 .014 .215 .016 .004|0 .0575 .016 .215 .02 .005
spire metronome neck D@walnut-case|.18 .0245 .006 .195 .0215 .005|-|-|-
spire metronome cap L@walnut-case|.195 .026 .007 .215 .010 .003|.188 .028 .008 .215 .011 .003|-|-
post stand tube L@plated-steel|.085 .62 .0105|.085 .62 .013|.07 .62 .017|.06 .62 .02
post stand hub D@plated-steel|.084 .126 .024|.08 .13 .028|.07 .135 .035|-
post stand collar D@plated-steel|.598 .638 .017|.59 .645 .021|-|-
post upper upper-tube O@plated-steel|-.38 .18 .0075|-.38 .18 .0095|-.38 .18 .0125|-.38 .20 .016
blade stand leg L@plated-steel|.0065 .015 .1009 .015 .1139 .255 .0176 .245 .0085|.011 .012 .0986 .2576 0 .275 0 .275 .013 .012 .1186|.018 .012 .0936 .2451 0 .275 0 .275 .018 .012 .1236|.025 0 .0914 .2277 0 .275 0 .275 .025 0 .1354
blade stand foot D@plated-steel|.010 .236 0 .275 0 .275 .005 .258 .0205 .236 .0255|-|-|-
""")
s.finish(
    ["A pyramid metronome stands as the one cyan light on a long quiet navy piano; opened, its niche shows a pale scale plate, a dark rod and the magenta weight that keeps the beat; beside it a folding stand spreads two slit wings on three blades.",
     "Ein Pyramidenmetronom steht als das eine zyanblaue Licht auf einem langen, ruhigen marineblauen Klavier; geöffnet zeigt seine Nische eine helle Skalenplatte, einen dunklen Stab und das magentafarbene Gewicht, das den Takt hält; daneben breitet ein Klappnotenpult zwei geschlitzte Flügel auf drei Klingen aus.",
     "Metronome 115 mm wide and 215 mm high on a piano of 1.45 x 1.21 x 0.58 m with its key block stepping out 0.21 m on two raked legs; the stand a thin mast on a low tripod of 0.27 m radius, two wings of 235 mm leaning back 15 degrees with the ledge at 0.80 m.",
     "Metronom 115 mm breit und 215 mm hoch auf einem Klavier von 1,45 x 1,21 x 0,58 m, dessen Tastenblock 0,21 m auf zwei schrägen Beinen vorspringt; das Pult ein dünner Mast auf niedrigem Dreibein von 0,27 m Radius, zwei Flügel von 235 mm um 15 Grad zurückgelehnt, die Leiste auf 0,80 m."],
    [["Piano as two stepped cheeks with dark inlays, a dark front with two chamfered fields, a lid in two tones at its fold, a wedge fallboard and two brass pedals; metronome as a hollow pyramid of three leaning walls 7 mm thick on a plinth whose chipped corner is cut 26 mm and lit, with neck, cap, key, scale plate, pivot, rod with its rubbed length and weight; fork as a pronged plate 26 mm wide; stand of octagonal tubes, hub, clamp with wing, blades with dark feet, wings slit twice, worn ledges in cyan; the worn key slip and the pale square under the metronome as holo plates.",
      "Klavier als zwei gestufte Wangen mit dunklen Einlagen, dunkle Front mit zwei gefasten Feldern, Deckel in zwei Tönen an seinem Falz, keilförmige Tastenklappe und zwei Messingpedale; Metronom als hohle Pyramide aus drei geneigten Wänden von 7 mm auf einem Sockel, dessen abgeplatzte Ecke 26 mm gross geschnitten und erleuchtet ist, mit Hals, Kappe, Schlüssel, Skalenplatte, Drehpunkt, Stab mit seiner blanken Strecke und Gewicht; Gabel als Zinkenplatte von 26 mm Breite; Pult aus Achteckrohren, Nabe, Klemme mit Flügel, Klingen mit dunklen Füssen, zweifach geschlitzte Flügel, abgewetzte Leisten in Zyan; die abgewetzte Schlüsselleiste und das helle Quadrat unter dem Metronom als Holo-Platten.",
      "Bottom board inside the closed case, keys, castors, scale marks, hinges of legs and wings.",
      "Bodenbrett im geschlossenen Gehäuse, Tasten, Rollen, Skalenstriche, Scharniere der Beine und Flügel."],
     ["Lid, front and fallboard with keybed one plate each, chamfers 40 to 60 mm; metronome as plinth, solid pyramid, cap and a cover widened to 100 mm; fork 42 mm wide, wings with one slit of 28 mm, legs one blade with the foot in it, 22 mm wide.",
      "Deckel, Front und Tastenklappe mit Stuhlboden je eine Platte, Fasen 40 bis 60 mm; Metronom als Sockel, volle Pyramide, Kappe und ein auf 100 mm verbreiterter Deckel; Gabel 42 mm breit, Flügel mit einem Schlitz von 28 mm, Beine je eine Klinge samt Fuss, 22 mm breit.",
      "Niche with pendulum and weight, key, left inlay, toe rail, chip light, clamp wing, separate feet.",
      "Nische mit Pendel und Gewicht, Schlüssel, linke Einlage, Sockelleiste, Licht der abgeplatzten Ecke, Klemmflügel, einzelne Füsse."],
     ["Each cheek one stepped plate with its front leg, front with one field, lid cut 60 mm at the corners; metronome a cyan pyramid on a dark foot; the worn key slip 50 mm high over the whole key block; stand tubes 34 mm, blades 36 mm, wings 16 mm thick meeting in the middle.",
      "Jede Wange eine gestufte Platte mit ihrem Vorderbein, Front mit einem Feld, Deckel an den Ecken um 60 mm geschnitten; Metronom eine zyanblaue Pyramide auf dunklem Fuss; die abgewetzte Schlüsselleiste 50 mm hoch über den ganzen Tastenblock; Pultrohre 34 mm, Klingen 36 mm, Flügel 16 mm stark und in der Mitte gestossen.",
      "Fork, cover, cap, pedals, lower field, inlays, collar, slits and worn ledges.",
      "Gabel, Deckel, Kappe, Pedale, unteres Feld, Einlagen, Klemme, Schlitze und abgewetzte Leisten."],
     ["Piano as case, lid of 75 mm, key block over a full-width holo band of 75 mm (the worn key slip) and two legs of 75 mm; the metronome one cyan pyramid, the only light; stand as mast, rod, three blades of 50 mm and two wings 30 mm thick with corners cut 100 mm.",
      "Klavier als Gehäuse, Deckel von 75 mm, Tastenblock über einem durchgehenden Holo-Band von 75 mm (die abgewetzte Schlüsselleiste) und zwei Beine von 75 mm; das Metronom eine zyanblaue Pyramide, das einzige Licht; Pult als Mast, Stange, drei Klingen von 50 mm und zwei 30 mm starke Flügel mit um 100 mm geschnittenen Ecken.",
      "Front fields, pale square, foot of the metronome, hub, desk head and ledges.",
      "Frontfelder, helles Quadrat, Fuss des Metronoms, Nabe, Pultkopf und Leisten."]])
fine_lines(s, {50: 0.08, 100: 0.06, 200: 0.05, 500: 0.03}, {50: 0.13, 100: 0.11, 200: 0.09, 500: 0.08})
paint_order(s)
