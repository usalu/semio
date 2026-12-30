"""♨️ A plate heat exchanger rests on two bearers: a navy portal of frame plate, bar and column, the bright plate pack hanging in it as the cyan light, the hot port in magenta.

See ../styles-brief.md and ../style-notes-futuristic.md.
"""
import sys
from pathlib import Path
K = next(p for p in Path(__file__).resolve().parents if (p / "slot.py").is_file())
sys.path.insert(0, str(K.parents[2] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️futuristic"))
from plant_studio import Plant
from fine_lines import fine_lines
from paint_order import paint_order

s = Plant("used-gasketed-plate-exchanger", "painted-steel", "stainless-plates", "🧱️components")
s.cut("""
sail bearer-rear bearer-rear D@spruce-weathered|-.24 .24 0 .01 .01 0 .09 0 .1 .01 .1 .1 0 .1|-.24 .24 0 .02 .02 0 .08 0 .1 .02 .1 .1 0 .1|-.24 .24 0 0 .1 0 .1 .1 0 .1|-.24 .24 0 0 .125 0 .125 .1 0 .1
sail bearer-front bearer-front D@spruce-weathered|-.24 .24 .8 .01 .81 0 .89 0 .9 .01 .9 .1 .8 .1|-.24 .24 .8 .02 .82 0 .88 0 .9 .02 .9 .1 .8 .1|-.24 .24 .8 0 .9 0 .9 .1 .8 .1|-.24 .24 .775 0 .9 0 .9 .1 .775 .1
sail frame column H|-.03 .03 0 .112 .04 .112 .04 1.1 .01 1.1 0 1.09|-.03 .03 0 .1 .04 .1 .04 1.1 .02 1.1 0 1.08|-.03 .03 0 .1 .05 .1 .05 1.1 .04 1.1 0 1.06|-
sail frame column-foot L|-.08 .08 0 .1 .1 .1 .1 .112 0 .112|-|-|-
sail frame carrying-bar L|-.02 .02 .04 1.04 .842 1.04 .842 1.1 .5 1.1 .485 1.085 .44 1.085 .425 1.1 .04 1.1|-.02 .02 .04 1.04 .842 1.04 .842 1.1 .5 1.1 .48 1.08 .44 1.08 .42 1.1 .04 1.1|-.025 .025 .05 1.04 .842 1.04 .842 1.1 .05 1.1|-
sail frame guide-bar D|-.015 .015 .04 .13 .842 .13 .842 .17 .04 .17|-.02 .02 .04 .13 .842 .13 .842 .17 .04 .17|-|-
sail frame gantry H|-|-|-|-.0625 .0625 0 .1 .125 .1 .125 .975 .797 .975 .797 1.1 .1 1.1 0 1
sail frame frame-foot-l L|.16 .24 .792 .1 .842 .1 .842 .112 .792 .112|-|-|-
sail frame frame-foot-r L|-.24 -.16 .792 .1 .842 .1 .842 .112 .792 .112|-|-|-
cross frame tie-bolt-l1 O@zinc-plated-steel|.09 .842 .212 .215 .212 .225 .205 .232 .195 .232 .188 .225 .188 .215 .195 .208 .205 .208|.09 .89 .215 .2138 .215 .2262 .2062 .235 .1938 .235 .185 .2262 .185 .2138 .1938 .205 .2062 .205|-|-
cross frame tie-bolt-l2 O@zinc-plated-steel|.09 .842 .512 .215 .512 .225 .505 .232 .495 .232 .488 .225 .488 .215 .495 .208 .505 .208|.09 .89 .515 .2138 .515 .2262 .5062 .235 .4938 .235 .485 .2262 .485 .2138 .4938 .205 .5062 .205|.09 .9 .525 .2046 .525 .2254 .5104 .24 .4896 .24 .475 .2254 .475 .2046 .4896 .19 .5104 .19|-
cross frame tie-bolt-l3 O@zinc-plated-steel|.09 .842 .812 .215 .812 .225 .805 .232 .795 .232 .788 .225 .788 .215 .795 .208 .805 .208|.09 .89 .815 .2138 .815 .2262 .8062 .235 .7938 .235 .785 .2262 .785 .2138 .7938 .205 .8062 .205|-|-
cross frame tie-bolt-r1 O@zinc-plated-steel|.09 .842 .212 -.225 .212 -.215 .205 -.208 .195 -.208 .188 -.215 .188 -.225 .195 -.232 .205 -.232|.09 .89 .215 -.2262 .215 -.2138 .2062 -.205 .1938 -.205 .185 -.2138 .185 -.2262 .1938 -.235 .2062 -.235|-|-
cross frame tie-bolt-r2 O@zinc-plated-steel|.09 .842 .512 -.225 .512 -.215 .505 -.208 .495 -.208 .488 -.215 .488 -.225 .495 -.232 .505 -.232|.09 .89 .515 -.2262 .515 -.2138 .5062 -.205 .4938 -.205 .485 -.2138 .485 -.2262 .4938 -.235 .5062 -.235|.09 .9 .525 -.2254 .525 -.2046 .5104 -.19 .4896 -.19 .475 -.2046 .475 -.2254 .4896 -.24 .5104 -.24|-
cross frame tie-bolt-r3 O@zinc-plated-steel|.09 .842 .812 -.225 .812 -.215 .805 -.208 .795 -.208 .788 -.215 .788 -.225 .795 -.232 .805 -.232|.09 .89 .815 -.2262 .815 -.2138 .8062 -.205 .7938 -.205 .785 -.2138 .785 -.2262 .7938 -.235 .8062 -.235|-|-
cross frame tie-head-l1 C@zinc-plated-steel|.872 .887 .22 .2117 .22 .2283 .2083 .24 .1917 .24 .18 .2283 .18 .2117 .1917 .2 .2083 .2|-|-|-
cross frame tie-head-l2 C@zinc-plated-steel|.872 .887 .52 .2117 .52 .2283 .5083 .24 .4917 .24 .48 .2283 .48 .2117 .4917 .2 .5083 .2|-|-|-
cross frame tie-head-l3 C@zinc-plated-steel|.872 .887 .82 .2117 .82 .2283 .8083 .24 .7917 .24 .78 .2283 .78 .2117 .7917 .2 .8083 .2|-|-|-
cross frame tie-head-r1 C@zinc-plated-steel|.872 .887 .22 -.2283 .22 -.2117 .2083 -.2 .1917 -.2 .18 -.2117 .18 -.2283 .1917 -.24 .2083 -.24|-|-|-
cross frame tie-head-r2 C@zinc-plated-steel|.872 .887 .52 -.2283 .52 -.2117 .5083 -.2 .4917 -.2 .48 -.2117 .48 -.2283 .4917 -.24 .5083 -.24|-|-|-
cross frame tie-head-r3 C@zinc-plated-steel|.872 .887 .82 -.2283 .82 -.2117 .8083 -.2 .7917 -.2 .78 -.2117 .78 -.2283 .7917 -.24 .8083 -.24|-|-|-
cross pressure-plate tie-nut-l1 C@zinc-plated-steel|-.022 0 .22 .2117 .22 .2283 .2083 .24 .1917 .24 .18 .2283 .18 .2117 .1917 .2 .2083 .2|-|-|-
cross pressure-plate tie-nut-l2 C@zinc-plated-steel|-.022 0 .52 .2117 .52 .2283 .5083 .24 .4917 .24 .48 .2283 .48 .2117 .4917 .2 .5083 .2|-|-|-
cross pressure-plate tie-nut-l3 C@zinc-plated-steel|-.022 0 .82 .2117 .82 .2283 .8083 .24 .7917 .24 .78 .2283 .78 .2117 .7917 .2 .8083 .2|-|-|-
cross pressure-plate tie-nut-r1 C@zinc-plated-steel|-.022 0 .22 -.2283 .22 -.2117 .2083 -.2 .1917 -.2 .18 -.2117 .18 -.2283 .1917 -.24 .2083 -.24|-|-|-
cross pressure-plate tie-nut-r2 C@zinc-plated-steel|-.022 0 .52 -.2283 .52 -.2117 .5083 -.2 .4917 -.2 .48 -.2117 .48 -.2283 .4917 -.24 .5083 -.24|-|-|-
cross pressure-plate tie-nut-r3 C@zinc-plated-steel|-.022 0 .82 -.2283 .82 -.2117 .8083 -.2 .7917 -.2 .78 -.2117 .78 -.2283 .7917 -.24 .8083 -.24|-|-|-
cross pressure-plate pressure-plate H|0 .025 .07 -.21 .07 .21 .1 .24 .91 .24 .94 .21 .94 -.21 .91 -.24 .1 -.24|-.015 .025 .07 -.2 .07 .2 .11 .24 .9 .24 .94 .2 .94 -.2 .9 -.24 .11 -.24|-.025 .025 .07 -.2 .07 .2 .11 .24 .9 .24 .94 .2 .94 -.2 .9 -.24 .11 -.24|-.075 .025 .07 -.24 .07 .24 .775 .24 .875 .14 .875 -.14 .775 -.24
cross pack-rear pack-rear O|0 .039 .07 -.16 .07 .16 .11 .2 .9 .2 .94 .16 .94 -.16 .9 -.2 .11 -.2|0 .039 .07 -.15 .07 .15 .12 .2 .89 .2 .94 .15 .94 -.15 .89 -.2 .12 -.2|0 .039 .07 -.14 .07 .14 .13 .2 .88 .2 .94 .14 .94 -.14 .88 -.2 .13 -.2|-
cross pack-rear pack-light C|-|-|-|0 .075 .07 -.24 .07 .24 .875 .24 .875 -.24
cross pack-mid pack-mid C|0 .039 .07 -.16 .07 .16 .11 .2 .9 .2 .94 .16 .94 -.16 .9 -.2 .11 -.2|0 .039 .07 -.15 .07 .15 .12 .2 .89 .2 .94 .15 .94 -.15 .89 -.2 .12 -.2|0 .039 .07 -.14 .07 .14 .13 .2 .88 .2 .94 .14 .94 -.14 .88 -.2 .13 -.2|-
cross pack-front pack-front O|0 .042 .07 -.16 .07 .16 .11 .2 .9 .2 .94 .16 .94 -.16 .9 -.2 .11 -.2|0 .042 .07 -.15 .07 .15 .12 .2 .89 .2 .94 .15 .94 -.15 .89 -.2 .12 -.2|0 .042 .07 -.14 .07 .14 .13 .2 .88 .2 .94 .14 .94 -.14 .88 -.2 .13 -.2|-
cross pack-rear hanger-rear L@stainless-plates|0 .039 .94 -.045 .94 .045 .975 .045 .975 -.045|-|-|-
cross pack-mid hanger-mid L@stainless-plates|0 .039 .94 -.045 .94 .045 .975 .045 .975 -.045|-|-|-
cross pack-front hanger-front L@stainless-plates|0 .042 .94 -.045 .94 .045 .975 .045 .975 -.045|-|-|-
cross frame frame-plate H|.842 .872 0 -.24 0 .24 .55 .24 .565 .225 .62 .225 .635 .24 .97 .24 1 .21 1 -.21 .97 -.24|.842 .872 0 -.24 0 .24 .55 .24 .57 .22 .62 .22 .64 .24 .96 .24 1 .2 1 -.2 .96 -.24|.842 .872 0 -.24 0 .24 .96 .24 1 .2 1 -.2 .96 -.24|.797 .872 0 -.24 0 .24 .9 .24 1 .14 1 -.14 .9 -.24
cross frame blank-primary-in M@primed-steel|.872 .9 .9525 .0967 .9525 .1733 .8983 .2275 .8217 .2275 .7675 .1733 .7675 .0967 .8217 .0425 .8983 .0425|.872 .9 .9525 .0967 .9525 .1733 .8983 .2275 .8217 .2275 .7675 .1733 .7675 .0967 .8217 .0425 .8983 .0425|.872 .9 .935 .1039 .935 .1661 .8911 .21 .8289 .21 .785 .1661 .785 .1039 .8289 .06 .8911 .06|.872 .9 .7975 0 .7975 .2 .9225 .2 .9225 0
cross frame blank-primary-out L@primed-steel|.872 .9 .2325 .0967 .2325 .1733 .1783 .2275 .1017 .2275 .0475 .1733 .0475 .0967 .1017 .0425 .1783 .0425|.872 .9 .2325 .0967 .2325 .1733 .1783 .2275 .1017 .2275 .0475 .1733 .0475 .0967 .1017 .0425 .1783 .0425|.872 .9 .215 .1039 .215 .1661 .1711 .21 .1089 .21 .065 .1661 .065 .1039 .1089 .06 .1711 .06|-
cross frame blank-secondary-in L@primed-steel|.872 .9 .2325 -.1733 .2325 -.0967 .1783 -.0425 .1017 -.0425 .0475 -.0967 .0475 -.1733 .1017 -.2275 .1783 -.2275|.872 .9 .2325 -.1733 .2325 -.0967 .1783 -.0425 .1017 -.0425 .0475 -.0967 .0475 -.1733 .1017 -.2275 .1783 -.2275|.872 .9 .215 -.1661 .215 -.1039 .1711 -.06 .1089 -.06 .065 -.1039 .065 -.1661 .1089 -.21 .1711 -.21|-
cross frame blank-secondary-out L@primed-steel|.872 .9 .9525 -.1733 .9525 -.0967 .8983 -.0425 .8217 -.0425 .7675 -.0967 .7675 -.1733 .8217 -.2275 .8983 -.2275|.872 .9 .9525 -.1733 .9525 -.0967 .8983 -.0425 .8217 -.0425 .7675 -.0967 .7675 -.1733 .8217 -.2275 .8983 -.2275|.872 .9 .935 -.1661 .935 -.1039 .8911 -.06 .8289 -.06 .785 -.1039 .785 -.1661 .8289 -.21 .8911 -.21|-
cross frame lime-primary O@painted-steel|.872 .876 0 .12 0 .15 .03 .16 .0475 .16 .0475 .11 .03 .11|.872 .884 0 .09 0 .18 .0475 .18 .0475 .09|.872 .89 0 -.24 0 .24 .06 .24 .06 -.24|.872 .9 0 -.24 0 .24 .075 .24 .075 -.24
cross frame lime-secondary O@painted-steel|.872 .876 0 -.15 0 -.12 .03 -.11 .0475 -.11 .0475 -.16 .03 -.16|-|-|-
cross frame type-plate C@zinc-plated-steel|.872 .874 .44 -.07 .44 .07 .52 .07 .52 -.07|-|-|-
""")
s.finish(
    ["A used plate heat exchanger rests on two bearers: a navy portal of frame plate, carrying bar and column in which the short bright plate pack hangs as the cyan light.",
     "Ein gebrauchter Plattenwärmeübertrager ruht auf zwei Kanthölzern: ein marineblaues Portal aus Gestellplatte, Tragstange und Stütze, in dem das kurze blanke Plattenpaket als Zyanlicht hängt.",
     "The tall flat frame plate with four octagonal blanks at the front, the pack only a hand deep behind it, then a long empty cage of six rods back to the thin column; the hot inlet is magenta.",
     "Die hohe flache Gestellplatte mit vier achteckigen Blindflanschen vorn, das Paket nur eine Hand tief dahinter, dann ein langer leerer Käfig aus sechs Stangen bis zur dünnen Stütze; der heisse Vorlauf ist magenta."],
    [["Forty plates as three bundles with 45° corners, the middle one lit; round blanks, rods, heads and nuts as octagons; chipped paint as a nick in the bar and in the plate edge, lime runs as holo wedges under the lower ports, type plate as a cyan label.",
      "Vierzig Platten als drei Bündel mit 45°-Ecken, das mittlere leuchtet; runde Blindflansche, Stangen, Köpfe und Muttern als Achtecke; abgeplatzter Lack als Kerbe in Stange und Plattenkante, Kalkläufe als Holo-Keile unter den unteren Anschlüssen, Typenschild als Zyanetikett.",
      "Flange bolts, herringbone pressing, gasket rims, chalk number, rust runs under the upper ports.",
      "Flanschschrauben, Fischgrätprägung, Dichtungsränder, Kreidenummer, Rostläufe unter den oberen Anschlüssen."],
     ["Rods widened to 30 mm and run through to the front as their own heads; pressure plate 40 mm, guide bar 40 mm square; one lime plate under the primary return; larger chamfers on plates and bundles.",
      "Stangen auf 30 mm verbreitert und als eigene Köpfe bis vorn durchgeführt; Druckplatte 40 mm, Führungsstange 40 mm im Quadrat; eine Kalkplatte unter dem Primärrücklauf; grössere Fasen an Platten und Bündeln.",
      "Feet, nuts, hangers, type plate, second lime run.",
      "Füsse, Muttern, Aufhängungen, Typenschild, zweiter Kalklauf."],
     ["One rod of 50 mm per side at half height stands for the cage; column and pressure plate 50 mm; blanks drawn 150 mm across; the lime as one band along the foot of the frame plate.",
      "Eine Stange von 50 mm je Seite auf halber Höhe steht für den Käfig; Stütze und Druckplatte 50 mm; Blindflansche mit 150 mm gezeichnet; der Kalk als ein Band am Fuss der Gestellplatte.",
      "Guide bar, four of six rods, paint chips.",
      "Führungsstange, vier der sechs Stangen, Lackabplatzer."],
     ["Column and bar as one gantry 125 mm strong; the pack as one full-width cyan band of 75 mm between pressure plate and frame plate; the hot inlet as a magenta block, the lime band 75 mm high; bearers 125 mm.",
      "Stütze und Stange als ein Portal von 125 mm; das Paket als ein vollbreites Zyanband von 75 mm zwischen Druck- und Gestellplatte; der heisse Vorlauf als Magentablock, das Kalkband 75 mm hoch; Kanthölzer 125 mm.",
      "Rods, three of four ports, bundle division.",
      "Stangen, drei der vier Anschlüsse, Bündelteilung."]])
fine_lines(s, {100: 0.12, 200: 0.08, 500: 0.04}, {500: 0.08})
paint_order(s)
