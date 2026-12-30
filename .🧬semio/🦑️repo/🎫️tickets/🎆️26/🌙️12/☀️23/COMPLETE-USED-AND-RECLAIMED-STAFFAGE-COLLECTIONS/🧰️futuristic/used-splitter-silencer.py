"""🔇 A duct silencer on two bearers: four chamfered baffle noses and five slits of daylight in a holo flange frame, a cyan flow arrow on the side panel and the torn fleece of the pulled splitter as a cyan wound.

See ../styles-brief.md and ../style-notes-futuristic.md.
"""
import sys
from pathlib import Path
K = next(p for p in Path(__file__).resolve().parents if (p / "slot.py").is_file())
sys.path.insert(0, str(K.parents[2] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️futuristic"))
from plant_studio import Plant
from fine_lines import fine_lines
from paint_order import paint_order

s = Plant("used-splitter-silencer", "galvanised-steel", "galvanised-steel", "🧱️components")
s.cut("""
facet bearers bearer-a D@softwood|-.6 .6 .25 0 .35 0 .35 .08 .33 .1 .27 .1 .25 .08|-.6 .6 .25 0 .35 0 .35 .075 .325 .1 .275 .1 .25 .075|-.6 .6 .25 0 .35 0 .35 .07 .32 .1 .28 .1 .25 .07|-.6 .6 .2375 0 .3625 0 .3625 .1 .2375 .1
facet bearers bearer-b D@softwood|-.6 .6 .9 0 1 0 1 .08 .98 .1 .92 .1 .9 .08|-.6 .6 .9 0 1 0 1 .075 .975 .1 .925 .1 .9 .075|-.6 .6 .9 0 1 0 1 .07 .97 .1 .93 .1 .9 .07|-.6 .6 .8875 0 1.0125 0 1.0125 .1 .8875 .1
facet casing side-right H|-.5 -.49 0 0 1.25 0 1.25 .8 0 .8|-.5 -.48 0 0 1.25 0 1.25 .8 0 .8|-|-
facet casing side-left H|.49 .5 0 0 1.25 0 1.25 .8 0 .8|.48 .5 0 0 1.25 0 1.25 .8 0 .8|-|-
slab casing top-panel L|.79 .8 0 -.49 1.25 -.49 1.25 .49 0 .49|.78 .8 0 -.48 1.25 -.48 1.25 .48 0 .48|-|-
slab casing bottom-panel D|0 .01 0 -.49 1.25 -.49 1.25 .49 0 .49|0 .02 0 -.48 1.25 -.48 1.25 .48 0 .48|-|-
cross casing shell-lit H|-|-|0 1.25 0 -.5 .8 -.5 .8 .5 .775 .5 .775 -.475 0 -.475|0 1.25 0 -.53 .83 -.53 .83 .53 .775 .53 .775 -.475 0 -.475
cross casing shell-shade D|-|-|0 1.25 0 -.475 0 .5 .775 .5 .775 .475 .025 .475 .025 -.475|0 1.25 0 -.475 0 .53 .775 .53 .775 .475 .025 .475 .025 -.475
cross casing flange-rear-upper O|0 .012 -.03 -.53 .82 -.53 .83 -.52 .83 .53 .8 .53 .8 -.5 -.03 -.5|0 .025 -.03 -.53 .82 -.53 .83 -.52 .83 .53 .8 .53 .8 -.5 -.03 -.5|0 .05 -.03 -.53 .82 -.53 .83 -.52 .83 .53 .8 .53 .8 -.5 -.03 -.5|-
cross casing flange-rear-lower O|0 .012 .8 .5 .8 .53 -.02 .53 -.03 .52 -.03 -.5 0 -.5 0 .5|0 .025 .8 .5 .8 .53 -.02 .53 -.03 .52 -.03 -.5 0 -.5 0 .5|0 .05 .8 .5 .8 .53 -.02 .53 -.03 .52 -.03 -.5 0 -.5 0 .5|-
cross casing flange-front-upper O|1.238 1.25 -.03 -.53 .82 -.53 .83 -.52 .83 .53 .8 .53 .8 -.5 -.03 -.5|1.225 1.25 -.03 -.53 .82 -.53 .83 -.52 .83 .53 .8 .53 .8 -.5 -.03 -.5|1.2 1.25 -.03 -.53 .82 -.53 .83 -.52 .83 .53 .8 .53 .8 -.5 -.03 -.5|-
cross casing flange-front-lower O|1.238 1.25 .8 .5 .8 .53 -.02 .53 -.03 .52 -.03 -.5 0 -.5 0 .5|1.225 1.25 .8 .5 .8 .53 -.02 .53 -.03 .52 -.03 -.5 0 -.5 0 .5|1.2 1.25 .8 .5 .8 .53 -.02 .53 -.03 .52 -.03 -.5 0 -.5 0 .5|-
facet casing lug-0-right O|-.5 -.494 .17 .8 .23 .8 .23 .83 .215 .85 .185 .85 .17 .83|-.5 -.48 .16 .8 .24 .8 .24 .83 .225 .85 .175 .85 .16 .83|-|-
facet casing lug-0-left O|.494 .5 .17 .8 .23 .8 .23 .83 .215 .85 .185 .85 .17 .83|.48 .5 .16 .8 .24 .8 .24 .83 .225 .85 .175 .85 .16 .83|-|-
facet casing lug-1-right O|-.5 -.494 1.02 .8 1.08 .8 1.08 .83 1.065 .85 1.035 .85 1.02 .83|-.5 -.48 1.01 .8 1.09 .8 1.09 .83 1.075 .85 1.025 .85 1.01 .83|-|-
facet casing lug-1-left O|.494 .5 1.02 .8 1.08 .8 1.08 .83 1.065 .85 1.035 .85 1.02 .83|.48 .5 1.01 .8 1.09 .8 1.09 .83 1.075 .85 1.025 .85 1.01 .83|-|-
facet casing flow-arrow C|-.51 -.5 .4 .37 .72 .37 .72 .32 .85 .4 .72 .48 .72 .43 .4 .43|-.52 -.5 .35 .36 .7 .36 .7 .29 .9 .4 .7 .51 .7 .44 .35 .44|-.53 -.5 .3 .34 .65 .34 .65 .25 .95 .4 .65 .55 .65 .46 .3 .46|-.56 -.53 .2 .3 .7 .3 .7 .15 1.05 .4 .7 .65 .7 .5 .2 .5
facet casing type-plate O@aluminium|-.502 -.5 .2 .6 .3 .6 .3 .66 .2 .66|-|-|-
facet casing dust-streak D|-.502 -.5 .05 .02 1.2 .02 1.2 .07 .9 .09 .5 .06 .05 .1|-|-|-
cross casing sealing-tape-0 O@sealing-tape|1.25 1.252 .811 -.42 .821 -.42 .821 -.1 .811 -.1|-|-|-
cross casing sealing-tape-1 O@sealing-tape|1.25 1.252 .808 .18 .818 .18 .818 .47 .808 .47|-|-|-
cross casing sealing-tape-2 O@sealing-tape|1.25 1.252 -.021 -.3 -.011 -.3 -.011 .05 -.021 .05|-|-|-
slab splitter-1 nose-front-1 L|0 .798 1.21 -.475 1.22 -.475 1.25 -.445 1.25 -.305 1.22 -.275 1.21 -.275|0 .798 1.2 -.475 1.21 -.475 1.25 -.435 1.25 -.315 1.21 -.275 1.2 -.275|-|-
slab splitter-1 nose-rear-1 L|0 .798 .04 -.475 .03 -.475 0 -.445 0 -.305 .03 -.275 .04 -.275|-|-|-
slab splitter-1 rail-top-1 H|.778 .798 .04 -.475 1.21 -.475 1.21 -.275 .04 -.275|-|-|-
slab splitter-1 rail-bottom-1 H|0 .02 .04 -.475 1.21 -.475 1.21 -.275 .04 -.275|-|-|-
slab splitter-1 pack-1 V@mineral-wool|.02 .778 .04 -.473 1.21 -.473 1.21 -.277 .04 -.277|0 .798 .03 -.475 0 -.445 0 -.305 .03 -.275 1.2 -.275 1.2 -.475|-|-
slab splitter-1 baffle-1 L|-|-|0 .798 .04 -.475 0 -.435 0 -.315 .04 -.275 1.21 -.275 1.25 -.315 1.25 -.435 1.21 -.475|0 .798 .05 -.475 0 -.425 0 -.325 .05 -.275 1.2 -.275 1.25 -.325 1.25 -.425 1.2 -.475
slab splitter-2 nose-front-2 L|0 .798 1.21 -.225 1.22 -.225 1.25 -.195 1.25 -.055 1.22 -.025 1.21 -.025|0 .798 1.2 -.225 1.21 -.225 1.25 -.185 1.25 -.065 1.21 -.025 1.2 -.025|-|-
slab splitter-2 nose-rear-2 L|0 .798 .04 -.225 .03 -.225 0 -.195 0 -.055 .03 -.025 .04 -.025|-|-|-
slab splitter-2 rail-top-2 H|.778 .798 .04 -.225 1.21 -.225 1.21 -.025 .04 -.025|-|-|-
slab splitter-2 rail-bottom-2 H|0 .02 .04 -.225 1.21 -.225 1.21 -.025 .04 -.025|-|-|-
slab splitter-2 pack-2 V@mineral-wool|.02 .778 .04 -.223 1.21 -.223 1.21 -.027 .04 -.027|0 .798 .03 -.225 0 -.195 0 -.055 .03 -.025 1.2 -.025 1.2 -.225|-|-
slab splitter-2 baffle-2 L|-|-|0 .798 .04 -.225 0 -.185 0 -.065 .04 -.025 1.21 -.025 1.25 -.065 1.25 -.185 1.21 -.225|0 .798 .05 -.225 0 -.175 0 -.075 .05 -.025 1.2 -.025 1.25 -.075 1.25 -.175 1.2 -.225
slab splitter-3 nose-front-3 L|0 .798 1.21 .025 1.22 .025 1.25 .055 1.25 .195 1.22 .225 1.21 .225|0 .798 1.2 .025 1.21 .025 1.25 .065 1.25 .185 1.21 .225 1.2 .225|-|-
slab splitter-3 nose-rear-3 L|0 .798 .04 .025 .03 .025 0 .055 0 .195 .03 .225 .04 .225|-|-|-
slab splitter-3 rail-top-3 H|.778 .798 .04 .025 1.21 .025 1.21 .225 .04 .225|-|-|-
slab splitter-3 rail-bottom-3 H|0 .02 .04 .025 1.21 .025 1.21 .225 .04 .225|-|-|-
slab splitter-3 pack-3 V@mineral-wool|.02 .778 .04 .027 1.21 .027 1.21 .223 .04 .223|0 .798 .03 .025 0 .055 0 .195 .03 .225 1.2 .225 1.2 .025|-|-
slab splitter-3 baffle-3 L|-|-|0 .798 .04 .025 0 .065 0 .185 .04 .225 1.21 .225 1.25 .185 1.25 .065 1.21 .025|0 .798 .05 .025 0 .075 0 .175 .05 .225 1.2 .225 1.25 .175 1.25 .075 1.2 .025
slab splitter-4 nose-front-4 L|0 .798 1.21 .275 1.22 .275 1.25 .305 1.25 .445 1.22 .475 1.21 .475|0 .798 1.2 .275 1.21 .275 1.25 .315 1.25 .435 1.21 .475 1.2 .475|-|-
slab splitter-4 nose-rear-4 L|0 .798 .04 .275 .03 .275 0 .305 0 .445 .03 .475 .04 .475|-|-|-
slab splitter-4 rail-top-4 H|.778 .798 .04 .275 1.21 .275 1.21 .475 .04 .475|-|-|-
slab splitter-4 rail-bottom-4 H|0 .02 .04 .275 1.21 .275 1.21 .475 .04 .475|-|-|-
slab splitter-4 pack-4 V@mineral-wool|.02 .778 .04 .277 1.21 .277 1.21 .473 .04 .473|0 .798 .03 .275 0 .305 0 .445 .03 .475 1.2 .475 1.2 .275|-|-
slab splitter-4 baffle-4 L|-|-|0 .798 .04 .275 0 .315 0 .435 .04 .475 1.21 .475 1.25 .435 1.25 .315 1.21 .275|0 .798 .05 .275 0 .325 0 .425 .05 .475 1.2 .475 1.25 .425 1.25 .325 1.2 .275
facet splitter-1 perforated-face O@perforated-steel|-.477 -.475 .04 .02 1.21 .02 1.21 .778 .04 .778|-|-|-
facet splitter-1 fleece-tear C@mineral-wool|-.479 -.477 .86 .3 1 .26 1.13 .34 1.08 .47 1.12 .6 .97 .57 .88 .52|-.485 -.475 .86 .3 1 .26 1.13 .34 1.08 .47 1.12 .6 .97 .57 .88 .52|-.49 -.475 .82 .28 1 .22 1.15 .34 1.1 .5 1.15 .62 .95 .6 .82 .5|-
""")
s.finish(
    ["A used splitter silencer rests on two bearers: four chamfered baffle noses with five slits of daylight inside a holo flange frame, a cyan flow arrow on the plain side panel.",
     "Ein gebrauchter Kulissenschalldämpfer liegt auf zwei Lagerhölzern: vier gefaste Kulissennasen mit fünf Lichtschlitzen in einem Holo-Flanschrahmen, ein zyanblauer Strömungspfeil auf dem glatten Seitenblech.",
     "A casing of 1.25 m length, 1.0 m width and 0.8 m height with 30 mm flange frames at both ends and four lugs on top; four splitters of 200 mm with slits of 50 mm between them and 25 mm at the walls.",
     "Ein Gehäuse von 1,25 m Länge, 1,0 m Breite und 0,8 m Höhe mit 30-mm-Flanschrahmen an beiden Enden und vier Ösen oben; vier Kulissen von 200 mm mit Schlitzen von 50 mm dazwischen und 25 mm an den Wänden.",],
    [["The casing is four thin panels in three navy steps, so the slits stay open paper; each flange frame is two holo angles with chamfered corner pieces; every splitter has two faceted noses, two rails and a visor pack; the painted flow arrow is the cyan light, the torn fleece a cyan wound on the perforated holo face of the first splitter, type plate and tape remnants holo, the dust streak a deep plate along the lower side.",
      "Das Gehäuse besteht aus vier dünnen Blechen in drei Marinestufen, so bleiben die Schlitze offenes Papier; jeder Flanschrahmen ist aus zwei Holo-Winkeln mit gefasten Eckstücken; jede Kulisse hat zwei facettierte Nasen, zwei Riegel und eine Visier-Packung; der aufgemalte Strömungspfeil ist das zyanblaue Licht, das gerissene Vlies eine zyanblaue Wunde auf der gelochten Holo-Fläche der ersten Kulisse, Typenschild und Dichtbandreste Holo, der Staubstreifen eine tiefe Platte entlang der unteren Seite.",
      "Perforation, fleece on the hidden faces, dust on the top, lug holes, flange bolt holes.",
      "Lochung, Vlies auf den verdeckten Flächen, Staub auf dem Deckel, Ösenlöcher, Flanschbohrungen."],
     ["Panels 20 mm, flanges 25 mm deep, lugs 80 mm; each splitter is one visor body with its rear nose and a paler front nose; the tear stands 10 mm proud.",
      "Bleche 20 mm, Flansche 25 mm tief, Ösen 80 mm; jede Kulisse ist ein Visierkörper mit ihrer hinteren Nase und einer helleren vorderen Nase; der Riss steht 10 mm vor.",
      "Type plate, tape remnants, dust streak, rails, perforated face.",
      "Typenschild, Dichtbandreste, Staubstreifen, Riegel, gelochte Fläche."],
     ["The casing is two angle shells (side with top lit, bottom with far side deep); flanges 50 mm deep; each splitter one octagonal baffle, the arrow 300 mm high and 30 mm proud, the tear a 15 mm plate.",
      "Das Gehäuse besteht aus zwei Winkelschalen (Seite mit Deckel hell, Boden mit Rückseite tief); Flansche 50 mm tief; jede Kulisse ein achteckiger Körper, der Pfeil 300 mm hoch und 30 mm vorstehend, der Riss eine Platte von 15 mm.",
      "Lugs, separate noses, the two slits at the walls.",
      "Ösen, einzelne Nasen, die zwei Schlitze an den Wänden."],
     ["Two angle shells widened to the flange size, four baffles and the flow arrow as a cyan chevron of 500 mm; bearers 125 mm.",
      "Zwei Winkelschalen, auf das Flanschmass verbreitert, vier Kulissen und der Strömungspfeil als zyanblauer Winkel von 500 mm; Lagerhölzer 125 mm.",
      "Flange frames, tear, every fitting.",
      "Flanschrahmen, Riss, alle Beschläge."]])
fine_lines(s, {100: 0.12, 200: 0.08, 500: 0.04}, {500: 0.08})
paint_order(s)
