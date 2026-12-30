"""🪟 A centre-pivot roof window leans in an A-shaped rest on a pallet: holo pane in a navy frame, the hood as a cyan light bar with a pressed-in end, the slant-cut flashing remnant in magenta.

See ../styles-brief.md and ../style-notes-futuristic.md.
"""
import sys
from pathlib import Path
K = next(p for p in Path(__file__).resolve().parents if (p / "slot.py").is_file())
sys.path.insert(0, str(K.parents[2] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️futuristic"))
from plant_studio import Plant
from fine_lines import fine_lines
from paint_order import paint_order

s = Plant("reclaimed-roof-window", "pine-lacquered", "aluminium-coated", "🧱️components")
s.cut("""
sail pallet skid-1 H@softwood-weathered|-.6 .6 0 .03 .03 0 .07 0 .1 .03|-|-.6 .6 0 .04 .04 0 .08 0 .12 .04 .12 .07 0 .07|-
sail pallet skid-2 H@softwood-weathered|-.6 .6 .3275 .03 .3575 0 .4425 0 .4725 .03|-|-.6 .6 .34 .04 .38 0 .42 0 .46 .04 .46 .07 .34 .07|-
sail pallet skid-3 H@softwood-weathered|-.6 .6 .7 .03 .73 0 .77 0 .8 .03|-|-.6 .6 .68 .04 .72 0 .76 0 .8 .04 .8 .07 .68 .07|-
sail pallet comb-right D@softwood-weathered|-.6 -.455 0 .03 .1 .03 .1 .07 .115 .085 .3125 .085 .3275 .07 .3275 .03 .4725 .03 .4725 .07 .4875 .085 .685 .085 .7 .07 .7 .03 .8 .03 .8 .115 0 .115|-.6 -.455 0 0 .1 0 .1 .04 .13 .07 .3 .07 .33 .04 .33 0 .47 0 .47 .04 .5 .07 .67 .07 .7 .04 .7 0 .8 0 .8 .09 0 .09|-|-
sail pallet comb-mid D@softwood-weathered|-.0725 .0725 0 .03 .1 .03 .1 .07 .115 .085 .3125 .085 .3275 .07 .3275 .03 .4725 .03 .4725 .07 .4875 .085 .685 .085 .7 .07 .7 .03 .8 .03 .8 .115 0 .115|-.0725 .0725 0 0 .1 0 .1 .04 .13 .07 .3 .07 .33 .04 .33 0 .47 0 .47 .04 .5 .07 .67 .07 .7 .04 .7 0 .8 0 .8 .09 0 .09|-|-
sail pallet comb-left D@softwood-weathered|.455 .6 0 .03 .1 .03 .1 .07 .115 .085 .3125 .085 .3275 .07 .3275 .03 .4725 .03 .4725 .07 .4875 .085 .685 .085 .7 .07 .7 .03 .8 .03 .8 .115 0 .115|.455 .6 0 0 .1 0 .1 .04 .13 .07 .3 .07 .33 .04 .33 0 .47 0 .47 .04 .5 .07 .67 .07 .7 .04 .7 0 .8 0 .8 .09 0 .09|-|-
sail pallet deck-1 H@softwood-weathered|-.6 .6 0 .115 .19 .115 .19 .134 .18 .144 .01 .144 0 .134|-|-|-
sail pallet deck-2 L@softwood-weathered|-.6 .6 .21 .115 .39 .115 .39 .134 .38 .144 .22 .144 .21 .134|-|-|-
sail pallet deck-3 H@softwood-weathered|-.6 .6 .41 .115 .59 .115 .59 .134 .58 .144 .42 .144 .41 .134|-|-|-
slab pallet deck-4 L@softwood-weathered|.115 .144 .61 -.6 .8 -.6 .8 .52 .72 .6 .61 .6|-|-|-
slab pallet deck L@softwood-weathered|-|.09 .144 0 -.6 .8 -.6 .8 .5 .7 .6 0 .6|-|-
slab pallet deck-plate H@softwood-weathered|-|-|.07 .144 0 -.6 .8 -.6 .8 .48 .68 .6 0 .6|-
slab pallet pallet-bed D@softwood-weathered|-|-|-|0 .144 0 -.6 .8 -.6 .8 .45 .65 .6 0 .6
sail rest post-left H@softwood-weathered|.2275 .2725 .52 .144 .2734 1.304 .235 1.304 .215 1.284 .43 .189 .43 .144|-|-|-
sail rest post-right H@softwood-weathered|-.2725 -.2275 .52 .144 .2734 1.304 .235 1.304 .215 1.284 .43 .189 .43 .144|-|-|-
sail rest base-left D@softwood-weathered|.215 .285 .02 .144 .5 .144 .5 .189 .035 .189 .02 .174|-|-|-
sail rest base-right D@softwood-weathered|-.285 -.215 .02 .144 .5 .144 .5 .189 .035 .189 .02 .174|-|-|-
sail rest brace-left D@softwood-weathered|.2275 .2725 .035 .189 .095 .189 .285 1.02 .25 1.02|-|-|-
sail rest brace-right D@softwood-weathered|-.2725 -.2275 .035 .189 .095 .189 .285 1.02 .25 1.02|-|-|-
sail rest stand-left H@softwood-weathered|-|.22 .28 .03 .144 .1 .144 .2787 .95 .44 .144 .52 .144 .2734 1.304 .2034 1.304 .2553 1.06|.225 .275 .02 .144 .1 .144 .27 .9 .43 .144 .52 .144 .2734 1.304 .19 1.304 .245 1.05|-
sail rest stand-right H@softwood-weathered|-|-.28 -.22 .03 .144 .1 .144 .2787 .95 .44 .144 .52 .144 .2734 1.304 .2034 1.304 .2553 1.06|-.275 -.225 .02 .144 .1 .144 .27 .9 .43 .144 .52 .144 .2734 1.304 .19 1.304 .245 1.05|-
sail rest fin-left D@softwood-weathered|-|-|-|.1625 .2875 .02 .144 .52 .144 .2734 1.304 .1967 1.304 .234 1.014
sail rest fin-right D@softwood-weathered|-|-|-|-.2875 -.1625 .02 .144 .52 .144 .2734 1.304 .1967 1.304 .234 1.014
sail rest rail-upper L@softwood-weathered|-.2725 .2725 .262 1.05 .242 1.15 .217 1.15 .207 1.13 .219 1.07 .232 1.05|-.28 .28 .2595 1.04 .234 1.16 .194 1.16 .184 1.14 .2 1.06 .22 1.04|-|-
sail rest rail-lower L@softwood-weathered|-.2725 .2725 .389 .4 .369 .5 .344 .5 .334 .48 .346 .42 .359 .4|-|-|-
sail rest cleat L@softwood-weathered|-.45 .45 .64 .144 .7 .144 .7 .17 .685 .185 .64 .185|-.45 .45 .64 .144 .72 .144 .72 .184 .7 .204 .64 .204|-|-
slab frame frame-left H|-.105 0 0 .35 1.14 .35 1.14 -.35 1.18 -.35 1.18 .37 1.16 .39 .02 .39 0 .37|-.105 0 0 .35 1.13 .35 1.13 -.35 1.18 -.35 1.18 .365 1.155 .39 .025 .39 0 .365|-.09 0 0 .34 1.12 .34 1.12 -.34 1.18 -.34 1.18 .39 0 .39|-
slab frame frame-right H|-.105 0 0 -.37 .02 -.39 1.16 -.39 1.18 -.37 1.18 -.35 .04 -.35 .04 .35 0 .35|-.105 0 0 -.365 .025 -.39 1.155 -.39 1.18 -.365 1.18 -.35 .05 -.35 .05 .35 0 .35|-.09 0 0 -.39 1.18 -.39 1.18 -.34 .06 -.34 .06 .34 0 .34|-.105 0 0 -.39 1.08 -.39 1.08 -.265 .125 -.265 .125 .265 1.08 .265 1.08 .39 0 .39
facet frame cover-left O|.346 .39 0 -.105 .014 -.119 1.06 -.119 1.06 -.105|-|-|-
facet frame cover-right O|-.39 -.346 0 -.105 .014 -.119 1.06 -.119 1.06 -.105|-|-|-
facet frame hinge-left C@steel-galvanised|.39 .405 .63 -.066 .59 -.026 .55 -.066 .59 -.106|.39 .41 .635 -.06 .59 -.015 .545 -.06 .59 -.105|-|-
facet frame hinge-right C@steel-galvanised|-.405 -.39 .63 -.066 .59 -.026 .55 -.066 .59 -.106|-.41 -.39 .635 -.06 .59 -.015 .545 -.06 .59 -.105|-|-
slab frame bracket-bottom-left O@steel-galvanised|-.057 -.044 .08 .39 .17 .39 .17 .44 .155 .455 .095 .455 .08 .44|-.064 -.044 .08 .39 .17 .39 .17 .435 .15 .455 .1 .455 .08 .435|-|-
slab frame bracket-bottom-right O@steel-galvanised|-.057 -.044 .08 -.39 .17 -.39 .17 -.44 .155 -.455 .095 -.455 .08 -.44|-.064 -.044 .08 -.39 .17 -.39 .17 -.435 .15 -.455 .1 -.455 .08 -.435|-|-
slab frame bracket-top-left O@steel-galvanised|-.057 -.044 1.01 .39 1.1 .39 1.1 .44 1.085 .455 1.025 .455 1.01 .44|-.064 -.044 1.01 .39 1.1 .39 1.1 .435 1.08 .455 1.03 .455 1.01 .435|-|-
slab frame bracket-top-right O@steel-galvanised|-.057 -.044 1.01 -.39 1.1 -.39 1.1 -.44 1.085 -.455 1.025 -.455 1.01 -.44|-.064 -.044 1.01 -.39 1.1 -.39 1.1 -.435 1.08 -.455 1.03 -.455 1.01 -.435|-|-
slab frame flashing-right O|-.062 -.05 .25 -.47 .95 -.47 .95 -.39 .25 -.39|-.07 -.05 .25 -.47 .95 -.47 .95 -.39 .25 -.39|-.08 -.04 .25 -.47 .95 -.47 .95 -.39 .25 -.39|-.13 -.055 .25 -.465 .95 -.465 .95 -.39 .25 -.39
slab frame flashing-left M|-.062 -.05 .72 .39 .98 .39 .98 .47 .78 .47|-.07 -.05 .72 .39 .98 .39 .98 .47 .8 .47|-.08 -.04 .72 .39 .98 .39 .98 .47 .8 .47|-
slab sash sash-left L@aluminium-coated|-.04 .028 -.55 .3 .49 .3 .49 -.3 .55 -.3 .55 .335 .535 .35 -.535 .35 -.55 .335|-.04 .028 -.55 .29 .49 .29 .49 -.29 .55 -.29 .55 .33 .53 .35 -.53 .35 -.55 .33|-.024 .04 -.55 .28 .49 .28 .49 -.28 .55 -.28 .55 .34 -.55 .34|-
slab sash sash-right L@aluminium-coated|-.04 .028 -.55 -.335 -.535 -.35 .535 -.35 .55 -.335 .55 -.3 -.49 -.3 -.49 .3 -.55 .3|-.04 .028 -.55 -.33 -.53 -.35 .53 -.35 .55 -.33 .55 -.29 -.49 -.29 -.49 .29 -.55 .29|-.024 .04 -.55 -.34 .55 -.34 .55 -.28 -.49 -.28 -.49 .28 -.55 .28|-
slab sash pane O@glass|-.03 -.002 -.49 -.3 .49 -.3 .49 .3 -.49 .3|-.034 0 -.49 -.29 .49 -.29 .49 .29 -.49 .29|-.02 .02 -.49 -.28 .49 -.28 .49 .28 -.49 .28|-.03 .03 -.465 -.265 .49 -.265 .49 .265 -.465 .265
slab sash dirt-run V@glass|-.033 -.03 .49 .12 .49 .2 .1 .2 -.49 .17 -.49 .15 .1 .12|-|-|-
facet sash control-bar C@aluminium-anodised|-.29 .29 .495 .028 .54 .028 .54 .037 .5245 .0438 .5245 .0542 .5172 .0615 .5068 .0615 .4995 .0542 .4995 .0438 .495 .037|-.29 .29 .495 .028 .54 .028 .54 .05 .53 .06 .505 .06 .495 .05|-|-
""")
HOOD = [(-.39, .25, [(1.06, -.105), (1.06, -.12), (1.17, -.13), (1.18, -.12), (1.18, -.105)]),
        (-.39, .24, [(1.05, -.105), (1.05, -.12), (1.16, -.13), (1.18, -.11), (1.18, -.105)]),
        (-.39, .39, [(1.04, -.09), (1.04, -.13), (1.16, -.13), (1.18, -.11), (1.18, -.09)]),
        (-.39, .39, [(1.08, -.13), (1.18, -.13), (1.18, 0), (1.08, 0)])]
DENT = [(.25, .39, [(1.06, -.105), (1.06, -.112), (1.17, -.118), (1.18, -.112), (1.18, -.105)]),
        (.24, .39, [(1.05, -.105), (1.05, -.113), (1.16, -.118), (1.18, -.11), (1.18, -.105)])]
for sheet, (w0, w1, profile) in zip(s.sheets, HOOD):
    sheet.plate("frame", "hood", "cyan", profile, w0, w1, lift=(1, 110, 1), role="body")
for sheet, (w0, w1, profile) in zip(s.sheets, DENT):
    sheet.plate("frame", "hood-dent", "visor", profile, w0, w1, lift=(1, 110, 1), role="body")
s.finish(
    ["A reclaimed centre-pivot roof window leans in an A-shaped timber rest on a pallet: a holo pane in a navy frame under a cyan light bar.",
     "Ein gebrauchtes Schwingfenster lehnt in einem A-förmigen Holzbock auf einer Palette: eine Holo-Scheibe im marineblauen Rahmen unter einem zyanblauen Lichtbalken.",
     "The thin slab tilted twelve degrees, the hood across its top as the light with its pressed-in end dimmed, four bracket lugs on the jambs, the long flashing strip on the right and the short slant-cut one in magenta on the left; the sash swings about its middle and the pane is the only plate inside its ring.",
     "Die dünne Scheibe um zwölf Grad geneigt, die Abdeckhaube quer darüber als Licht mit abgedunkeltem eingedrücktem Ende, vier Montagewinkel an den Seiten, der lange Blechstreifen rechts und der kurze schräg geschnittene in Magenta links; der Flügel schwingt um seine Mitte, und die Scheibe ist die einzige Platte in seinem Ring."],
    [["Pallet as three bevelled skid wedges, three bearer combs with mitred blocks and four chamfered deck plates with open seams, the front one with its broken corner; each side of the rest as a tapered post with a mitred head, a tapered brace and a wider foot plate; frame and sash each as two interlocking L shells with chamfered outer corners; hood as a wedge visor whose pressed-in end is a lower, dimmed plate; pivot hinges as cyan diamonds; dirt run as a visor streak down the whole pane.",
      "Palette als drei gefaste Kufenkeile, drei Klotzkämme mit Gehrungsklötzen und vier gefaste Deckplatten mit offenen Fugen, die vordere mit abgebrochener Ecke; jede Bockseite als verjüngter Pfosten mit Gehrungskopf, verjüngte Strebe und breitere Fussplatte; Rahmen und Flügel je als zwei verschränkte L-Schalen mit gefasten Aussenecken; Haube als Keilvisier, ihr eingedrücktes Ende eine niedrigere, abgedunkelte Platte; Schwinglager als zyanblaue Rauten; Schmutzlauf als Visierstreifen über die ganze Scheibe.",
      "Separate frame members and their covers on the sash, sill cover, glass edge seal, staples and underlay shred, gaskets, catch, reflections and scratch.",
      "Einzelne Rahmenhölzer und ihre Abdeckungen am Flügel, Sohlbankblech, Randverbund, Klammern und Unterspannbahnrest, Dichtungen, Riegel, Spiegelungen und Kratzer."],
     ["Pallet as three combs standing on their own mitred feet under one deck with the broken corner; each side of the rest as one inverted V of post and brace; frame and sash as L shells of 40 and 60 mm; brackets and flashing 20 mm thick, hood 25 mm, hinge diamonds 90 mm.",
      "Palette als drei Kämme auf eigenen Gehrungsfüssen unter einem Deck mit der abgebrochenen Ecke; jede Bockseite als ein umgekehrtes V aus Pfosten und Strebe; Rahmen und Flügel als L-Schalen von 40 und 60 mm; Winkel und Blech 20 mm stark, Haube 25 mm, Lagerrauten 90 mm.",
      "Skid boards, foot plates and lower rail of the rest, frame covers, dirt run.",
      "Kufenbretter, Fussplatten und untere Latte des Bocks, Rahmenabdeckungen, Schmutzlauf."],
     ["Pallet as one deck on three bevelled skids; each side of the rest as one inverted V with members of 80 mm; frame as two L shells with 50 mm jambs, the sash as two L shells of 60 mm round the pane; hood and flashing strips 40 mm thick.",
      "Palette als ein Deck auf drei gefasten Kufen; jede Bockseite als ein umgekehrtes V mit Gliedern von 80 mm; Rahmen als zwei L-Schalen mit 50 mm Schenkeln, der Flügel als zwei L-Schalen von 60 mm um die Scheibe; Haube und Blechstreifen 40 mm stark.",
      "Hinges, brackets, rail and cleat of the rest, hood dent, control bar.",
      "Lager, Winkel, Latte und Klotz des Bocks, Haubendelle, Griffleiste."],
     ["Pallet as one bed with the broken corner as a plan chamfer; each side of the rest as one filled fin 125 mm wide; the frame as one U of 125 mm jambs and sill that the hood closes as the full-depth cyan band; the pane alone on the sash fills the opening; the long flashing strip widened to 75 mm.",
      "Palette als ein Bett mit der abgebrochenen Ecke als Grundrissfase; jede Bockseite als eine gefüllte Finne von 125 mm; der Rahmen als ein U aus 125 mm Schenkeln und Sohle, das die Haube als zyanblaues Band in voller Tiefe schliesst; die Scheibe allein am Flügel füllt die Öffnung; der lange Blechstreifen auf 75 mm verbreitert.",
      "Sash frame, control bar, hinges, magenta remnant, opening between brace and post.",
      "Flügelrahmen, Griffleiste, Lager, Magentarest, Öffnung zwischen Strebe und Pfosten."]])
fine_lines(s, {100: 0.12, 200: 0.08, 500: 0.04}, {500: 0.08})
paint_order(s)
