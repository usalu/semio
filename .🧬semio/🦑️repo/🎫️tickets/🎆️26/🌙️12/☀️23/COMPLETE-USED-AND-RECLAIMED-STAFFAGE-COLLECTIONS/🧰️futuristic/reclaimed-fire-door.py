"""🚪 A steel fire door stands in its corner frame on a pallet, braced by a timber rack: pale slab in a navy portal, the overhead closer as the cyan light with its scissor arm, the approval plate in magenta.

See ../styles-brief.md and ../style-notes-futuristic.md.
"""
import sys
from pathlib import Path
K = next(p for p in Path(__file__).resolve().parents if (p / "slot.py").is_file())
sys.path.insert(0, str(K.parents[2] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️futuristic"))
from plant_studio import Plant
from fine_lines import fine_lines
from paint_order import paint_order

s = Plant("reclaimed-fire-door", "coated-sheet-steel", "zinc-plated-steel", "🧱️components")
s.cut("""
sail pallet runner-1 H@pallet-softwood|-.4 -.3 0 .006 .006 0 1.194 0 1.2 .006 1.2 .022 0 .022|-.4 -.3 0 .01 .01 0 1.19 0 1.2 .01 1.2 .03 0 .03|-|-
sail pallet runner-2 H@pallet-softwood|-.0725 .0725 0 .006 .006 0 1.194 0 1.2 .006 1.2 .022 0 .022|-.0725 .0725 0 .01 .01 0 1.19 0 1.2 .01 1.2 .03 0 .03|-|-
sail pallet runner-3 H@pallet-softwood|.3 .4 0 .006 .006 0 1.194 0 1.2 .006 1.2 .022 0 .022|.3 .4 0 .01 .01 0 1.19 0 1.2 .01 1.2 .03 0 .03|-|-
cross pallet comb-1 D@pallet-softwood|0 .145 .022 -.4 .022 -.3 .1 -.3 .1 -.0725 .022 -.0725 .022 .0725 .1 .0725 .1 .3 .022 .3 .022 .4 .122 .4 .122 -.4|0 .145 .03 -.4 .03 -.3 .1 -.3 .1 -.0725 .03 -.0725 .03 .0725 .1 .0725 .1 .3 .03 .3 .03 .4 .122 .4 .122 -.4|-|-
cross pallet comb-2 D@pallet-softwood|.5275 .6725 .022 -.4 .022 -.3 .1 -.3 .1 -.0725 .022 -.0725 .022 .0725 .1 .0725 .1 .3 .022 .3 .022 .4 .122 .4 .122 -.4|.5275 .6725 .03 -.4 .03 -.3 .1 -.3 .1 -.0725 .03 -.0725 .03 .0725 .1 .0725 .1 .3 .03 .3 .03 .4 .122 .4 .122 -.4|-|-
cross pallet comb-3 D@pallet-softwood|1.055 1.2 .022 -.4 .022 -.3 .1 -.3 .1 -.0725 .022 -.0725 .022 .0725 .1 .0725 .1 .3 .022 .3 .022 .4 .122 .4 .122 -.4|1.055 1.2 .03 -.4 .03 -.3 .1 -.3 .1 -.0725 .03 -.0725 .03 .0725 .1 .0725 .1 .3 .03 .3 .03 .4 .122 .4 .122 -.4|-|-
sail pallet skid-1 D@pallet-softwood|-|-|-.4 -.3 0 0 .145 0 .145 .1 .5275 .1 .5275 0 .6725 0 .6725 .1 1.055 .1 1.055 0 1.2 0 1.2 .12 0 .12|-
sail pallet skid-2 D@pallet-softwood|-|-|-.0725 .0725 0 0 .145 0 .145 .1 .5275 .1 .5275 0 .6725 0 .6725 .1 1.055 .1 1.055 0 1.2 0 1.2 .12 0 .12|-
sail pallet skid-3 D@pallet-softwood|-|-|.3 .4 0 0 .145 0 .145 .1 .5275 .1 .5275 0 .6725 0 .6725 .1 1.055 .1 1.055 0 1.2 0 1.2 .12 0 .12|-
slab pallet deck-1 L@pallet-softwood|.122 .144 0 -.4 1.2 -.4 1.2 -.255 0 -.255|-|-|-
slab pallet deck-2 H@pallet-softwood|.122 .144 0 -.2138 1.2 -.2138 1.2 -.1138 0 -.1138|-|-|-
slab pallet deck-3 L@pallet-softwood|.122 .144 0 -.0725 1.2 -.0725 1.2 .0725 0 .0725|-|-|-
slab pallet deck-4 H@pallet-softwood|.122 .144 0 .1138 1.2 .1138 1.2 .2138 0 .2138|-|-|-
slab pallet deck-5 L@pallet-softwood|.122 .144 0 .255 1.2 .255 1.2 .4 0 .4|-|-|-
slab pallet deck L@pallet-softwood|-|.11 .144 0 -.4 1.2 -.4 1.2 .4 0 .4|.1 .144 0 -.4 1.2 -.4 1.2 .4 0 .4|-
sail pallet pallet-bed D@pallet-softwood|-|-|-|-.4 .4 0 0 1.2 0 1.2 .144 0 .144
facet rack post-1 H@sawn-softwood|-.02 .06 0 -2.066 .06 -2.066 .06 .04 .01 .04 0 .03|-.02 .06 0 -2.066 .06 -2.066 .06 .04 .02 .04 0 .02|-|-
facet rack post-2 H@sawn-softwood|-.02 .06 1.1 -2.066 1.16 -2.066 1.16 .03 1.15 .04 1.1 .04|-.02 .06 1.1 -2.066 1.16 -2.066 1.16 .02 1.14 .04 1.1 .04|-|-
facet rack rail-top L@sawn-softwood|-.02 .02 .06 -.04 1.1 -.04 1.1 .04 .06 .04|-.02 .02 .06 -.04 1.1 -.04 1.1 .04 .06 .04|-|-
facet rack rail-mid L@sawn-softwood|-.02 .02 .06 -1.21 1.1 -1.21 1.1 -1.13 .06 -1.13|-.02 .02 .06 -1.21 1.1 -1.21 1.1 -1.13 .06 -1.13|-|-
facet rack portal H@sawn-softwood|-|-|-.02 .06 0 -2.066 .06 -2.066 .06 -.04 1.1 -.04 1.1 -2.066 1.16 -2.066 1.16 0 1.12 .04 .04 .04 0 0|-.02 .055 -.015 -2.066 .06 -2.066 .06 -.04 1.1 -.04 1.1 -2.066 1.175 -2.066 1.175 .04 -.015 .04
cross rack brace-1 D@sawn-softwood|.06 .1 -.71 -.02 -.71 .062 -2.066 .359 -2.066 .277|.06 .1 -.71 -.02 -.71 .062 -2.066 .359 -2.066 .277|.055 .105 -.71 -.02 -.71 .062 -2.066 .359 -2.066 .277|.06 .135 -.71 -.02 -.71 .062 -2.066 .359 -2.066 .277
cross rack brace-2 D@sawn-softwood|1.06 1.1 -.71 -.02 -.71 .062 -2.066 .359 -2.066 .277|1.06 1.1 -.71 -.02 -.71 .062 -2.066 .359 -2.066 .277|1.055 1.105 -.71 -.02 -.71 .062 -2.066 .359 -2.066 .277|1.025 1.1 -.71 -.02 -.71 .062 -2.066 .359 -2.066 .277
facet rack cleat-1 D@sawn-softwood|-.148 -.088 0 -2.066 .08 -2.066 .08 -2.031 .07 -2.021 0 -2.021|-|-|-
facet rack cleat-2 D@sawn-softwood|-.148 -.088 1.08 -2.066 1.16 -2.066 1.16 -2.021 1.09 -2.021 1.08 -2.031|-|-|-
cross jamb-hinge jamb-hinge H|0 2 .034 -.015 -.017 -.015 -.042 .01 -.042 .053 0 .053 0 0 .034 0|0 2 .034 -.015 -.042 -.015 -.042 .053 .014 .053 .034 .033|-|-
cross jamb-lock jamb-lock H|0 2 -.034 -.015 .017 -.015 .042 .01 .042 .053 0 .053 0 0 -.034 0|0 2 -.034 -.015 .042 -.015 .042 .053 -.014 .053 -.034 .033|-|-
cross head head L|-.034 1.034 -.034 -.015 .017 -.015 .042 .01 .042 .053 0 .053 0 0 -.034 0|-.034 1.034 -.034 -.015 .042 -.015 .042 .033 .022 .053 -.034 .053|-|-
facet head frame-portal H|-|-|-.015 .053 -.034 -2 .042 -2 .042 -.034 .958 -.034 .958 -2 1.034 -2 1.034 .002 .994 .042 .006 .042 -.034 .002|-.022 .053 -.034 -2 .042 -2 .042 -.034 .958 -.034 .958 -2 1.034 -2 1.034 .002 .994 .042 .006 .042 -.034 .002
cross jamb-hinge mortar-hinge-1 O@old-mortar|.35 .46 .03 .002 .002 .002 .002 .045 .012 .045 .03 .027|-|-|-
cross jamb-hinge mortar-hinge-2 O@old-mortar|1.41 1.54 .03 .002 .002 .002 .002 .045 .012 .045 .03 .027|-|-|-
cross jamb-lock mortar-lock-1 O@old-mortar|.22 .31 -.03 .002 -.002 .002 -.002 .045 -.012 .045 -.03 .027|-|-|-
cross jamb-lock mortar-lock-2 O@old-mortar|1.12 1.26 -.03 .002 -.002 .002 -.002 .045 -.012 .045 -.03 .027|-|-|-
cross head mortar-head O@old-mortar|.16 .27 -.03 .002 -.002 .002 -.002 .045 -.012 .045 -.03 .027|-|-|-
cross jamb-hinge hinge-frame-1 O|.257 .307 .0125 -.0412 .0125 -.0308 .0052 -.0235 -.0052 -.0235 -.0125 -.0308 -.0125 -.0412 -.0052 -.0485 .0052 -.0485|-|-|-
cross jamb-hinge hinge-frame-2 O|1.692 1.742 .0125 -.0412 .0125 -.0308 .0052 -.0235 -.0052 -.0235 -.0125 -.0308 -.0125 -.0412 -.0052 -.0485 .0052 -.0485|-|-|-
turn leaf hinge-leaf-1 O|1 .3 .0125 .35 .0125|1 .257 .015 .35 .015|-|-
turn leaf hinge-leaf-2 O|1 1.735 .0125 1.785 .0125|1 1.692 .015 1.785 .015|-|-
facet leaf leaf-lip L|.004 .021 0 -.983 .01 -.993 1.975 -.993 1.985 -.983 1.985 -.018 1.975 -.008 .01 -.008 0 -.018|-|-|-
facet leaf leaf-core H|.021 .058 .007 -.98 1.979 -.98 1.979 -.02 .007 -.02|-|-|-
facet leaf leaf L|-|.004 .058 0 -.973 .02 -.993 1.965 -.993 1.985 -.973 1.985 -.028 1.965 -.008 .02 -.008 0 -.028|.004 .058 0 -.953 .04 -.993 1.945 -.993 1.985 -.953 1.985 -.048 1.945 -.008 .04 -.008 0 -.048|.014 .089 0 -.958 1.983 -.958 1.983 -.042 0 -.042
facet leaf rust-edge C@coated-sheet-steel|.002 .006 0 -.95 .015 -.95 .015 -.75 .035 -.73 .035 -.55 .015 -.53 .015 -.33 .035 -.31 .035 -.12 .015 -.1 .015 -.06 0 -.06|-.006 .006 0 -.95 .03 -.95 .03 -.55 .05 -.53 .05 -.3 .03 -.28 .03 -.06 0 -.06|-|-
facet leaf scratch-1 O@coated-sheet-steel|.002 .006 .2 -.2 .36 -.36 .36 -.378 .2 -.218|-.006 .006 .2 -.2 .36 -.36 .36 -.395 .2 -.235|-|-
facet leaf scratch-2 O@coated-sheet-steel|.002 .006 .125 -.34 .125 -.73 .1375 -.73 .1375 -.34|-|-|-
facet leaf scratch-3 O@coated-sheet-steel|.002 .006 .35 -.62 .51 -.78 .51 -.798 .35 -.638|-|-|-
facet leaf scratch-4 O@coated-sheet-steel|.002 .006 .97 -.78 .89 -.86 .89 -.878 .97 -.798|-|-|-
facet leaf scratch-5 O@coated-sheet-steel|.002 .006 1.17 -.1 1.05 -.22 1.05 -.238 1.17 -.118|-|-|-
facet leaf sign-remnant V@coated-sheet-steel|.002 .006 1.543 -.4 1.543 -.6 1.613 -.6 1.613 -.53 1.588 -.505 1.613 -.48 1.613 -.45 1.563 -.4|-.006 .006 1.543 -.4 1.543 -.6 1.613 -.6 1.613 -.52 1.583 -.49 1.613 -.46 1.613 -.4|-|-
facet leaf fixing-hole-1 D|.002 .006 1.785 -.838 1.801 -.838 1.801 -.822 1.785 -.822|-|-|-
facet leaf fixing-hole-2 D|.002 .006 1.785 -.893 1.801 -.893 1.801 -.877 1.785 -.877|-|-|-
facet leaf fixing-hole-3 D|.002 .006 1.84 -.838 1.856 -.838 1.856 -.822 1.84 -.822|-|-|-
facet leaf fixing-hole-4 D|.002 .006 1.84 -.893 1.856 -.893 1.856 -.877 1.84 -.877|-|-|-
facet leaf test-plate M|.027 .053 1.443 -.02 1.548 -.02 1.548 -.0125 1.443 -.0125|-.016 .004 1.443 -.06 1.548 -.06 1.548 -.03 1.443 -.03|-.016 .004 1.44 -.07 1.56 -.07 1.56 -.03 1.44 -.03|-
facet leaf closer-body C@closer-aluminium|-.041 .004 1.905 -.295 1.915 -.305 1.955 -.305 1.965 -.295 1.965 -.085 1.955 -.075 1.915 -.075 1.905 -.085|-.041 .004 1.905 -.285 1.925 -.305 1.945 -.305 1.965 -.285 1.965 -.095 1.945 -.075 1.925 -.075 1.905 -.095|-.041 .004 1.865 -.345 1.965 -.345 1.965 -.075 1.865 -.075|-.176 .014 1.893 -.432 1.983 -.432 1.983 -.075 1.893 -.075
facet head closer-shoe D@zinc-plated-steel|-.045 -.015 .382 -.006 .432 -.006 .432 .026 .382 .026|-|-|-
facet closer-arm closer-arm O|-.0045 .008 -.0125 -.0125 .3025 -.0125 .3025 .0125 -.0125 .0125|-.008 .008 -.0125 -.0125 .3025 -.0125 .3025 .0125 -.0125 .0125|-.014 .016 -.015 -.015 .305 -.015 .305 .015 -.015 .015|-
facet closer-arm closer-elbow C|-.018 .01 .306 -.0066 .306 .0066 .2966 .016 .2834 .016 .274 .0066 .274 -.0066 .2834 -.016 .2966 -.016|-|-|-
facet closer-link closer-link O|-.004 .0085 -.01 -.01 .22 -.01 .22 .01 -.01 .01|-.004 .012 -.0125 -.0125 .22 -.0125 .22 .0125 -.0125 .0125|-.032 -.002 -.015 -.015 .235 -.015 .235 .015 -.015 .015|-
facet leaf plate-pull H@black-polyamide|-.0085 .004 .923 -.9325 .933 -.9425 1.083 -.9425 1.093 -.9325 1.093 -.9075 1.083 -.8975 .933 -.8975 .923 -.9075|-|-|-
facet leaf plate-push H@black-polyamide|.058 .0705 .923 -.9325 .933 -.9425 1.083 -.9425 1.093 -.9325 1.093 -.9075 1.083 -.8975 .933 -.8975 .923 -.9075|-|-|-
facet leaf key-cylinder C|-.0125 -.0085 .9795 -.9235 .9795 -.9165 .9745 -.9115 .9675 -.9115 .9625 -.9165 .9625 -.9235 .9675 -.9285 .9745 -.9285|-|-|-
slab lever lever-pull D@black-polyamide|-.0095 .0095 -.0095 -.0085 -.0095 -.0635 .129 -.0635 .129 -.0445 .0095 -.0445 .0095 -.0085|-.0125 .0125 -.0125 -.004 -.0125 -.0665 .129 -.0665 .129 -.0415 .0125 -.0415 .0125 -.004|-|-
slab lever lever-push D@black-polyamide|-.0095 .0095 -.0095 .0705 -.0095 .1255 .129 .1255 .129 .1065 .0095 .1065 .0095 .0705|-.0125 .0125 -.0125 .058 -.0125 .126 .129 .126 .129 .101 .0125 .101 .0125 .058|-|-
slab lever lever-set D@black-polyamide|-|-|-.015 .015 -.015 -.066 .125 -.066 .125 -.036 .015 -.036 .015 .098 .125 .098 .125 .128 -.015 .128|-
""")
s.finish(
    ["A reclaimed T30 steel fire door stands in its corner frame on a pallet, braced by a timber rack: a pale slab in a navy portal with the overhead closer as the cyan light.",
     "Eine gebrauchte T30-Stahltür steht in ihrer Eckzarge auf einer Palette, gehalten von einem Holzgestell: eine helle Platte im marineblauen Portal mit dem Obentürschliesser als zyanblauem Licht.",
     "The tall slab lapping over a thin frame, timber posts beside the jambs and a rail above the head, raking braces behind, the closer box at the top hinge corner with its scissor arm reaching out to the pull side, the black lever; the approval plate is the one magenta mark.",
     "Die hohe Platte, die über eine schmale Zarge greift, Holzpfosten neben den Zargenschenkeln und ein Riegel über dem Sturz, schräge Streben dahinter, der Schliesserkasten an der oberen Bandecke mit dem Scherenarm zur Zugseite, der schwarze Drücker; das Zulassungsschild ist die eine Magentamarke."],
    [["Pallet as three runners, three combs of cross board and blocks and five deck boards; frame as a chamfered angle section with mortar lumps in its back; leaf as overlap and core plate; rust along the bottom edge as a stepped cyan strip, five scratches as 45° holo strips of 13 mm, torn notice as a visor plate, four fixing holes as dark squares; hinges as octagonal knuckles, closer arm, elbow light and link on their own bones, lever as two bent bars on roses.",
      "Palette als drei Kufen, drei Kämme aus Querbrett und Klötzen und fünf Deckbretter; Zarge als gefastes Winkelprofil mit Mörtelbrocken im Rücken; Blatt als Überschlag- und Kernplatte; Rost an der Unterkante als gestufter Zyanstreifen, fünf Kratzer als 45°-Holo-Streifen von 13 mm, abgerissenes Schild als Visierplatte, vier Befestigungslöcher als dunkle Quadrate; Bänder als achteckige Rollen, Schliesserarm, Gelenklicht und Lenker auf eigenen Knochen, Drücker als zwei gekröpfte Stäbe auf Rosetten.",
      "Mineral core, sheet folds, closer spindle, hinge flaps and lugs, pallet nails, four of nine mortar lumps.",
      "Mineralkern, Blechfalze, Schliesserachse, Bandlappen, Palettennägel, vier von neun Mörtelbrocken."],
     ["Pallet as runners, combs and one deck; frame as chamfered prisms of 76 by 68 mm; leaf one plate; each hinge one octagonal barrel of 30 mm; rust strip 30 to 50 mm and standing 10 mm proud, one scratch of 25 mm, notice and approval plate on the pull face; arm and link 25 mm, levers 25 mm.",
      "Palette als Kufen, Kämme und ein Deck; Zarge als gefaste Prismen von 76 auf 68 mm; Blatt eine Platte; jedes Band eine achteckige Rolle von 30 mm; Roststreifen 30 bis 50 mm mit 10 mm Überstand, ein Kratzer von 25 mm, Schild und Zulassungsschild auf der Zugseite; Arm und Lenker 25 mm, Drücker 25 mm.",
      "Toe cleats, mortar, closer shoe and elbow light, roses and key cylinder, fixing holes, four scratches.",
      "Fussklötze, Mörtel, Gleitschuh und Gelenklicht, Rosetten und Schliesszylinder, Befestigungslöcher, vier Kratzer."],
     ["Pallet as deck on three skids with their blocks; posts and top rail of the rack as one portal, braces 50 mm; steel frame as one portal plate; leaf with corners chamfered 40 mm; closer box enlarged to 100 by 270 mm, arm and link of 30 mm; lever set as one bar through the leaf with a grip on each side; approval plate as a magenta strip of 40 mm.",
      "Palette als Deck auf drei Kufen mit ihren Klötzen; Pfosten und oberer Riegel des Gestells als ein Portal, Streben 50 mm; Stahlzarge als eine Portalplatte; Blatt mit 40 mm gefasten Ecken; Schliesserkasten auf 100 mal 270 mm vergrössert, Arm und Lenker von 30 mm; Drückergarnitur als ein Stab durch das Blatt mit je einem Griff; Zulassungsschild als Magentastreifen von 40 mm.",
      "Mid rail, hinges, rust strip, scratch, notice, pallet runners.",
      "Mittelriegel, Bänder, Roststreifen, Kratzer, Schild, Palettenkufen."],
     ["Pallet as one bed; rack portal with posts of 75 mm and two braces of 75 mm; steel portal and leaf 75 mm deep; the closer widened to a cyan bar of 90 by 357 mm that reaches 190 mm out to the pull side and stands in for the arm.",
      "Palette als ein Bett; Gestellportal mit Pfosten von 75 mm und zwei Streben von 75 mm; Stahlportal und Blatt 75 mm tief; der Schliesser verbreitert zu einem Zyanbalken von 90 auf 357 mm, der 190 mm zur Zugseite auskragt und für den Arm steht.",
      "Arm and link, lever, approval plate, pallet blocks, leaf overlap.",
      "Arm und Lenker, Drücker, Zulassungsschild, Palettenklötze, Blattüberschlag."]])
fine_lines(s, {200: 0.07, 500: 0.05}, {500: 0.08})
paint_order(s)
