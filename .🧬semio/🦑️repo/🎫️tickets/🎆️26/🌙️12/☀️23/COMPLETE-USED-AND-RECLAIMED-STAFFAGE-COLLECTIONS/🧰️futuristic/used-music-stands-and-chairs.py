"""🎼 Four second-hand orchestra chairs stacked as a fan of navy frames with visor pads, and four folded music stands piled across the top seat, the topmost booklet a cyan sheet.

See ../styles-brief.md and ../style-notes-futuristic.md.
"""
import sys
from pathlib import Path
K = next(p for p in Path(__file__).resolve().parents if (p / "slot.py").is_file())
sys.path.insert(0, str(K.parents[2] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️futuristic"))
from plant_studio import Plant
from fine_lines import fine_lines
from paint_order import paint_order

FRAME = ["0 -.21 0 -.19 .4 -.161 .4 .162 0 .23 0 .25 .41 .18 .85 .274 .85 .254 .42 .162 .42 -.172 .41 -.18",
         "0 -.21 0 -.184 .394 -.155 .394 .157 0 .224 0 .25 .41 .18 .85 .274 .85 .248 .42 .156 .42 -.172 .41 -.18",
         "0 -.21 0 -.17 .39 -.141 .39 .143 0 .21 0 .25 .41 .18 .85 .274 .85 .234 .42 .142 .42 -.18",
         "0 -.21 0 -.15 .39 -.122 .39 .123 0 .19 0 .25 .41 .18 .85 .274 .85 .214 .42 .122 .42 -.18"]
CHAIR = """
facet chair-{k} side-{k}-l {f}|.215 .235 {a}|.21 .235 {b}|.2 .235 {c}|.185 .235 {d}
facet chair-{k} side-{k}-r {f}|-.235 -.215 {a}|-.235 -.21 {b}|-.235 -.2 {c}|-.235 -.185 {d}
facet chair-{k} cross-front-{k} {f}|-.215 .215 .4 -.171 .41 -.181 .42 -.171 .41 -.161|-|-|-
facet chair-{k} cross-back-{k} {f}|-.215 .215 .4 .171 .41 .161 .42 .171 .41 .181|-|-|-
facet chair-{k} ply-seat-{k} L@beech-plywood|-.205 .205 .42 -.2 .432 -.21 .432 .21 .42 .2|-|-|-
facet chair-{k} cushion-{k} V@upholstery|-.2 .2 .432 -.21 .455 -.21 .47 -.195 .47 .2 .46 .21 .432 .21|-.205 .205 .42 -.2 .43 -.21 .45 -.21 .47 -.19 .47 .195 .455 .21 .43 .21 .42 .2|-.2 .2 .42 -.21 .445 -.21 .47 -.185 .47 .21 .42 .21|-.185 .185 .42 -.21 .47 -.21 .47 .21 .42 .21
facet chair-{k} worn-front-{k} O@upholstery|-.16 .1 .44 -.213 .458 -.213 .473 -.198 .473 -.08 .44 -.08|-.17 .11 .43 -.216 .452 -.216 .476 -.192 .476 -.06 .43 -.06|{wear}|-
facet chair-{k} ply-back-{k} L@beech-plywood|-.215 .215 .631 .211 .836 .255 .834 .267 .629 .223|-|-|-
facet chair-{k} back-cushion-{k} V@upholstery|-.2 .2 .6406 .2132 .6438 .1981 .6573 .1923 .8199 .2273 .8298 .2381 .8266 .2532|-.21 .21 .629 .223 .633 .202 .651 .191 .8266 .2286 .838 .246 .834 .267|-.2 .2 .629 .223 .639 .174 .844 .218 .834 .267|-.185 .185 .629 .223 .639 .174 .844 .218 .834 .267
facet chair-{k} tag-{k} C@paper|.075 .165 .707 .2397 .756 .2501 .7554 .253 .7064 .2426|.06 .18 .7021 .2386 .7607 .2512 .7597 .2561 .7011 .2435|{tag}|-
"""
WEAR = "-.2 .2 .42 -.222 .45 -.222 .48 -.19 .48 -.04 .42 -.04"
TAG = ".03 .21 .6874 .2355 .7754 .2543 .7729 .266 .6849 .2472"
STAND = """
turn stand-{i} mast-{i} O@nickel-steel|1 0 .009 .445 .008|1 -.005 .011 .475 .011|1 -.005 .013 .475 .013|1 -.005 .012 .475 .012
turn stand-{i} butt-{i} L@nickel-steel|1 -.005 .012 .02 .01|-|-|-
turn stand-{i} collar-{i} L@nickel-steel|1 .445 .014 .475 .011|1 .44 .016 .475 .013|-|-
facet stand-{i} thumb-{i} D@black-plastic|.012 .036 .477 0 .485 .006 .493 0 .485 -.006|-|-|-
turn inner-{i} rod-{i} C@nickel-steel|1 0 .006 .5 .006|1 0 .008 .5 .008|1 0 .011 .5 .011 .501 .018 .54 .018|1 0 .011 .5 .011 .501 .018 .545 .018
facet inner-{i} yoke-{i} C@nickel-steel|-.015 .015 .5 -.012 .508 -.016 .54 -.016 .54 .012 .532 .02 .5 .02|-.018 .018 .5 -.01 .506 -.016 .54 -.016 .54 .02 .5 .02|-|-
turn sleeve-{i} runner-{i} H@nickel-steel|1 -.015 .01 0 .013 .015 .01|1 -.018 .012 0 .016 .018 .012|-|-
turn leg-{i}-a shank-{i}-a L@nickel-steel|1 0 .006 .338 .005|1 0 .008 .35 .007|1 0 .011 .343 .011|1 0 .012 .341 .012
turn leg-{i}-b shank-{i}-b L@nickel-steel|1 0 .006 .338 .005|1 0 .008 .35 .007|1 0 .011 .343 .011|1 0 .012 .341 .012
turn leg-{i}-c shank-{i}-c L@nickel-steel|1 0 .006 .338 .005|1 0 .008 .35 .007|1 0 .011 .343 .011|1 0 .012 .341 .012
turn leg-{i}-a tip-{i}-a D@black-plastic|1 .338 .008 .352 .007|-|-|-
turn leg-{i}-b tip-{i}-b D@black-plastic|1 .338 .008 .352 .007|-|-|-
turn leg-{i}-c tip-{i}-c D@black-plastic|1 .338 .008 .352 .007|-|-|-
turn strut-{i}-a brace-{i}-a O@nickel-steel|1 0 .005 .14 .005|-|-|-
turn strut-{i}-b brace-{i}-b O@nickel-steel|1 0 .005 .14 .005|-|-|-
turn strut-{i}-c brace-{i}-c O@nickel-steel|1 0 .005 .14 .005|-|-|-
slab desk-{i} sheet-{i} {f}@lacquered-steel|-.0015 .0015 -.04 -.04 -.04 .04 0 .04 0 .24 .27 .24 .29 .22 .29 -.22 .27 -.24 0 -.24 0 -.04|-.002 .003 -.04 -.04 -.04 .04 0 .04 0 .24 .27 .24 .29 .22 .29 -.22 .27 -.24 0 -.24 0 -.04|-.004 .006 -.04 -.24 -.04 .24 .25 .24 .29 .2 .29 -.2 .25 -.24|-.005 .009 -.04 -.24 -.04 .24 .29 .24 .29 -.24
facet desk-{i} corner-{i}-l L@lacquered-steel|.04 .24 0 -.0015 0 .0015 {l50}|.04 .24 0 -.002 0 .003 {l100}|-|-
facet desk-{i} corner-{i}-r L@lacquered-steel|-.24 -.04 0 -.0015 0 .0015 {r50}|-.24 -.04 0 -.002 0 .003 {r100}|-|-
slab desk-{i} score-{i} {p}@paper|-.0055 -.0015 -.005 -.21 -.005 .18 .025 .21 .288 .21 .288 -.21|-.008 -.002 -.005 -.21 -.005 .18 .025 .21 .288 .21 .288 -.21|{p200}|{p500}
slab ledge-{i} lip-{i} L@lacquered-steel|.001 .004 0 -.24 .035 -.24 .035 .24 0 .24|.0035 .0075 0 -.24 .04 -.24 .04 .24 0 .24|{g200} 0 -.24 .05 -.24 .05 .24 0 .24|-
"""
BENT = {0: ("-.04 .0015 -.04 -.0015", "-.04 .003 -.04 -.002"), 4: ("-.04 .0043 -.04 .0013", "-.04 .0058 -.04 .0008"), 10: ("-.0394 .0084 -.0394 .0054", "-.0394 .0099 -.0394 .0049"),
        18: ("-.038 .0139 -.038 .0109", "-.038 .0154 -.038 .0104"), 25: ("-.0363 .0184 -.0363 .0154", "-.0363 .0199 -.0363 .0149"), 30: ("-.0346 .0215 -.0346 .0185", "-.0346 .023 -.0346 .018")}
EARS = {1: (18, 4), 2: (0, 25), 3: (10, 10), 4: (30, 0)}

s = Plant("used-music-stands-and-chairs", "painted-steel", "nickel-steel", "🪑️objects")
for k in (1, 2, 3, 4):
    s.cut(CHAIR.format(k=k, f="HDHD"[k - 1], a=FRAME[0], b=FRAME[1], c=FRAME[2], d=FRAME[3], wear=WEAR if k == 4 else "-", tag=TAG if k == 1 else "-"))
for i in (1, 2, 3, 4):
    left, right = EARS[i]
    top = i == 4
    s.cut(STAND.format(i=i, f="DHDH"[i - 1], l50=BENT[left][0], l100=BENT[left][1], r50=BENT[right][0], r100=BENT[right][1], p="C" if top else "O",
                       p200="-.016 -.004 -.005 -.21 -.005 .16 .045 .21 .288 .21 .288 -.21" if top else "-", p500="-.03 -.005 -.03 -.22 -.03 .22 .28 .22 .28 -.22" if top else "-", g200=".0115 .0195" if top else "0 .004"))

s.finish(
    ["A depot stack of four used orchestra chairs, each a pair of navy side frames with raked back uprights that fan out behind stepped visor cushions, and four folded music stands piled across the top seat; the booklet left on the topmost desk is the cyan sheet of the set.",
     "Ein Depotstapel aus vier gebrauchten Orchesterstühlen, jeder ein Paar marineblauer Seitenrahmen mit geneigten Lehnenholmen, die sich hinter gestuften Visierpolstern auffächern, und vier zusammengeklappte Notenpulte quer über dem obersten Sitz; das auf dem obersten Pult liegen gebliebene Heft ist das zyanblaue Blatt des Satzes.",
     "Chairs 470 mm wide with the seat at 470 mm and the back at 850 mm, stacked 40 mm ahead and 80 mm up each; the pile of desk plates 480 mm wide, 37 mm per stand, overhangs the top seat to the front by 0.24 m; unfolded a stand is a tripod with the tilted plate on a cyan inner rod.",
     "Stühle 470 mm breit mit Sitz auf 470 mm und Lehne auf 850 mm, je 40 mm vor und 80 mm hoch gestapelt; der Stoss der Pultplatten, 480 mm breit und 37 mm je Pult, kragt 0,24 m über den obersten Sitz nach vorn; aufgeklappt ist ein Pult ein Dreibein mit der geneigten Platte auf zyanblauem Innenrohr."],
    [["Each chair side as one faceted frame plate of leg, rail and upright, alternately hull and deep hull so that the fan of uprights reads; two diamond cross rails, plywood seat and back as paler plates, cushions as visor wedges, the worn seat front as a holo cap and the inventory tag as a cyan plate on the back board. Each stand as a holo mast with paler butt and collar, a cyan inner rod and yoke, three paler legs with dark tips, three braces, the desk sheet with its two corners bent by their own angles, the booklet as a holo sheet (cyan on the top stand) and the folded ledge.",
      "Jede Stuhlseite als eine facettierte Rahmenplatte aus Bein, Zarge und Holm, abwechselnd Rumpf und tiefer Rumpf, damit der Fächer der Holme lesbar bleibt; zwei rautenförmige Querzargen, Sperrholzsitz und -lehne als hellere Platten, Polster als Visierkeile, die abgewetzte Sitzvorderkante als Holo-Kappe und das Inventaretikett als zyanblaue Platte auf dem Lehnenbrett. Jedes Pult als Holo-Mast mit hellerem Endstück und Klemme, zyanblauem Innenrohr und Kopf, drei helleren Beinen mit dunklen Kappen, drei Streben, dem Pultblech mit seinen zwei je eigen verbogenen Ecken, dem Heft als Holo-Blatt (zyan auf dem obersten Pult) und der geklappten Leiste.",
      "Glides, stacking buffers, tube plugs and bends, side stretchers (drawn into the side frame), perforation of the desk sheet, chipped enamel.",
      "Gleiter, Stapelpuffer, Rohrstopfen und Bögen, seitliche Streben (in den Seitenrahmen gezeichnet), Lochung des Pultblechs, abgeplatzter Lack."],
     ["Side frames 26 mm, seat board and cushion as one wedge with the worn cap, back board and cushion as one plate 35 mm thick with the tag 5 mm proud; stand tubes 22 mm, legs 16 mm, the bent corners 5 mm thick, booklet 6 mm.",
      "Seitenrahmen 26 mm, Sitzbrett und Polster als ein Keil mit der abgewetzten Kappe, Lehnenbrett und Polster als eine 35 mm starke Platte mit dem Etikett 5 mm vorstehend; Pultrohre 22 mm, Beine 16 mm, die verbogenen Ecken 5 mm stark, Heft 6 mm.",
      "Cross rails, separate plywood plates, butt, thumb screw, leg tips, braces.",
      "Querzargen, einzelne Sperrholzplatten, Endstück, Flügelschraube, Beinkappen, Streben."],
     ["Side frames 40 mm, seat and back as plain wedges 50 mm thick; the worn cap only on the top chair and the tag only on the rearmost back, 12 mm proud; stand as mast, inner rod with the yoke turned into it and legs 22 mm; desk sheet 10 mm with the corners drawn flat into its outline, only the top booklet, 12 mm thick, in cyan.",
      "Seitenrahmen 40 mm, Sitz und Lehne als schlichte Keile von 50 mm; die abgewetzte Kappe nur am obersten Stuhl und das Etikett nur an der hintersten Lehne, 12 mm vorstehend; Pult als Mast, Innenrohr mit angedrehtem Kopf und Beine 22 mm; Pultblech 10 mm mit flach in den Umriss gezeichneten Ecken, nur das oberste Heft, 12 mm stark, in Zyan.",
      "Collar, runner, braces, yoke as its own part, bent corners, the three lower booklets, wear and tags of the other chairs.",
      "Klemme, Schieber, Streben, Kopf als eigenes Teil, verbogene Ecken, die drei unteren Hefte, Abnutzung und Etiketten der übrigen Stühle."],
     ["Side frames 60 mm, seat and back as slabs 50 mm thick; every stand keeps one plate per moving bone: mast, rod and legs 22 to 24 mm, the desk sheet 14 mm; the top booklet as a cyan slab 25 mm thick and 440 mm wide is the only light.",
      "Seitenrahmen 60 mm, Sitz und Lehne als 50 mm starke Platten; jedes Pult behält eine Platte je beweglichem Knochen: Mast, Rohr und Beine 22 bis 24 mm, das Pultblech 14 mm; das oberste Heft als zyanblaue Platte von 25 mm Stärke und 440 mm Breite ist das einzige Licht.",
      "Worn cap, tag, runner, braces and folded ledge, as in the realistic 1:500.",
      "Abgewetzte Kappe, Etikett, Schieber, Streben und geklappte Leiste, wie im realistischen 1:500."]])
fine_lines(s, {50: 0.08, 100: 0.06, 200: 0.05, 500: 0.03}, {50: 0.13, 100: 0.11, 200: 0.09, 500: 0.08})
paint_order(s)
