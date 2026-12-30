"""📯 An alphorn in three armoured tubes on two cradles: navy shells on a dark core, cyan collars at the joints, the bell a hollow octagonal emitter with a rubbed magenta band.

See ../styles-brief.md and ../style-notes-futuristic.md.
"""
import re
import sys
from math import cos, radians, sin
from pathlib import Path
K = next(p for p in Path(__file__).resolve().parents if (p / "slot.py").is_file())
sys.path.insert(0, str(K.parents[2] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️futuristic"))
from plant_studio import Plant
import engine
from bench_c import octa, r4
from fine_lines import fine_lines
from paint_order import paint_order

TONES = dict(D="hull-deep", H="hull", L="hull-lift", V="visor", O="holo", C="cyan", M="magenta")
BEND_U, BEND_R = 0.636, 0.300


def horn(plant, design):
    """🎺 `shell` (wall, then u r pairs) is an open octagonal tube, `liner` (wall, plane, then u r pairs) the dark inside of the bell with its floor, drawn only as the disc of its mouth a millimetre before the rim, `gore` (r0 r1, then degrees) a mitred octagonal length of the bend."""
    for line in design.strip().splitlines():
        label, *cells = line.split("|")
        kind, bone, name, finish = label.split()
        tone, _, material = finish.partition("@")
        swatch, mat = TONES[tone], material or None
        for sheet, cell in zip(plant.sheets, cells, strict=True):
            if cell.strip() == "-":
                continue
            values = list(map(float, cell.split()))
            if kind == "gore":
                gore(sheet, bone, name, swatch, mat, *values[:2], values[2:])
                continue
            wall, *pairs = values
            plane = pairs.pop(0) if kind == "liner" else 0
            steps = list(zip(pairs[::2], pairs[1::2]))
            for i, ((u0, r0), (u1, r1)) in enumerate(zip(steps, steps[1:])):
                big = max(r0, r1)
                ring = lambda r: [[r4(a), r4(b)] for a, b in octa(0, 0, r)]
                sheet._solid(bone, f"{name}-{i}" if i else name, swatch, mat, "body", {"kind": "extrude", "plane": "yz", "profile": ring(big), "holes": [ring(big - wall)[::-1]], "from": u0, "to": u1, "taperTo": [r4(r0 / big), r4(r1 / big)]})
            order = sheet._order(bone, [[u, a, b] for u, r in steps for a in (-r, r) for b in (-r, r)], 0)
            if kind == "liner":
                u0, r0 = steps[0]
                sheet._solid(bone, f"{name}-floor", swatch, mat, "body", {"kind": "extrude", "plane": "yz", "profile": [[r4(a), r4(b)] for a, b in octa(0, 0, r0)], "from": r4(u0 - 0.006), "to": u0})
            drawn = [(r4(plane - 0.0005), steps[-1][1]), (plane, steps[-1][1])] if kind == "liner" else steps
            half = [[drawn[0][0], 0], *map(list, drawn), [drawn[-1][0], 0]]
            sheet._shape(bone, name, swatch, "body", order, {"kind": "poly", "points": half, "closed": True, "solid": {"kind": "revolved", "axisBone": bone, "axis": "u", "axisX": 0.0, "axisZ": 0.0, "mirror": True}})


def open_mouth(plant):
    """🕳 Paints the mouth of the bell directly after its rim in every view: nothing of the rim lies behind the opening, so `paint_order` cannot rank the two."""
    file = engine.rendition(plant.fig.folder, "futuristic")[1]
    lines = file.read_text(encoding="utf-8").split("\n")
    ranked = lambda name: [i for i, line in enumerate(lines) if f'"id": "{name}"' in line and '"z": ' in line]
    for rim, mouth in zip(ranked("cup-rim"), ranked("cup-mouth"), strict=True):
        z = float(re.search(r'"z": ([\d.]+)', lines[rim])[1]) + 0.02
        lines[mouth] = re.sub(r'"z": [\d.]+', f'"z": {z:.2f}', lines[mouth])
    file.write_text("\n".join(lines), encoding="utf-8")


def gore(sheet, bone, sid, swatch, mat, r0, r1, degrees):
    """🌙 A length of the bent bell tube between mitre planes at the given degrees of the bend, drawn as a loft between the same planes because it turns with the tube."""
    rings, sections = [], []
    for i, degree in enumerate(degrees):
        f, r = radians(degree), r0 + (r1 - r0) * i / (len(degrees) - 1)
        rings.append([[r4(BEND_U + BEND_R * sin(f) + a * sin(f)), r4(b), r4(-BEND_R * (1 - cos(f)) + a * cos(f))] for a, b in octa(0, 0, r)])
        half, turn = 0.5 * cos(f / 2), 0.5 * sin(f / 2)
        sections.append({"at": [r4(BEND_U + BEND_R * sin(f)), 0.0, r4(-BEND_R * (1 - cos(f)))], "rx": r4(r), "ry": r4(r), "rotation": [round(half + turn, 6), round(half + turn, 6), round(half - turn, 6), round(half - turn, 6)]})
    vertices = [p for ring in rings for p in ring]
    triangles = [[0, k, k + 1] for k in range(1, 7)] + [[len(vertices) - 8, len(vertices) - 8 + k + 1, len(vertices) - 8 + k] for k in range(1, 7)]
    for i in range(0, len(vertices) - 8, 8):
        for k in range(8):
            j = (k + 1) % 8
            triangles += [[i + k, i + 8 + j, i + j], [i + k, i + 8 + k, i + 8 + j]]
    volume = sum(p[0] * (q[1] * r[2] - q[2] * r[1]) - p[1] * (q[0] * r[2] - q[2] * r[0]) + p[2] * (q[0] * r[1] - q[1] * r[0]) for p, q, r in ([vertices[i] for i in t] for t in triangles))
    sheet._solid(bone, sid, swatch, mat, "body", {"kind": "polyhedron", "vertices": vertices, "triangles": triangles if volume > 0 else [t[::-1] for t in triangles]})
    sheet._shape(bone, sid, swatch, "body", sheet._order(bone, vertices, 0), {"kind": "loft", "sections": sections})


def lying(sheet, bone, sid, swatch, mat, stations):
    """🛬 A solid octagonal bar through stations (u, rise, r) whose centre line rises `rise` over the axis of its bone: a tube thickened upwards only, so that the laid-down horn rests on its underside and not in the ground."""
    rings = [[[r4(u), r4(rise + b), r4(a)] for a, b in octa(0, 0, r)] for u, rise, r in stations]
    vertices = [p for ring in rings for p in ring]
    triangles = [[0, k + 1, k] for k in range(1, 7)] + [[len(vertices) - 8, len(vertices) - 8 + k, len(vertices) - 8 + k + 1] for k in range(1, 7)]
    for i in range(0, len(vertices) - 8, 8):
        for k in range(8):
            j = (k + 1) % 8
            triangles += [[i + k, i + j, i + 8 + j], [i + k, i + 8 + j, i + 8 + k]]
    volume = sum(p[0] * (q[1] * r[2] - q[2] * r[1]) - p[1] * (q[0] * r[2] - q[2] * r[0]) + p[2] * (q[0] * r[1] - q[1] * r[0]) for p, q, r in ([vertices[i] for i in t] for t in triangles))
    sheet._solid(bone, sid, swatch, mat, "body", {"kind": "polyhedron", "vertices": vertices, "triangles": triangles if volume > 0 else [t[::-1] for t in triangles]})
    sheet._shape(bone, sid, swatch, "body", sheet._order(bone, vertices, 0), {"kind": "loft", "sections": [{"at": [r4(u), r4(rise), 0.0], "rx": r4(r), "ry": r4(r), "rotation": [0.5, 0.5, 0.5, 0.5]} for u, rise, r in stations]})


s = Plant("used-alphorn", "rattan-binding", "brass-tarnished", "🪑️objects")
s.cut("""
cross bearer-a bearer-a D@softwood-raw|-.025 .025 0 0 .078 0 .09 .012 .09 .038 .060 .068 .060 .092 .09 .122 .09 .2405 .068 .2625 .068 .2775 .09 .2995 .09 .322 .078 .334 .078 .346 .09 .358 .09 .378 .078 .39 0 .39 0 .32 .018 .302 .018 .088 0 .07|-.025 .025 0 -.01 .07 -.01 .09 .01 .09 .038 .058 .07 .058 .09 .09 .122 .09 .2405 .066 .2645 .066 .2755 .09 .2995 .09 .322 .076 .336 .076 .344 .09 .358 .09 .37 .07 .39 0 .39 0 .33 .022 .308 .022 .072 0 .05|-.03 .03 0 -.01 .09 -.01 .09 .036 .058 .068 .058 .092 .09 .124 .09 .24 .066 .264 .066 .346 .09 .37 .09 .39 0 .39|-.0375 .0375 0 -.01 .09 -.01 .09 .03 .058 .062 .058 .098 .09 .13 .09 .36 .06 .39 0 .39
cross bearer-b bearer-b D@softwood-raw|-.025 .025 0 0 .078 0 .09 .012 .09 .0258 .052 .0638 .052 .0962 .09 .1342 .09 .236 .066 .26 .066 .28 .09 .304 .09 .319 .075 .334 .075 .346 .09 .361 .09 .378 .078 .39 0 .39 0 .32 .018 .302 .018 .088 0 .07|-.025 .025 0 -.01 .07 -.01 .09 .01 .09 .0258 .049 .0668 .049 .0932 .09 .1342 .09 .236 .063 .263 .063 .277 .09 .304 .09 .319 .073 .336 .073 .344 .09 .361 .09 .37 .07 .39 0 .39 0 .33 .022 .308 .022 .072 0 .05|-.03 .03 0 -.01 .09 -.01 .09 .024 .048 .066 .048 .094 .09 .136 .09 .236 .062 .264 .062 .346 .09 .374 .09 .39 0 .39|-.0375 .0375 0 -.01 .09 -.01 .09 .02 .048 .062 .048 .098 .09 .14 .09 .36 .06 .39 0 .39
sail bearer-a sawn-end-a L@softwood-raw|-.01 0 -.385 0 -.335 0 -.335 .068 -.345 .078 -.375 .078 -.385 .068|-|-|-
sail bearer-b sawn-end-b L@softwood-raw|-.01 0 .035 0 .085 0 .085 .068 .075 .078 .045 .078 .035 .068|-|-|-
slab bearer-a pencil-a O@softwood-raw|.09 .092 -.025 .170 .017 .170 .025 .178 .025 .186 -.017 .186 -.025 .178|-|-|-
slab bearer-b pencil-b O@softwood-raw|.09 .092 -.025 .176 .017 .176 .025 .184 .025 .192 -.017 .192 -.025 .184|-|-|-
turn mouthpiece mouthpiece-stem O@maple-turned|1 -.036 .0155 -.018 .0095 .004 .0095|1 -.055 .016 -.034 .016 -.014 .0125 .004 .0125|-|-
turn hand hand-core D@spruce-oiled|1 .02 .0125 1.17 .0175|-|-|-
turn hand hand-shell-1 L|1 .030 .0182 .214 .0191|1 .03 .0190 .42 .0205|1 -.055 .0160 .40 .0215|-
turn hand hand-shell-2 L|1 .226 .0192 .406 .0201 .420 .0172|-|-|-
turn hand hand-grip O@spruce-oiled|1 .414 .0160 .526 .0166|1 .415 .0165 .525 .0170|1 .40 .0195 .54 .0200|-
turn hand hand-shell-3 L|1 .520 .0178 .534 .0207 .814 .0221|1 .52 .0210 1.115 .0240|1 .54 .0220 1.11 .0250|-
turn hand hand-shell-4 L|1 .826 .0222 1.120 .0237|-|-|-
turn hand hand-mouth-collar C|1 0 .0170 .030 .0175|1 0 .0180 .03 .0192|-|-
turn hand hand-collar C|1 1.120 .0232 1.180 .0232|1 1.11 .0255 1.18 .0255|1 1.10 .0265 1.18 .0265|-
turn middle middle-core D@spruce-oiled|1 .046 .0190 1.19 .0260|-|-|-
turn middle middle-shell-1 H|1 .050 .0254 .320 .0274|1 .055 .0258 .60 .0296|1 .075 .0270 1.12 .0340|1 .10 .036 1.25 .036
turn middle middle-shell-2 H|1 .332 .0275 .602 .0295|-|-|-
turn middle middle-tape O@linen-tape|1 .600 .0325 .670 .0333|1 .595 .0335 .675 .0345|-|-
turn middle middle-shell-3 H|1 .668 .0300 .898 .0317|1 .67 .0302 1.135 .0338|-|-
turn middle middle-shell-4 H|1 .910 .0318 1.140 .0335|-|-|-
turn middle middle-collar C|1 1.140 .0330 1.200 .0330|1 1.13 .0350 1.20 .0350|1 1.11 .0360 1.20 .0360|-
turn bell bell-core D@spruce-oiled|1 .056 .0290 .640 .0410|-|-|-
turn bell bell-shell-1 L|1 .060 .0362 .243 .0400|1 .06 .0365 .636 .0480|1 .08 .0375 .636 .0480|1 .10 .0395 .636 .0480
turn bell bell-shell-2 L|1 .255 .0402 .438 .0440|-|-|-
turn bell bell-shell-3 L|1 .450 .0442 .636 .0480|-|-|-
slab foot foot O@maple-turned|-.018 .018 0 .040 .100 .040 .100 .0842 .014 .1261 0 .108|-.018 .018 0 .040 .100 .040 .100 .0842 .016 .1252 0 .105|-.025 .025 0 .040 .100 .040 .100 .0842 0 .1265|-
turn bell-cup cup-ring C@maple-turned|1 -.009 .0530 .013 .0530|1 -.012 .0540 .018 .0540|-|-
turn bell-cup cup-throat L@spruce-oiled|1 .013 .0460 .095 .0520|1 .018 .0470 .095 .0520|1 0 .0480 .105 .0540|1 0 .0480 .155 .0600
turn bell-cup cup-band-low M@paint-worn|1 .093 .0545 .113 .0565|1 .093 .0555 .133 .0605|1 .10 .0565 .14 .0620|-
turn bell-cup cup-rubbed O@paint-worn|1 .113 .0545 .134 .0570|-|-|-
""")
horn(s, """
shell mouthpiece mouthpiece-cup O@maple-turned|.0055 -.055 .0160 -.036 .0160|-|-|-
shell hand hand-tenon O|.0040 1.180 .0148 1.230 .0148|.0050 1.18 .0150 1.23 .0150|.0070 1.18 .0170 1.23 .0170|-
shell middle middle-socket C|.0075 0 .0240 .050 .0245|.0090 0 .0262 .055 .0268|.0110 0 .0285 .075 .0290|.018 0 .040 .10 .040
shell middle middle-tenon O|.0040 1.200 .0248 1.250 .0248|.0050 1.20 .0250 1.25 .0250|.0070 1.20 .0265 1.25 .0265|-
shell bell bell-socket C|.0080 0 .0340 .060 .0354|.0095 0 .0360 .06 .0375|.0110 0 .0385 .08 .0400|.018 0 .043 .10 .044
gore bell bend-1 H|.0480 .0480 0 20|.0480 .0480 0 30|.0480 .0480 0 30 60|.0480 .0480 0 30 60
gore bell bend-2 D|.0480 .0480 20 40|.0480 .0480 30 60|-|-
gore bell bend-3 H|.0480 .0480 40 60|-|-|-
shell bell-cup cup-band-high M@paint-worn|.0080 .134 .0590 .165 .0655|.0090 .133 .0605 .165 .0665|-|-
shell bell-cup cup-flare O@spruce-oiled|.0080 .165 .0640 .200 .0740 .232 .0890|.0090 .165 .0650 .222 .0840|.012 .14 .0600 .205 .0770|-
shell bell-cup cup-rim C@spruce-oiled|.0100 .232 .0895 .250 .1000|.0110 .222 .0840 .250 .1000|.014 .205 .0770 .25 .1000|.022 .155 .0620 .25 .1000
liner bell-cup cup-mouth D@spruce-oiled|.0040 .251 .140 .0510 .200 .0660 .236 .0820|.0050 .251 .142 .0520 .234 .0800|.006 .251 .15 .0530 .236 .0790|.008 .251 .16 .0420 .236 .0720
""")
lying(s.sheets[3], "hand", "hand-shell-1", TONES["L"], None, [(-.055, .019, .033), (1.23, 0, .033)])
s.finish(
    ["A three-part alphorn lies taken apart on two notched cradles: long navy shells in sections on a dark core, cyan collars where the tubes join, and one bend that ends in a hollow octagonal bell with a lit rim.",
     "Ein dreiteiliges Alphorn liegt zerlegt auf zwei gekerbten Lagern: lange marineblaue Schalen in Abschnitten auf dunklem Kern, zyanblaue Kragen an den Steckstellen und ein Bogen, der in einem hohlen achteckigen Becher mit leuchtendem Rand endet.",
     "Three tubes of stepping thickness side by side, the short hook of the bend, the flare from 0.09 to 0.20 m; joined, one slowly widening line of 3.6 m on a small wedge foot.",
     "Drei Rohre von gestufter Dicke nebeneinander, der kurze Haken des Bogens, die Weitung von 0,09 auf 0,20 m; zusammengesteckt eine langsam dicker werdende Linie von 3,6 m auf einem kleinen Keilfuss."],
    [["Rattan binding as octagonal shells with 12 mm seams over the core, bend as three mitred gores; the worn grip a thinner holo neck between two bevelled shell ends, the tape a proud holo cuff, the rubbed flower band two magenta hoops with a pale strip between them; heel of the foot cut off.",
      "Peddigrohrwicklung als achteckige Schalen mit 12-mm-Fugen über dem Kern, Bogen als drei Gehrungsstücke; der durchgescheuerte Griff ein dünnerer Holo-Hals zwischen zwei abgeschrägten Schalenenden, das Leinenband eine vorstehende Holo-Manschette, das abgeriebene Blumenband zwei Magentareifen mit blassem Streifen dazwischen; Ferse des Fusses gekappt.",
      "Single turns of the binding, loose rattan ends, glue seams, wood grain, saw marks.",
      "Einzelne Windungen, lose Rohrenden, Leimfugen, Holzmaserung, Sägespuren."],
     ["One shell per binding section without core or seams, bend in two gores, mouthpiece one turned part, flower band one magenta hoop, collars 70 mm.",
      "Eine Schale je Wicklungsabschnitt ohne Kern und Fugen, Bogen in zwei Stücken, Mundstück ein Teil, Blumenband ein Magentareif, Kragen 70 mm.",
      "Core and seams, cup of the mouthpiece, rubbed strip, sawn ends and pencil marks of the bearers.",
      "Kern und Fugen, Kessel des Mundstücks, abgeriebener Streifen, Sägeenden und Bleistiftmarken der Lagerhölzer."],
     ["Hand tube with mouthpiece one tube with the grip as a holo band of 140 mm, middle tube one shell between two collars of 75 to 90 mm, bend one faceted hook, rim light 45 mm; tubes up to 6 mm thicker than the original.",
      "Handrohr mit Mundstück ein Rohr mit dem Griff als Holo-Band von 140 mm, Mittelrohr eine Schale zwischen zwei Kragen von 75 bis 90 mm, Bogen ein facettierter Haken, Randlicht 45 mm; Rohre bis 6 mm dicker als das Original.",
      "Tape cuff, mouth collar, ring of the bell, feet of the bearers.",
      "Leinenmanschette, Mundkragen, Becherring, Füsse der Lagerhölzer."],
     ["Tubes 66 to 96 mm thick, one cyan collar of 100 mm at each socket, the whole flare a hollow cyan emitter, bearers plain cradles of 75 mm.",
      "Rohre 66 bis 96 mm dick, je ein zyanblauer Kragen von 100 mm an jeder Muffe, der ganze Trichter ein hohles zyanblaues Licht, Lagerhölzer schlichte Wiegen von 75 mm.",
      "Grip, tape, flower band, mouthpiece, tenons and foot.",
      "Griff, Leinenband, Blumenband, Mundstück, Zapfen und Fuss."]])
fine_lines(s, {50: 0.08, 100: 0.06, 200: 0.04, 500: 0.025}, {50: 0.09, 100: 0.07, 200: 0.05, 500: 0.03})
paint_order(s)
open_mouth(s)
