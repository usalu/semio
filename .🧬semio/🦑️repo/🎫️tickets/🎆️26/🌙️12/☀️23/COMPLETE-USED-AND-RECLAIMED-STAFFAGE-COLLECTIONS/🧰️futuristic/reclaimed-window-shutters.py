"""🪟 A pair of louvred pine shutters lies stacked on two bearers: navy frames with deep blades in two fields per leaf, the pintle eyes of the strap hinges as cyan nodes at opposite edges, one fresh blade in cyan, one blade gone, the pair mark in magenta.

See ../styles-brief.md and ../style-notes-futuristic.md.
"""
import sys
from pathlib import Path
K = next(p for p in Path(__file__).resolve().parents if (p / "slot.py").is_file())
sys.path.insert(0, str(K.parents[2] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️futuristic"))
from plant_studio import Plant
from fine_lines import fine_lines
from paint_order import paint_order

s = Plant("reclaimed-window-shutters", "pine-painted", "wrought-iron", "🧱️components")
s.cut("""
cross stack bearer-foot D@softwood|.25 .31 0 -.35 0 .35 .05 .35 .06 .34 .06 -.34 .05 -.35|.25 .31 0 -.35 0 .35 .04 .35 .06 .33 .06 -.33 .04 -.35|.25 .31 0 -.35 0 .35 .03 .35 .06 .32 .06 -.32 .03 -.35|.22 .34 0 -.35 0 .35 .02 .35 .06 .30 .06 -.30 .02 -.35
cross stack bearer-head D@softwood|1.19 1.25 0 -.35 0 .35 .05 .35 .06 .34 .06 -.34 .05 -.35|1.19 1.25 0 -.35 0 .35 .04 .35 .06 .33 .06 -.33 .04 -.35|1.19 1.25 0 -.35 0 .35 .03 .35 .06 .32 .06 -.32 .03 -.35|1.16 1.28 0 -.35 0 .35 .02 .35 .06 .30 .06 -.30 .02 -.35
cross spacers spacer-foot L@softwood|.256 .304 0 -.3 0 .3 .024 .3 .024 -.3|.256 .304 0 -.3 0 .3 .024 .3 .024 -.3|.25 .31 0 -.3 0 .3 .024 .3 .024 -.3|-
cross spacers spacer-head L@softwood|1.196 1.244 0 -.3 0 .3 .024 .3 .024 -.3|1.196 1.244 0 -.3 0 .3 .024 .3 .024 -.3|1.19 1.25 0 -.3 0 .3 .024 .3 .024 -.3|-
slab leaf-left stile-hinge-left H|-.031 .005 0 -.265 .01 -.275 1.49 -.275 1.5 -.265 1.5 -.205 0 -.205|-|-|-
slab leaf-left stile-meet-left H|-.031 .005 0 .205 1.5 .205 1.5 .265 1.49 .275 .045 .275 0 .24|-.031 .005 0 .205 1.5 .205 1.5 .275 .07 .275 0 .225|-.031 .005 0 .175 1.5 .175 1.5 .275 0 .275|-
slab leaf-left rail-foot-left L|-.031 .005 0 -.205 .10 -.205 .11 -.195 .11 .195 .10 .205 0 .205|-|-|-
slab leaf-left rail-mid-left L|-.031 .005 .725 -.195 .735 -.205 .795 -.205 .805 -.195 .805 .195 .795 .205 .735 .205 .725 .195|-|-|-
slab leaf-left rail-top-left L|-.031 .005 1.42 -.195 1.43 -.205 1.5 -.205 1.5 .205 1.43 .205 1.42 .195|-|-|-
slab leaf-left comb-left L|-|-.031 .005 0 -.275 1.5 -.275 1.5 .205 1.42 .205 1.42 -.205 .805 -.205 .805 .205 .725 .205 .725 -.205 .11 -.205 .11 .205 0 .205|-.031 .005 0 -.275 1.5 -.275 1.5 .175 1.38 .175 1.38 -.175 .82 -.175 .82 .175 .70 .175 .70 -.175 .13 -.175 .13 .175 0 .175|-
slab leaf-left slab-left H|-|-|-|-.031 .017 0 .275 0 -.20 .15 -.20 .15 -.275 1.35 -.275 1.35 -.20 1.5 -.20 1.5 .275
slab leaf-right stile-hinge-right H|-.031 .005 0 .205 1.5 .205 1.5 .265 1.49 .275 .01 .275 0 .265|-|-|-
slab leaf-right stile-meet-right H|-.031 .005 0 -.265 .01 -.275 1.49 -.275 1.5 -.265 1.5 -.205 0 -.205|-.031 .005 0 -.255 .02 -.275 1.48 -.275 1.5 -.255 1.5 -.205 0 -.205|-.031 .005 0 -.275 1.5 -.275 1.5 -.175 0 -.175|-
slab leaf-right rail-foot-right L|-.031 .005 0 -.205 .10 -.205 .11 -.195 .11 .195 .10 .205 0 .205|-|-|-
slab leaf-right rail-mid-right L|-.031 .005 .725 -.195 .735 -.205 .795 -.205 .805 -.195 .805 .195 .795 .205 .735 .205 .725 .195|-|-|-
slab leaf-right rail-top-right L|-.031 .005 1.42 -.195 1.43 -.205 1.5 -.205 1.5 .205 1.43 .205 1.42 .195|-|-|-
slab leaf-right comb-right L|-|-.031 .005 0 .275 0 -.205 .11 -.205 .11 .205 .725 .205 .725 -.205 .805 -.205 .805 .205 1.42 .205 1.42 -.205 1.5 -.205 1.5 .275|-.031 .005 0 .275 0 -.175 .13 -.175 .13 .175 .70 .175 .70 -.175 .82 -.175 .82 .175 1.38 .175 1.38 -.175 1.5 -.175 1.5 .275|-
slab leaf-right slab-right L|-|-|-|-.043 .005 0 -.275 1.5 -.275 1.5 .20 1.35 .20 1.35 .275 .15 .275 .15 .20 0 .20
facet louvres-left blade-left-a1-50 D|-.205 .205 .1584 -.029 .1784 -.029 .1384 .003 .1184 .003|-|-|-
facet louvres-left blade-left-a2-50 D|-.205 .205 .2353 -.029 .2553 -.029 .2153 .003 .1953 .003|-|-|-
facet louvres-left blade-left-a3-50 D|-.205 .205 .3122 -.029 .3322 -.029 .2922 .003 .2722 .003|-|-|-
facet louvres-left blade-left-a4-50 D|-.205 .205 .3891 -.029 .4091 -.029 .3691 .003 .3491 .003|-|-|-
facet louvres-left blade-left-a5-50 D|-.205 .205 .4659 -.029 .4859 -.029 .4459 .003 .4259 .003|-|-|-
facet louvres-left blade-left-a6-50 D|-.205 .205 .5428 -.029 .5628 -.029 .5228 .003 .5028 .003|-|-|-
facet louvres-left blade-left-a7-50 D|-.205 .205 .6197 -.029 .6397 -.029 .5997 .003 .5797 .003|-|-|-
facet louvres-left blade-left-a8-50 D|-.205 .205 .6966 -.029 .7166 -.029 .6766 .003 .6566 .003|-|-|-
facet louvres-left blade-left-b1-50 D|-.205 .205 .8534 -.029 .8734 -.029 .8334 .003 .8134 .003|-|-|-
facet louvres-left blade-left-b2-50 D|-.205 .205 .9303 -.029 .9503 -.029 .9103 .003 .8903 .003|-|-|-
facet louvres-left blade-left-b3-50 C@pine-bare|-.205 .205 1.0072 -.029 1.0272 -.029 .9872 .003 .9672 .003|-|-|-
facet louvres-left blade-left-b4-50 D|-.205 .205 1.0841 -.029 1.1041 -.029 1.0641 .003 1.0441 .003|-|-|-
facet louvres-left blade-left-b5-50 D|-.205 .205 1.1609 -.029 1.1809 -.029 1.1409 .003 1.1209 .003|-|-|-
facet louvres-left blade-left-b6-50 D|-.205 .205 1.2378 -.029 1.2578 -.029 1.2178 .003 1.1978 .003|-|-|-
facet louvres-left blade-left-b7-50 D|-.205 .205 1.3147 -.029 1.3347 -.029 1.2947 .003 1.2747 .003|-|-|-
facet louvres-left blade-left-b8-50 D|-.205 .205 1.3916 -.029 1.4116 -.029 1.3716 .003 1.3516 .003|-|-|-
facet louvres-right blade-right-a1-50 D|-.205 .205 .1584 -.029 .1784 -.029 .1384 .003 .1184 .003|-|-|-
facet louvres-right blade-right-a2-50 D|-.205 .205 .2353 -.029 .2553 -.029 .2153 .003 .1953 .003|-|-|-
facet louvres-right blade-right-a3-50 D|-.205 .205 .3122 -.029 .3322 -.029 .2922 .003 .2722 .003|-|-|-
facet louvres-right blade-right-a4-50 D|-.205 .205 .3891 -.029 .4091 -.029 .3691 .003 .3491 .003|-|-|-
facet louvres-right blade-right-a5-50 D|-.205 .205 .4659 -.029 .4859 -.029 .4459 .003 .4259 .003|-|-|-
facet louvres-right blade-right-a7-50 D|-.205 .205 .6197 -.029 .6397 -.029 .5997 .003 .5797 .003|-|-|-
facet louvres-right blade-right-a8-50 D|-.205 .205 .6966 -.029 .7166 -.029 .6766 .003 .6566 .003|-|-|-
facet louvres-right blade-right-b1-50 D|-.205 .205 .8534 -.029 .8734 -.029 .8334 .003 .8134 .003|-|-|-
facet louvres-right blade-right-b2-50 D|-.205 .205 .9303 -.029 .9503 -.029 .9103 .003 .8903 .003|-|-|-
facet louvres-right blade-right-b3-50 D|-.205 .205 1.0072 -.029 1.0272 -.029 .9872 .003 .9672 .003|-|-|-
facet louvres-right blade-right-b4-50 D|-.205 .205 1.0841 -.029 1.1041 -.029 1.0641 .003 1.0441 .003|-|-|-
facet louvres-right blade-right-b5-50 D|-.205 .205 1.1609 -.029 1.1809 -.029 1.1409 .003 1.1209 .003|-|-|-
facet louvres-right blade-right-b6-50 D|-.205 .205 1.2378 -.029 1.2578 -.029 1.2178 .003 1.1978 .003|-|-|-
facet louvres-right blade-right-b7-50 D|-.205 .205 1.3147 -.029 1.3347 -.029 1.2947 .003 1.2747 .003|-|-|-
facet louvres-right blade-right-b8-50 D|-.205 .205 1.3916 -.029 1.4116 -.029 1.3716 .003 1.3516 .003|-|-|-
facet louvres-left blade-left-a1-100 D|-|-.205 .205 .1815 -.029 .2215 -.029 .1615 .003 .1215 .003|-|-
facet louvres-left blade-left-a2-100 D|-|-.205 .205 .3045 -.029 .3445 -.029 .2845 .003 .2445 .003|-|-
facet louvres-left blade-left-a3-100 D|-|-.205 .205 .4275 -.029 .4675 -.029 .4075 .003 .3675 .003|-|-
facet louvres-left blade-left-a4-100 D|-|-.205 .205 .5505 -.029 .5905 -.029 .5305 .003 .4905 .003|-|-
facet louvres-left blade-left-a5-100 D|-|-.205 .205 .6735 -.029 .7135 -.029 .6535 .003 .6135 .003|-|-
facet louvres-left blade-left-b1-100 D|-|-.205 .205 .8765 -.029 .9165 -.029 .8565 .003 .8165 .003|-|-
facet louvres-left blade-left-b2-100 C@pine-bare|-|-.205 .205 .9995 -.029 1.0395 -.029 .9795 .003 .9395 .003|-|-
facet louvres-left blade-left-b3-100 D|-|-.205 .205 1.1225 -.029 1.1625 -.029 1.1025 .003 1.0625 .003|-|-
facet louvres-left blade-left-b4-100 D|-|-.205 .205 1.2455 -.029 1.2855 -.029 1.2255 .003 1.1855 .003|-|-
facet louvres-left blade-left-b5-100 D|-|-.205 .205 1.3685 -.029 1.4085 -.029 1.3485 .003 1.3085 .003|-|-
facet louvres-right blade-right-a1-100 D|-|-.205 .205 .1815 -.029 .2215 -.029 .1615 .003 .1215 .003|-|-
facet louvres-right blade-right-a2-100 D|-|-.205 .205 .3045 -.029 .3445 -.029 .2845 .003 .2445 .003|-|-
facet louvres-right blade-right-a3-100 D|-|-.205 .205 .4275 -.029 .4675 -.029 .4075 .003 .3675 .003|-|-
facet louvres-right blade-right-a5-100 D|-|-.205 .205 .6735 -.029 .7135 -.029 .6535 .003 .6135 .003|-|-
facet louvres-right blade-right-b1-100 D|-|-.205 .205 .8765 -.029 .9165 -.029 .8565 .003 .8165 .003|-|-
facet louvres-right blade-right-b2-100 D|-|-.205 .205 .9995 -.029 1.0395 -.029 .9795 .003 .9395 .003|-|-
facet louvres-right blade-right-b3-100 D|-|-.205 .205 1.1225 -.029 1.1625 -.029 1.1025 .003 1.0625 .003|-|-
facet louvres-right blade-right-b4-100 D|-|-.205 .205 1.2455 -.029 1.2855 -.029 1.2255 .003 1.1855 .003|-|-
facet louvres-right blade-right-b5-100 D|-|-.205 .205 1.3685 -.029 1.4085 -.029 1.3485 .003 1.3085 .003|-|-
facet louvres-left blade-left-a1-200 D|-|-|-.175 .175 .235 -.029 .305 -.029 .215 .003 .145 .003|-
facet louvres-left blade-left-a2-200 D|-|-|-.175 .175 .425 -.029 .495 -.029 .405 .003 .335 .003|-
facet louvres-left blade-left-a3-200 D|-|-|-.175 .175 .615 -.029 .685 -.029 .595 .003 .525 .003|-
facet louvres-left blade-left-b1-200 C@pine-bare|-|-|-.175 .175 .9233 -.029 .9933 -.029 .9033 .003 .8333 .003|-
facet louvres-left blade-left-b2-200 D|-|-|-.175 .175 1.11 -.029 1.18 -.029 1.09 .003 1.02 .003|-
facet louvres-left blade-left-b3-200 D|-|-|-.175 .175 1.2967 -.029 1.3667 -.029 1.2767 .003 1.2067 .003|-
facet louvres-right blade-right-a1-200 D|-|-|-.175 .175 .235 -.029 .305 -.029 .215 .003 .145 .003|-
facet louvres-right blade-right-a2-200 D|-|-|-.175 .175 .425 -.029 .495 -.029 .405 .003 .335 .003|-
facet louvres-right blade-right-a3-200 D|-|-|-.175 .175 .615 -.029 .685 -.029 .595 .003 .525 .003|-
facet louvres-right blade-right-b1-200 D|-|-|-.175 .175 .9233 -.029 .9933 -.029 .9033 .003 .8333 .003|-
facet louvres-right blade-right-b2-200 D|-|-|-.175 .175 1.11 -.029 1.18 -.029 1.09 .003 1.02 .003|-
facet louvres-right blade-right-b3-200 D|-|-|-.175 .175 1.2967 -.029 1.3667 -.029 1.2767 .003 1.2067 .003|-
slab hinge-left strap-foot-left O|.005 .015 .03 0 .08 0 .07 .30 .055 .36 .04 .30|.005 .011 .025 0 .085 0 .075 .28 .055 .36 .035 .28|-|-
slab hinge-left strap-top-left O|.005 .015 1.435 0 1.485 0 1.475 .30 1.46 .36 1.445 .30|.005 .011 1.43 0 1.49 0 1.48 .28 1.46 .36 1.44 .28|-|-
slab hinge-right strap-foot-right O|.005 .015 .03 0 .04 -.30 .055 -.36 .07 -.30 .08 0|.005 .011 .025 0 .035 -.28 .055 -.36 .075 -.28 .085 0|-|-
slab hinge-right strap-top-right O|.005 .015 1.435 0 1.445 -.30 1.46 -.36 1.475 -.30 1.485 0|.005 .011 1.43 0 1.44 -.28 1.46 -.36 1.48 -.28 1.49 0|-|-
turn hinge-left eye-foot-left C|1 .028 .009 .033 .013 .077 .013 .082 .009|1 .02 .009 .028 .013 .082 .013 .09 .009|-|-
turn hinge-left eye-top-left C|1 1.433 .009 1.438 .013 1.482 .013 1.487 .009|1 1.425 .009 1.433 .013 1.487 .013 1.495 .009|-|-
turn hinge-right eye-foot-right C|1 .028 .009 .033 .013 .077 .013 .082 .009|1 .02 .009 .028 .013 .082 .013 .09 .009|-|-
turn hinge-right eye-top-right C|1 1.433 .009 1.438 .013 1.482 .013 1.487 .009|1 1.425 .009 1.433 .013 1.487 .013 1.495 .009|-|-
slab hinge-left/leaf-left band-foot-left C|-|-|.005 .011 .02 -.02 .10 -.02 .10 .22 .06 .34 .02 .22|-.031 .017 0 -.325 .15 -.325 .15 -.20 0 -.20
slab hinge-left/leaf-left band-top-left C|-|-|.005 .011 1.40 -.02 1.48 -.02 1.48 .22 1.44 .34 1.40 .22|-.031 .017 1.35 -.325 1.5 -.325 1.5 -.20 1.35 -.20
slab hinge-right/leaf-right band-foot-right C|-|-|.005 .011 .02 .02 .02 -.22 .06 -.34 .10 -.22 .10 .02|-.043 .005 0 .20 .15 .20 .15 .325 0 .325
slab hinge-right/leaf-right band-top-right C|-|-|.005 .011 1.40 .02 1.40 -.22 1.44 -.34 1.48 -.22 1.48 .02|-.043 .005 1.35 .20 1.5 .20 1.5 .325 1.35 .325
slab hinge-left hook-left D@wrought-iron|-.0435 -.031 .045 .33 .065 .31 .065 .52 .045 .52|-|-|-
slab hinge-right hook-right D@wrought-iron|-.0435 -.031 .045 -.52 .065 -.52 .065 -.31 .045 -.33|-|-|-
slab dog-left dog-left O|0 .0125 -.075 -.018 0 -.018 .02 0 .075 0 .075 .018 0 .018 -.02 0 -.075 0|0 .012 -.075 -.025 .03 -.025 .075 0 .075 .025 -.03 .025 -.075 0|0 .012 -.075 -.03 .075 -.03 .075 .03 -.075 .03|-
slab dog-right dog-right O|0 .0125 -.075 -.018 0 -.018 .02 0 .075 0 .075 .018 0 .018 -.02 0 -.075 0|0 .012 -.075 -.025 .03 -.025 .075 0 .075 .025 -.03 .025 -.075 0|0 .012 -.075 -.03 .075 -.03 .075 .03 -.075 .03|-
slab leaf-right flake-stile O@pine-bare|.005 .007 .30 -.265 .40 -.265 .42 -.24 .33 -.215 .30 -.23|-|-|-
slab leaf-right flake-rail O@pine-bare|.005 .007 .735 -.15 .795 -.13 .79 -.02 .74 -.05|-|-|-
slab leaf-left flake-under O@pine-bare|-.033 -.031 .74 -.12 .79 -.14 .795 .06 .735 .03|-|-|-
slab leaf-right pair-mark M@pine-painted|.005 .007 1.445 -.19 1.475 -.19 1.475 -.10 1.445 -.10|.005 .009 1.44 -.20 1.48 -.20 1.48 -.09 1.44 -.09|-|-
""")
s.finish(["Two louvred leaves stacked on square bearers, read by the blade rhythm of two fields per leaf and by the pintle eyes that stand out at opposite edges; the eyes and the one unpainted replacement blade are the cyan lights, the chiselled pair mark is the single magenta strip.",
          "Zwei Jalousieflügel auf quadratischen Lagerhölzern gestapelt, lesbar am Lamellentakt zweier Felder je Flügel und an den Klobenaugen, die an gegenüberliegenden Kanten vorstehen; die Augen und die eine ungestrichene Ersatzlamelle sind die Zyanlichter, das eingestemmte Paarzeichen ist der einzige Magentastreifen.",
          "Leaf 550 by 1500 by 36 mm, stiles 70 mm, bottom rail 110 mm against 80 mm; bearers 60 by 60 by 700 mm, spacers 24 mm; stack 162 mm high. The blades are fewer, deeper and flatter than the true slats.",
          "Flügel 550 mal 1500 mal 36 mm, Friese 70 mm, unteres Querfries 110 gegen 80 mm; Lagerhölzer 60 mal 60 mal 700 mm, Leisten 24 mm; Stapel 162 mm hoch. Die Lamellen sind weniger, tiefer und flacher als die echten."],
    [["Eight blades of 20 mm per field instead of twenty slats of 9 mm, the gap of the missing one at the sixth place; straps 50 mm wide with a spear point, eyes as octagonal sleeves of 26 mm; dogs as two offset bars; broken horn as a facet of 45 by 35 mm; flaked paint as three pale plates.",
      "Acht Lamellen von 20 mm je Feld statt zwanzig Lamellen von 9 mm, die Lücke der fehlenden an sechster Stelle; Bänder 50 mm breit mit Speerspitze, Augen als achteckige Hülsen von 26 mm; Ladenhalter als zwei versetzte Stäbe; abgebrochenes Horn als Fase von 45 auf 35 mm; Farbabplatzungen als drei helle Platten.",
      "Bolt heads, eye bores, pivot holes of the dogs, tenon marks, staple of the storm hook, the pair mark of the lower leaf.",
      "Schraubenköpfe, Augenbohrungen, Drehpunktlöcher der Ladenhalter, Zapfenzeichen, Krampe des Sturmhakens, Paarzeichen des unteren Flügels."],
     ["Five blades of 40 mm per field, the gap at the fourth place; hinge stile and the three rails of each leaf as one comb, the meeting stile beside it; straps 60 mm, eyes 26 mm; dogs as lozenges of 50 mm; horn facet 70 by 50 mm; pair mark 40 mm.",
      "Fünf Lamellen von 40 mm je Feld, die Lücke an vierter Stelle; Bandfries und die drei Querfriese jedes Flügels als ein Kamm, das Schlagfries daneben; Bänder 60 mm, Augen 26 mm; Ladenhalter als Rauten von 50 mm; Hornfase 70 auf 50 mm; Paarzeichen 40 mm.",
      "Storm hooks, flaked paint.",
      "Sturmhaken, Farbabplatzungen."],
     ["Three blades of 70 mm per field; stiles widened inward to 100 mm, rails to 120 and 130 mm; strap and eye as one cyan band of 80 mm that reaches 20 mm past the pintle axis; dogs as bars of 60 mm; bearers and spacers 60 mm.",
      "Drei Lamellen von 70 mm je Feld; Friese nach innen auf 100 mm verbreitert, Querfriese auf 120 und 130 mm; Band und Auge als ein Zyanband von 80 mm, das 20 mm über die Klobenachse reicht; Ladenhalter als Stäbe von 60 mm; Lagerhölzer und Leisten 60 mm.",
      "The missing blade, the broken horn, the pair mark.",
      "Die fehlende Lamelle, das abgebrochene Horn, das Paarzeichen."],
     ["Each leaf one slab of 48 mm that takes in the spacer gap; the hinges as cyan nodes of 150 by 125 mm let into the corners of the hinge edge, at opposite edges of the two leaves; bearers widened to 120 mm.",
      "Jeder Flügel eine Platte von 48 mm, die den Leistenspalt aufnimmt; die Bänder als Zyanknoten von 150 auf 125 mm, in die Ecken der Bandkante eingelassen, an gegenüberliegenden Kanten der beiden Flügel; Lagerhölzer auf 120 mm verbreitert.",
      "Louvre fields, spacers, dogs, every trace of use except the hinge lights.",
      "Lamellenfelder, Leisten, Ladenhalter, alle Gebrauchsspuren ausser den Bandlichtern."]])
fine_lines(s, {50: 0.12, 100: 0.1, 200: 0.07, 500: 0.04}, {50: 0.13, 100: 0.11, 200: 0.09, 500: 0.08})
paint_order(s)
