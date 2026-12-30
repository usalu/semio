"""🎠 A board-built rocking horse stands on a folded blanket: faceted bow rockers, an octagonal barrel under a magenta saddle band, the replaced mane as a cyan saw-tooth crest.

See ../styles-brief.md and ../style-notes-futuristic.md.
"""
import sys
from pathlib import Path
K = next(p for p in Path(__file__).resolve().parents if (p / "slot.py").is_file())
sys.path.insert(0, str(K.parents[2] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️futuristic"))
from plant_studio import Plant
from fine_lines import fine_lines
from paint_order import paint_order

s = Plant("used-rocking-horse", "softwood-painted", "wool-yarn", "🪑️objects")
s.cut("""
slab blanket blanket V@felt-blanket|0 .02 0 -.22 .03 -.25 1.13 -.25 1.16 -.22 1.16 .22 1.13 .25 .03 .25 0 .22|0 .02 0 -.21 .04 -.25 1.12 -.25 1.16 -.21 1.16 .21 1.12 .25 .04 .25 0 .21|0 .02 0 -.19 .06 -.25 1.10 -.25 1.16 -.19 1.16 .19 1.10 .25 .06 .25 0 .19|0 .02 0 -.15 .10 -.25 1.06 -.25 1.16 -.15 1.16 .15 1.06 .25 .10 .25 0 .15
sail rocker-r rocker-r H@beech-painted|-.152 -.126 -.4169 .0987 -.3169 .0651 -.1719 .0351 .0241 .0201 .2201 .0351 .3651 .0651 .4651 .0987 .4391 .1491 .3041 .1101 .1651 .0861 .0241 .0781 -.1169 .0861 -.2559 .1101 -.3909 .1491|-.152 -.126 -.4569 .1121 -.2209 .0431 .0241 .0201 .2691 .0431 .5051 .1121 .5231 .1351 .4981 .1681 .4831 .1661 .3041 .1101 .0241 .0781 -.2559 .1101 -.4349 .1661 -.4499 .1681 -.4749 .1351|-|-
sail rocker-l rocker-l H@beech-painted|.126 .152 -.4169 .0987 -.3169 .0651 -.1719 .0351 .0241 .0201 .2201 .0351 .3651 .0651 .4651 .0987 .4391 .1491 .3041 .1101 .1651 .0861 .0241 .0781 -.1169 .0861 -.2559 .1101 -.3909 .1491|.126 .152 -.4569 .1121 -.2209 .0431 .0241 .0201 .2691 .0431 .5051 .1121 .5231 .1351 .4981 .1681 .4831 .1661 .3041 .1101 .0241 .0781 -.2559 .1101 -.4349 .1661 -.4499 .1681 -.4749 .1351|-|-
sail rocker-r tip-front-r O@beech-painted|-.152 -.126 .4651 .0987 .5051 .1121 .5231 .1351 .4981 .1681 .4831 .1661 .4391 .1491|-|-|-
sail rocker-r tip-rear-r O@beech-painted|-.152 -.126 -.4169 .0987 -.3909 .1491 -.4349 .1661 -.4499 .1681 -.4749 .1351 -.4569 .1121|-|-|-
sail rocker-l tip-front-l O@beech-painted|.126 .152 .4651 .0987 .5051 .1121 .5231 .1351 .4981 .1681 .4831 .1661 .4391 .1491|-|-|-
sail rocker-l tip-rear-l O@beech-painted|.126 .152 -.4169 .0987 -.3909 .1491 -.4349 .1661 -.4499 .1681 -.4749 .1351 -.4569 .1121|-|-|-
sail rocker-r side-frame-r D@beech-painted|-|-|-.154 -.096 -.4569 .1121 -.2209 .0431 .0241 .0201 .2691 .0431 .5051 .1121 .5231 .1351 .4981 .1681 .4831 .1661 .31 .112 .1918 .445 .10 .445 .245 .10 .0241 .0781 -.20 .10 -.0998 .445 -.1923 .445 -.285 .113 -.4349 .1661 -.4499 .1681 -.4749 .1351|-.152 -.077 -.4569 .1121 -.2209 .0431 .0241 .0201 .2691 .0431 .5051 .1121 .52 .14 .49 .19 .33 .13 .20 .445 .09 .445 .21 .12 .0241 .095 -.17 .12 -.09 .445 -.20 .445 -.30 .135 -.44 .19 -.472 .14
sail rocker-l side-frame-l D@beech-painted|-|-|.096 .154 -.4569 .1121 -.2209 .0431 .0241 .0201 .2691 .0431 .5051 .1121 .5231 .1351 .4981 .1681 .4831 .1661 .31 .112 .1918 .445 .10 .445 .245 .10 .0241 .0781 -.20 .10 -.0998 .445 -.1923 .445 -.285 .113 -.4349 .1661 -.4499 .1681 -.4749 .1351|.077 .152 -.4569 .1121 -.2209 .0431 .0241 .0201 .2691 .0431 .5051 .1121 .52 .14 .49 .19 .33 .13 .20 .445 .09 .445 .21 .12 .0241 .095 -.17 .12 -.09 .445 -.20 .445 -.30 .135 -.44 .19 -.472 .14
sail rocker-r mending-plate C@zinc-steel|-.155 -.152 -.2315 .0585 -.1227 .0412 -.118 .0709 -.2267 .0881|-.172 -.152 -.24 .055 -.115 .037 -.11 .073 -.235 .091|-.184 -.154 -.24 .055 -.115 .037 -.11 .073 -.235 .091|-
sail crossbar-f crossbar-f D@beech-painted|-.126 .126 .408 .097 .474 .12 .468 .139 .402 .116|-.126 .126 .408 .097 .474 .12 .468 .139 .402 .116|-|-
sail crossbar-r crossbar-r D@beech-painted|-.126 .126 -.4258 .1202 -.3598 .0972 -.3538 .1162 -.4198 .1392|-.126 .126 -.4258 .1202 -.3598 .0972 -.3538 .1162 -.4198 .1392|-|-
facet leg-fr leg-fr L|-.126 -.1 .415 .042 .378 -.042 .29 -.036 .075 -.02 .035 -.03 .04 .03 .075 .016 .29 .018|-.126 -.1 .415 .042 .378 -.042 .29 -.036 .075 -.022 .03 -.036 -.002 -.036 -.021 -.02 -.003 .033 .04 .033 .075 .018 .29 .02|-|-
facet leg-fl leg-fl L|.1 .126 .415 .042 .378 -.042 .29 -.036 .075 -.02 .035 -.03 .04 .03 .075 .016 .29 .018|.1 .126 .415 .042 .378 -.042 .29 -.036 .075 -.022 .03 -.036 -.002 -.036 -.021 -.02 -.003 .033 .04 .033 .075 .018 .29 .02|-|-
facet leg-rr leg-rr L|-.126 -.1 .408 -.043 .30 -.032 .075 -.022 .035 -.03 .03 .03 .08 .012 .2 .018 .293 .043 .374 .043|-.126 -.1 .408 -.043 .30 -.032 .075 -.024 .035 -.034 -.004 -.034 -.02 .022 0 .035 .03 .035 .08 .014 .2 .018 .293 .043 .374 .043|-|-
facet leg-rl leg-rl L|.1 .126 .408 -.043 .30 -.032 .075 -.022 .035 -.03 .03 .03 .08 .012 .2 .018 .293 .043 .374 .043|.1 .126 .408 -.043 .30 -.032 .075 -.024 .035 -.034 -.004 -.034 -.02 .022 0 .035 .03 .035 .08 .014 .2 .018 .293 .043 .374 .043|-|-
facet leg-fr hoof-fr D|-.126 -.1 .035 -.036 .04 .033 -.003 .033 -.021 -.02 -.002 -.036|-|-|-
facet leg-fl hoof-fl D|.1 .126 .035 -.036 .04 .033 -.003 .033 -.021 -.02 -.002 -.036|-|-|-
facet leg-rr hoof-rr D|-.126 -.1 .035 -.034 .03 .035 0 .035 -.02 .022 -.004 -.034|-|-|-
facet leg-rl hoof-rl D|.1 .126 .035 -.034 .03 .035 0 .035 -.02 .022 -.004 -.034|-|-|-
turn barrel barrel H|1.2 0 .05 .075 .085 .475 .085 .55 .05|1.2 0 .055 .075 .085 .475 .085 .55 .055|1.2 0 .085 .55 .085|1.18 0 .088 .55 .088
turn saddle saddle-rear M@vinyl-foam|1.185 0 .092 .06 .092|-|-|-
turn saddle saddle M@vinyl-foam|1.185 .07 .092 .196 .092|1.185 0 .093 .196 .093|1.18 0 .095 .196 .095|1.175 0 .097 .196 .097
facet head head L|-.017 .017 0 .085 .11 .079 .205 .056 .284 .012 .316 .021 .327 .014 .322 .002 .299 -.017 .291 -.049 .181 -.215 .163 -.23 .139 -.23 .124 -.211 .146 -.134 .143 -.101 .112 -.088 -.02 -.091|-.017 .017 0 .085 .2 .058 .284 .012 .32 .02 .328 .006 .299 -.017 .29 -.05 .18 -.215 .163 -.23 .139 -.23 .124 -.211 .145 -.12 .112 -.088 -.02 -.091|-.025 .025 0 .085 .2 .058 .29 .012 .327 .012 .30 -.02 .29 -.05 .185 -.22 .13 -.22 .145 -.11 -.02 -.091|-.0375 .0375 0 .088 .20 .07 .322 .03 .335 -.03 .21 -.215 .125 -.215 .145 -.11 -.02 -.091
facet head eye C@softwood-painted|-.019 .019 .262 -.035 .25 -.047 .238 -.035 .25 -.023|-|-|-
sail mane/head mane C|-.03 .03 .118 .49 .082 .498 .115 .598 .129 .59 .168 .688 .182 .679 .222 .742 .246 .755 .262 .72 .24 .71 .197 .66 .15 .58|-.03 .03 .118 .49 .082 .498 .115 .598 .135 .588 .222 .742 .246 .755 .262 .72 .24 .71 .15 .58|-.03 .03 .125 .485 .075 .50 .115 .61 .215 .745 .245 .76 .262 .72 .15 .57|-.045 .045 .13 .47 .06 .50 .11 .63 .22 .76 .275 .72 .17 .58
sail mane forelock C|-.022 .022 .272 .748 .30 .736 .33 .698 .318 .688 .296 .71 .276 .72|-.022 .022 .272 .748 .30 .736 .33 .698 .312 .683 .276 .72|-|-
facet handle handle O@beech-bare|-.13 .13 .012 -.005 .012 .005 .005 .012 -.005 .012 -.012 .005 -.012 -.005 -.005 -.012 .005 -.012|-.13 .13 .0125 -.0052 .0125 .0052 .0052 .0125 -.0052 .0125 -.0125 .0052 -.0125 -.0052 -.0052 -.0125 .0052 -.0125|-.13 .13 .02 -.0083 .02 .0083 .0083 .02 -.0083 .02 -.02 .0083 -.02 -.0083 -.0083 -.02 .0083 -.02|-.13 .13 .0375 -.0155 .0375 .0155 .0155 .0375 -.0155 .0375 -.0375 .0155 -.0375 -.0155 -.0155 -.0375 .0155 -.0375
facet footrest footrest O@beech-bare|-.18 .18 .013 -.0054 .013 .0054 .0054 .013 -.0054 .013 -.013 .0054 -.013 -.0054 -.0054 -.013 .0054 -.013|-.18 .18 .0135 -.0056 .0135 .0056 .0056 .0135 -.0056 .0135 -.0135 .0056 -.0135 -.0056 -.0056 -.0135 .0056 -.0135|-.18 .18 .02 -.0083 .02 .0083 .0083 .02 -.0083 .02 -.02 .0083 -.02 -.0083 -.0083 -.02 .0083 -.02|-
turn tail tail O@sisal|1.1 0 .012 .17 .027 .26 .01|1.1 0 .0125 .26 .027|1 0 .025 .26 .028|1 0 .04 .26 .042
""")
s.finish(
    ["A board-built rocking horse stands on a folded moving blanket: faceted bow rockers, an octagonal barrel under a magenta saddle band and the replaced mane as a cyan saw-tooth crest.",
     "Ein aus Brettern gebautes Schaukelpferd steht auf einer gefalteten Umzugsdecke: facettierte Bogenkufen, ein achteckiger Rumpf unter einem magentafarbenen Sattelband und die ersetzte Mähne als zyanblauer Sägezahnkamm.",
     "Rockers longer than the horse, a flat head held high and forward with the handle sticking out on both sides, stiff splayed leg boards lapped inside the rockers, the tail hanging free.",
     "Kufen länger als das Pferd, ein flacher, hoch und nach vorn gehaltener Kopf mit beidseits herausragender Griffstange, steife, gespreizte Beinbretter innen an den Kufen, der Schweif frei hängend."],
    [["Rocker arc cut to six facets with the vertices on the true curve, barrel as octagon in three tiers, hooves as dark blocks; worn rocker tips as holo plates, mending plate as cyan plate 3 mm proud, chipped ear as a 45° cut, cracked saddle as an open seam of 10 mm between two bands, the yarn mane and forelock wider than the head board and cyan, eye as cyan node through the board.",
      "Kufenbogen in sechs Facetten mit den Ecken auf der wahren Kurve, Rumpf als Achteck in drei Stufen, Hufe als dunkle Klötze; abgewetzte Kufenspitzen als Holo-Platten, Flickblech als 3 mm vorstehende Zyanplatte, abgesplittertes Ohr als 45°-Schnitt, gerissener Sattel als offene Fuge von 10 mm zwischen zwei Bändern, Garnmähne und Stirnschopf breiter als das Kopfbrett und zyan, Auge als Zyanknoten durch das Brett.",
      "Bolts and screws, bridle, nostril and mouth, dapples, saddle seams, staples, tail whipping, leg scuffs.",
      "Bolzen und Schrauben, Zaumzeug, Nüster und Maul, Apfelung, Sattelnähte, Klammern, Schweifbindung, Schrammen an den Beinen."],
     ["Each rocker one bow of four facets with its tips, legs one board with the hoof, saddle one band, mane with two teeth, tail one tapered shard; mending plate 20 mm proud, dowels 25 and 27 mm.",
      "Jede Kufe ein Bogen aus vier Facetten samt Spitzen, Beine je ein Brett mit Huf, Sattel ein Band, Mähne mit zwei Zähnen, Schweif eine verjüngte Scherbe; Flickblech 20 mm vorstehend, Stangen 25 und 27 mm.",
      "Worn tips as parts, hooves, eye, saddle crack.",
      "Abgewetzte Spitzen als Teile, Hufe, Auge, Sattelriss."],
     ["Rocker and both legs of a side merged into one frame plate of 58 mm, barrel one octagonal prism, head board 50 mm thick and raised in hull-lift under the cyan mane band, dowels 40 mm; mending plate 30 mm proud.",
      "Kufe und beide Beine einer Seite zu einer Rahmenplatte von 58 mm verschmolzen, Rumpf ein Achteckprisma, Kopfbrett 50 mm dick und in Hull-Lift gehoben unter dem zyanblauen Mähnenband, Stangen 40 mm; Flickblech 30 mm vorstehend.",
      "Cross bars, forelock, ear, rocker tips.",
      "Querleisten, Stirnschopf, Ohr, Kufenspitzen."],
     ["Two side frames of 75 mm with rockers widened to 75 mm and legs of 110 mm, barrel prism, saddle as full magenta band, head wedge of 75 mm carrying the mane as a cyan band of 75 mm (bound to the head), handle bar of 75 mm, tail of 80 mm.",
      "Zwei Seitenrahmen von 75 mm mit auf 75 mm verbreiterten Kufen und Beinen von 110 mm, Rumpfprisma, Sattel als volles Magentaband, Kopfkeil von 75 mm mit der Mähne als Zyanband von 75 mm (am Kopf gebunden), Griffstange von 75 mm, Schweif von 80 mm.",
      "Footrest, cross bars, mending plate, forelock.",
      "Fussstange, Querleisten, Flickblech, Stirnschopf."]])
fine_lines(s, {100: 0.12, 200: 0.09, 500: 0.04}, {500: 0.08})
paint_order(s)
