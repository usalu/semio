"""🪑 A folding balcony table and two folding chairs as three thin navy scissor packs, the replacement slat of the table and the new top board of one chair in cyan.

See ../styles-brief.md and ../style-notes-futuristic.md.
"""
import sys
from pathlib import Path
K = next(p for p in Path(__file__).resolve().parents if (p / "slot.py").is_file())
sys.path.insert(0, str(K.parents[2] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️futuristic"))
from plant_studio import Plant
from fine_lines import fine_lines
from paint_order import paint_order

TABLE = """
slab table-top slat-far H|-.034 -.019 .425 -.29 .435 -.30 .51 -.30 .52 -.29 .52 .256 .498 .262 .487 .286 .466 .30 .435 .30 .425 .29|-|-|-
slab table-top slat-1 L|-.034 -.019 .324 -.29 .334 -.30 .409 -.30 .419 -.29 .419 .29 .409 .30 .369 .30 .363 .18 .357 .30 .334 .30 .324 .29|-|-|-
slab table-top slat-2 H|-.034 -.019 .223 -.29 .233 -.30 .308 -.30 .318 -.29 .318 .29 .308 .30 .233 .30 .223 .29|-|-|-
slab table-top slat-4 H|-.034 -.019 .021 -.29 .031 -.30 .058 -.30 .064 -.14 .070 -.30 .106 -.30 .116 -.29 .116 .29 .106 .30 .031 .30 .021 .29|-|-|-
slab table-top slat-near L|-.034 -.019 -.08 -.29 -.07 -.30 .005 -.30 .015 -.29 .015 .29 .005 .30 -.022 .30 -.028 .21 -.034 .30 -.07 .30 -.08 .29|-.034 -.017 -.08 -.28 -.06 -.30 .118 -.30 .118 .30 -.06 .30 -.08 .28|-|-
slab table-top top-far H|-|-.034 -.017 .223 -.30 .50 -.30 .52 -.28 .52 .246 .466 .30 .223 .30|-|-
slab table-top top H|-|-|-.038 -.008 -.08 -.26 -.04 -.30 .48 -.30 .52 -.26 .52 .23 .45 .30 -.04 .30 -.08 .26|-.046 -.010 -.08 -.30 .52 -.30 .52 .30 -.08 .30
slab table-top slat-new C@hardwood-oiled|-.036 -.017 .122 -.29 .132 -.30 .207 -.30 .217 -.29 .217 .29 .207 .30 .132 .30 .122 .29|-.038 -.013 .122 -.30 .219 -.30 .219 .30 .122 .30|-.046 -.001 .110 -.30 .225 -.30 .225 .30 .110 .30|-.054 -.002 .090 -.30 .235 -.30 .235 .30 .090 .30
slab table-top pot-ring O|-.037 -.034 .347 .09 .3288 .1338 .285 .152 .2412 .1338 .223 .09 .2412 .0462 .285 .028 .285 .046 .2539 .0589 .241 .09 .2539 .1211 .285 .134 .3161 .1211 .329 .09|-.039 -.034 .361 .09 .3411 .1381 .293 .158 .2449 .1381 .225 .09 .2449 .0419 .293 .022 .293 .046 .2619 .0589 .249 .09 .2619 .1211 .293 .134 .3241 .1211 .337 .09|-|-
facet table-top cleat-l D|.261 .289 -.07 -.019 .505 -.019 .505 -.008 .47 .005 -.045 .005 -.07 -.006|.263 .291 -.07 -.017 .505 -.017 .505 -.008 .475 .008 -.05 .008 -.07 -.004|-|-
facet table-top cleat-r D|-.289 -.261 -.07 -.019 .505 -.019 .505 -.008 .47 .005 -.045 .005 -.07 -.006|-.291 -.263 -.07 -.017 .505 -.017 .505 -.008 .475 .008 -.05 .008 -.07 -.004|-|-
facet table-top rack L|-.025 .025 .25 -.019 .465 -.019 .465 .030 .438 .030 .43 .010 .41 .010 .402 .030 .275 .030 .25 .008|-|-|-
facet table-legs leg-c-l L|.240 .260 .0117 -.0175 .398 -.0175 .433 -.0275 .474 -.0275 .509 -.0175 .848 -.0175 .8655 -.007 .8655 .007 .848 .0175 -.0117 .0175|.236 .262 .0117 -.0175 .400 -.0175 .430 -.031 .478 -.031 .508 -.0175 .848 -.0175 .8655 0 .848 .0175 -.0117 .0175|-|-
facet table-legs leg-c-r L|-.260 -.240 .0117 -.0175 .398 -.0175 .433 -.0275 .474 -.0275 .509 -.0175 .848 -.0175 .8655 -.007 .8655 .007 .848 .0175 -.0117 .0175|-.262 -.236 .0117 -.0175 .400 -.0175 .430 -.031 .478 -.031 .508 -.0175 .848 -.0175 .8655 0 .848 .0175 -.0117 .0175|-|-
slab table-legs rail-c H|.0175 .0345 .098 -.25 .108 -.26 .127 -.26 .137 -.25 .137 .25 .127 .26 .108 .26 .098 .25|.0175 .0385 .098 -.26 .137 -.26 .137 .26 .098 .26|.008 .040 .094 -.288 .142 -.288 .142 .288 .094 .288|-
slab table-legs frame-c L|-|-|-.030 .008 .0200 -.288 .0200 -.252 .825 -.252 .825 .252 .0200 .252 .0200 .288 .8655 .288 .8655 -.288|-.030 .010 .0200 -.29 .0200 -.220 .830 -.220 .830 .220 .0200 .220 .0200 .29 .8655 .29 .8655 -.29
facet table-cross leg-d-l D|.219 .239 -.4637 -.0175 -.056 -.0175 -.021 -.0275 .021 -.0275 .056 -.0175 .367 -.0175 .384 -.007 .384 .007 .367 .0175 -.4407 .0175|.210 .235 -.4637 -.0175 -.054 -.0175 -.024 -.031 .024 -.031 .054 -.0175 .367 -.0175 .384 0 .367 .0175 -.4407 .0175|-|-
facet table-cross leg-d-r D|-.239 -.219 -.4637 -.0175 -.056 -.0175 -.021 -.0275 .021 -.0275 .056 -.0175 .367 -.0175 .384 -.007 .384 .007 .367 .0175 -.4407 .0175|-.235 -.210 -.4637 -.0175 -.054 -.0175 -.024 -.031 .024 -.031 .054 -.0175 .367 -.0175 .384 0 .367 .0175 -.4407 .0175|-|-
slab table-cross rail-d H|-.012 .008 -.364 -.219 -.325 -.219 -.325 .219 -.364 .219|-.014 .014 -.364 -.210 -.325 -.210 -.325 .210 -.364 .210|-|-
facet table-cross dowel L|-.219 .219 .3796 -.0054 .3796 .0054 .372 .013 .3612 .013 .3536 .0054 .3536 -.0054 .3612 -.013 .372 -.013|-.210 .210 .3816 -.0062 .3816 .0062 .3728 .015 .3604 .015 .3516 .0062 .3516 -.0062 .3604 -.015 .3728 -.015|-|-
slab table-cross frame-d D|-|-|-.030 .008 -.4469 -.251 -.4469 -.215 .340 -.215 .340 .215 -.4469 .215 -.4469 .251 .384 .251 .384 -.251|-.030 .010 -.4456 -.219 -.4456 -.149 .345 -.149 .345 .149 -.4456 .149 -.4456 .219 .384 .219 .384 -.219
facet table-legs bolt-l C@steel-galvanised|.260 .268 .4678 -.0058 .4678 .0058 .4596 .014 .4480 .014 .4398 .0058 .4398 -.0058 .4480 -.014 .4596 -.014|.262 .274 .4698 -.0066 .4698 .0066 .4604 .016 .4472 .016 .4378 .0066 .4378 -.0066 .4472 -.016 .4604 -.016|.288 .300 .4838 -.0124 .4838 .0124 .4662 .030 .4414 .030 .4238 .0124 .4238 -.0124 .4414 -.030 .4662 -.030|-
facet table-legs bolt-r C@steel-galvanised|-.268 -.260 .4678 -.0058 .4678 .0058 .4596 .014 .4480 .014 .4398 .0058 .4398 -.0058 .4480 -.014 .4596 -.014|-.274 -.262 .4698 -.0066 .4698 .0066 .4604 .016 .4472 .016 .4378 .0066 .4378 -.0066 .4472 -.016 .4604 -.016|-.300 -.288 .4838 -.0124 .4838 .0124 .4662 .030 .4414 .030 .4238 .0124 .4238 -.0124 .4414 -.030 .4662 -.030|-
facet table-legs rust M@steel-galvanised|-.264 -.260 .295 0 .315 -.011 .420 -.011 .432 0 .420 .011 .315 .011|-.270 -.262 .290 0 .315 -.0125 .415 -.0125 .415 .0125 .315 .0125|-|-
"""

CHAIR = """
facet {c}-back {c}-stile-l {s}|.180 .200 -.0093 -.0175 .300 -.0175 .335 -.0275 .377 -.0275 .412 -.0175 .930 -.0175 .968 -.004 .968 .0175 .0093 .0175|.176 .201 -.0093 -.0175 .304 -.0175 .334 -.031 .378 -.031 .408 -.0175 .930 -.0175 .968 0 .968 .0175 .0093 .0175|-|-
facet {c}-back {c}-stile-r {s}|-.200 -.180 -.0093 -.0175 .300 -.0175 .335 -.0275 .377 -.0275 .412 -.0175 .930 -.0175 .968 -.004 .968 .0175 .0093 .0175|-.201 -.176 -.0093 -.0175 .304 -.0175 .334 -.031 .378 -.031 .408 -.0175 .930 -.0175 .968 0 .968 .0175 .0093 .0175|-|-
slab {c}-back {c}-front-rail {r}|-.0335 -.0175 .088 -.19 .098 -.20 .117 -.20 .127 -.19 .127 .19 .117 .20 .098 .20 .088 .19|-.0385 -.0175 .088 -.20 .127 -.20 .127 .20 .088 .20|-.050 -.020 .084 -.201 .134 -.201 .134 .201 .084 .201|-
slab {c}-back {c}-frame {s}|-|-|-.020 .020 .0106 -.201 .0106 -.165 .892 -.165 .892 .165 .0106 .165 .0106 .201 .938 .201 .968 .171 .968 .155 .944 .155 .944 -.155 .968 -.155 .968 -.171 .938 -.201|-.025 .025 .0132 -.20 .0132 -.136 .900 -.136 .900 .136 .0132 .136 .0132 .20 .968 .20 .968 -.20
facet {c}-legs {c}-leg-l {g}|.159 .179 -.4334 -.014 -.050 -.014 -.018 -.022 .018 -.022 .050 -.014 .157 -.014 .171 -.005 .171 .005 .157 .014 -.4618 .014|-|-|-
facet {c}-legs {c}-leg-r {g}|-.179 -.159 -.4334 -.014 -.050 -.014 -.018 -.022 .018 -.022 .050 -.014 .157 -.014 .171 -.005 .171 .005 .157 .014 -.4618 .014|-|-|-
slab {c}-legs {c}-rear-rail {r}|-.011 .009 -.362 -.159 -.328 -.159 -.328 .159 -.362 .159|-|-|-
slab {c}-legs {c}-leg-frame {g}|-|-.014 .014 -.4334 -.175 -.4334 -.150 -.363 -.150 -.363 .150 -.4334 .150 -.4334 .175 .151 .175 .171 .155 .171 .150 -.327 .150 -.327 -.150 .171 -.150 .171 -.155 .151 -.175|-.020 .020 -.4274 -.164 -.4274 -.128 -.368 -.128 -.368 .128 -.4274 .128 -.4274 .164 .171 .164 .171 .128 -.318 .128 -.318 -.128 .171 -.128 .171 -.164|-.012 .028 -.4355 -.135 -.4355 -.071 .120 -.071 .120 .071 -.4355 .071 -.4355 .135 .171 .135 .171 -.135
facet {c}-seat {c}-seat-rail-l D|.136 .158 -.045 -.012 .31 -.012 .318 0 .31 .012 -.02 .012 -.045 .002|-|-|-
facet {c}-seat {c}-seat-rail-r D|-.158 -.136 -.045 -.012 .31 -.012 .318 0 .31 .012 -.02 .012 -.045 .002|-|-|-
slab {c}-seat {c}-seat-0 {p}|-.025 -.012 -.045 -.146 -.033 -.158 .020 -.158 .020 .158 -.033 .158 -.045 .146|-.026 .012 -.045 -.140 -.027 -.158 .072 -.158 .072 .158 -.027 .158 -.045 .140|-|-
slab {c}-seat {c}-seat-1 {q}|-.025 -.012 .028 -.158 .094 -.158 .094 .158 .028 .158|-.026 .012 .078 -.158 .192 -.158 .192 .158 .078 .158|-|-
slab {c}-seat {c}-seat-2 {p}|{split}|-.026 .012 .198 -.158 .297 -.158 .315 -.140 .315 .140 .297 .158 .198 .158|-|-
slab {c}-seat {c}-seat-3 {q}|-.025 -.012 .176 -.158 .242 -.158 .242 .158 .176 .158|-|-|-
slab {c}-seat {c}-seat-4 {p}|-.025 -.012 .250 -.158 .303 -.158 .315 -.146 .315 .146 .303 .158 .250 .158|-|-|-
slab {c}-seat {c}-seat {p}|-|-|-.026 .014 -.045 -.100 -.018 -.127 .288 -.127 .315 -.100 .315 .100 .288 .127 -.018 .127 -.045 .100|-.044 -.010 -.045 -.135 .315 -.135 .315 .135 -.045 .135
facet {c}-back {c}-bolt-l C@steel-galvanised|.200 .207 .3700 -.0058 .3700 .0058 .3618 .014 .3502 .014 .3420 .0058 .3420 -.0058 .3502 -.014 .3618 -.014|-|-|-
facet {c}-back {c}-bolt-r C@steel-galvanised|-.207 -.200 .3700 -.0058 .3700 .0058 .3618 .014 .3502 .014 .3420 .0058 .3420 -.0058 .3502 -.014 .3618 -.014|-|-|-
facet {c}-back {c}-rust M@steel-galvanised|-.204 -.200 .215 0 .235 -.011 .322 -.011 .334 0 .322 .011 .235 .011|-|-|-
"""
WHOLE = "-.025 -.012 .102 -.158 .168 -.158 .168 .158 .102 .158"
SPLIT = "-.025 -.012 .102 -.158 .128 -.158 .134 -.060 .140 -.158 .168 -.158 .168 .158 .102 .158"

BACK_A = """
slab chair-a-back chair-a-board-low H|-.008 .008 .834 -.180 .884 -.180 .884 .180 .834 .180|-|-|-
slab chair-a-back chair-a-board-top L|-.008 .008 .892 -.180 .942 -.180 .942 .180 .892 .180|-|-|-
slab chair-a-back chair-a-board H|-|-.012 .012 .834 -.176 .942 -.176 .942 .176 .834 .176|-.028 .026 .834 -.164 .948 -.164 .948 .164 .834 .164|-.035 .035 .834 -.20 .968 -.20 .968 .20 .834 .20
"""
BACK_B = """
slab chair-b-back chair-b-board-low L|-.008 .008 .834 -.180 .884 -.180 .884 .180 .834 .180|-.012 .012 .834 -.176 .882 -.176 .882 .176 .834 .176|-.018 .024 .834 -.164 .884 -.164 .884 .164 .834 .164|-
slab chair-b-back chair-b-board-new C@hardwood-oiled|-.010 .010 .892 -.180 .942 -.180 .942 .180 .892 .180|-.016 .016 .888 -.176 .944 -.176 .944 .176 .888 .176|-.024 .030 .888 -.164 .950 -.164 .950 .164 .888 .164|-.028 .035 .834 -.20 .968 -.20 .968 .20 .834 .20
"""


def facing(design):
    """🪞 Chair B faces chair A: its rig folds the other way, so every v coordinate changes its sign."""
    lines = []
    for line in design.strip().splitlines():
        label, *cells = line.split("|")
        turned = []
        for cell in cells:
            values = cell.split()
            if len(values) > 1:
                numbers = [float(v) for v in values]
                numbers = [-numbers[1], -numbers[0], *numbers[2:]] if label.startswith("slab") else [*numbers[:2], *[-n if i % 2 else n for i, n in enumerate(numbers[2:])]]
                cell = " ".join(map(str, numbers))
            turned.append(cell)
        lines.append("|".join([label, *turned]))
    return "\n".join(lines)


s = Plant("used-balcony-furniture-set", "hardwood-weathered", "hardwood-weathered", "🪑️objects")
s.cut(facing(CHAIR.format(c="chair-b", s="L", g="D", r="H", p="L", q="H", split=WHOLE)))
s.cut(facing(BACK_B))
s.cut(CHAIR.format(c="chair-a", s="H", g="L", r="D", p="H", q="L", split=SPLIT))
s.cut(BACK_A)
s.cut(TABLE)
s.finish(
    ["A small folding table and two folding chairs of greyed hardwood, stored as three thin leaning packs of navy slats and scissor legs; the one new slat of the table and the one new top board of a chair are the cyan lights of the set.",
     "Ein kleiner Klapptisch und zwei Klappstühle aus vergrautem Hartholz, verstaut als drei dünne lehnende Pakete aus marineblauen Latten und Scherenbeinen; die eine neue Latte des Tisches und das eine neue obere Brett eines Stuhls sind die zyanblauen Lichter der Garnitur.",
     "Table 0.60 m square and 0.74 m high, chairs 0.40 m wide with the seat at 0.45 m and the raked back at 0.86 m; every leg a straight blade that thickens to a knee at its scissor bolt, every slat end cut at 45 degrees.",
     "Tisch 0,60 m im Quadrat und 0,74 m hoch, Stühle 0,40 m breit mit Sitz auf 0,45 m und geneigter Lehne auf 0,86 m; jedes Bein eine gerade Klinge, die sich am Scherenbolzen zu einem Knie verdickt, jedes Lattenende unter 45 Grad geschnitten."],
    [["Six table slats and five seat slats in alternating navy steps, legs of 20 mm with a 10 mm knee, bolt heads as cyan octagons of 28 mm; the broken table corner as a stepped cut, the split seat slat and the three checked ends of the table slats as wedge notches, the flowerpot ring as an open holo octagon, the rust run below the scissor bolt of each piece as one magenta blade on the side seen.",
      "Sechs Tischlatten und fünf Sitzlatten in wechselnden Marinestufen, Beine von 20 mm mit einem Knie von 10 mm, Bolzenköpfe als zyanblaue Achtecke von 28 mm; die gebrochene Tischecke als gestufter Schnitt, die gerissene Sitzlatte und die drei gerissenen Enden der Tischlatten als Keilkerben, der Blumentopfring als offenes Holo-Achteck, die Rostspur unter dem Scherenbolzen jedes Stücks als eine Magentaklinge auf der gesehenen Seite.",
      "Hinge bolts and seat pins, the rust runs on the far side.",
      "Scharnierbolzen und Sitzstifte, die Rostspuren der abgewandten Seite."],
     ["Table top as a far field, the cyan slat and a near field; seats as three broad boards of 38 mm, rear legs of a chair one frame plate with its rail; legs widened to 25 mm, ring, rust and table bolts enlarged.",
      "Tischplatte als hinteres Feld, zyanblaue Latte und vorderes Feld; Sitze als drei breite Bretter von 38 mm, die hinteren Beine eines Stuhls eine Rahmenplatte mit ihrer Sprosse; Beine auf 25 mm verbreitert, Ring, Rost und Tischbolzen vergrössert.",
      "Notched rack, chair bolts, seat rails, the split in the seat slat.",
      "Rastleiste, Stuhlbolzen, Sitzleisten, der Riss in der Sitzlatte."],
     ["Each leg pair one open frame plate of 38 to 40 mm with legs 36 mm wide, nested side by side; table top one plate of 30 mm with a 70 mm broken corner and the cyan slat as a band of 115 mm; the new chair board 62 mm high, table bolts 60 mm.",
      "Jedes Beinpaar eine offene Rahmenplatte von 38 bis 40 mm mit 36 mm breiten Beinen, seitlich ineinander geschachtelt; Tischplatte eine Platte von 30 mm mit einer gebrochenen Ecke von 70 mm und der zyanblauen Latte als Band von 115 mm; das neue Stuhlbrett 62 mm hoch, Tischbolzen 60 mm.",
      "Flowerpot ring, rust, cleats, the foot rail of the locking frame, joints between the seat boards.",
      "Blumentopfring, Rost, Querleisten, die Fusssprosse des Rastrahmens, Fugen zwischen den Sitzbrettern."],
     ["Three plates a piece: two crossing frames with legs 64 to 70 mm wide, the inner nested in the outer, and a slab for top or seat; the cyan slat a band of 145 mm, the back of the repaired chair one cyan board.",
      "Drei Platten je Stück: zwei gekreuzte Rahmen mit 64 bis 70 mm breiten Beinen, der innere im äusseren geschachtelt, und eine Platte für Tisch oder Sitz; die zyanblaue Latte ein Band von 145 mm, die Lehne des reparierten Stuhls ein zyanblaues Brett.",
      "Broken corner, foot rails, bolts, the lower back board.",
      "Gebrochene Ecke, Fusssprossen, Bolzen, das untere Lehnenbrett."]])
fine_lines(s, {50: 0.12, 100: 0.09, 200: 0.06, 500: 0.03}, {50: 0.08, 100: 0.07, 200: 0.05, 500: 0.03})
paint_order(s)
