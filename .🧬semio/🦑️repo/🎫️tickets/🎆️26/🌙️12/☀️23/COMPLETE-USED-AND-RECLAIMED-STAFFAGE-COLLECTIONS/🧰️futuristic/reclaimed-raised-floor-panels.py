"""🧇 Twenty raised floor panels stand strapped on a pallet beside a crate of twelve pedestals: a ragged stack of navy plates under visor tiles, the pedestal heads as cyan lights, the straps in magenta.

See ../styles-brief.md and ../style-notes-futuristic.md.
"""
import sys
from pathlib import Path
K = next(p for p in Path(__file__).resolve().parents if (p / "slot.py").is_file())
sys.path.insert(0, str(K.parents[2] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️futuristic"))
from plant_studio import Plant
from fine_lines import fine_lines
from paint_order import paint_order

s = Plant("reclaimed-raised-floor-panels", "tray-steel", "pedestal-steel", "🧱️components")
s.cut("""
sail pallet comb-right D@pallet-timber|-.4 -.3 0 0 1.2 0 1.2 .1 1.055 .1 1.055 .022 .6725 .022 .6725 .1 .5275 .1 .5275 .022 .145 .022 .145 .1 0 .1|-.4 -.3 0 0 1.2 0 1.2 .1 1.055 .1 1.055 .03 .6725 .03 .6725 .1 .5275 .1 .5275 .03 .145 .03 .145 .1 0 .1|-.4 -.3 0 0 1.2 0 1.2 .094 1.055 .094 1.055 .05 .6725 .05 .6725 .094 .5275 .094 .5275 .05 .145 .05 .145 .094 0 .094|-
sail pallet comb-centre D@pallet-timber|-.0725 .0725 0 0 1.2 0 1.2 .1 1.055 .1 1.055 .022 .6725 .022 .6725 .1 .5275 .1 .5275 .022 .145 .022 .145 .1 0 .1|-.0725 .0725 0 0 1.2 0 1.2 .1 1.055 .1 1.055 .03 .6725 .03 .6725 .1 .5275 .1 .5275 .03 .145 .03 .145 .1 0 .1|-.0725 .0725 0 0 1.2 0 1.2 .094 1.055 .094 1.055 .05 .6725 .05 .6725 .094 .5275 .094 .5275 .05 .145 .05 .145 .094 0 .094|-
sail pallet comb-left D@pallet-timber|.3 .4 0 0 1.2 0 1.2 .1 1.055 .1 1.055 .022 .6725 .022 .6725 .1 .5275 .1 .5275 .022 .145 .022 .145 .1 0 .1|.3 .4 0 0 1.2 0 1.2 .1 1.055 .1 1.055 .03 .6725 .03 .6725 .1 .5275 .1 .5275 .03 .145 .03 .145 .1 0 .1|.3 .4 0 0 1.2 0 1.2 .094 1.055 .094 1.055 .05 .6725 .05 .6725 .094 .5275 .094 .5275 .05 .145 .05 .145 .094 0 .094|-
sail pallet cross-board-rear H@pallet-timber|-.4 .4 0 .1 .145 .1 .145 .122 0 .122|-|-|-
sail pallet cross-board-middle H@pallet-timber|-.4 .4 .5275 .1 .6725 .1 .6725 .122 .5275 .122|-|-|-
sail pallet cross-board-front H@pallet-timber|-.4 .4 1.055 .1 1.2 .1 1.2 .122 1.055 .122|-|-|-
sail pallet deck-board-1 L@pallet-timber|-.4 -.255 0 .122 1.2 .122 1.2 .144 0 .144|-|-|-
sail pallet deck-board-2 H@pallet-timber|-.2138 -.1138 0 .122 1.2 .122 1.2 .144 0 .144|-|-|-
sail pallet deck-board-3 L@pallet-timber|-.0725 .0725 0 .122 1.2 .122 1.2 .144 0 .144|-|-|-
sail pallet deck-board-4 H@pallet-timber|.1138 .2138 0 .122 1.2 .122 1.2 .144 0 .144|-|-|-
sail pallet deck-board-5 L@pallet-timber|.255 .4 0 .122 1.2 .122 1.2 .144 0 .144|-|-|-
sail pallet deck H@pallet-timber|-|-.4 .4 0 .1 1.2 .1 1.2 .144 0 .144|-.4 .4 0 .094 1.2 .094 1.2 .144 0 .144|-.4 .4 0 0 1.2 0 1.2 .144 0 .144
sail pallet batten-rear D@pallet-timber|-.3 .3 .05 .144 .11 .144 .11 .184 .05 .184|-.3 .3 .05 .144 .11 .144 .11 .184 .05 .184|-|-
sail pallet batten-middle D@pallet-timber|-.3 .3 .32 .144 .38 .144 .38 .184 .32 .184|-.3 .3 .32 .144 .38 .144 .38 .184 .32 .184|-|-
sail pallet batten-front D@pallet-timber|-.3 .3 .59 .144 .65 .144 .65 .184 .59 .184|-.3 .3 .59 .144 .65 .144 .65 .184 .59 .184|-|-
sail stack stock-01 H|-.3 .3 .05 .184 .65 .184 .65 .228 .05 .228|-|-|-
sail stack stock-02 D|-.3 .3 .046 .228 .646 .228 .646 .272 .046 .272|-|-|-
sail stack stock-03 H|-.3 .3 .055 .272 .655 .272 .655 .316 .055 .316|-|-|-
sail stack stock-04 L|-.3 .3 .044 .316 .644 .316 .644 .36 .044 .36|-|-|-
sail stack stock-05 H|-.3 .3 .05 .36 .65 .36 .65 .404 .05 .404|-|-|-
sail stack stock-06 D|-.3 .3 .056 .404 .656 .404 .656 .448 .056 .448|-|-|-
sail stack stock-07 H|-.3 .3 .047 .448 .647 .448 .647 .492 .047 .492|-|-|-
sail stack stock-08 L|-.3 .3 .043 .492 .643 .492 .643 .536 .043 .536|-|-|-
sail stack stock-09 H|-.3 .3 .052 .536 .652 .536 .652 .58 .052 .58|-|-|-
sail stack stock-10 D|-.3 .3 .05 .58 .65 .58 .65 .624 .05 .624|-|-|-
sail stack stock-11 H|-.3 .3 .045 .624 .645 .624 .645 .668 .045 .668|-|-|-
sail stack stock-12 L|-.3 .3 .056 .668 .656 .668 .656 .712 .056 .712|-|-|-
sail stack stock-13 H|-.3 .3 .049 .712 .649 .712 .649 .756 .049 .756|-|-|-
sail stack stock-14 D|-.3 .3 .054 .756 .654 .756 .654 .8 .054 .8|-|-|-
sail stack stock-pair-1 D|-|-.3 .3 .05 .184 .65 .184 .65 .272 .05 .272|-|-
sail stack stock-pair-2 H|-|-.3 .3 .044 .272 .644 .272 .644 .36 .044 .36|-|-
sail stack stock-pair-3 D|-|-.3 .3 .056 .36 .656 .36 .656 .448 .056 .448|-|-
sail stack stock-pair-4 H|-|-.3 .3 .046 .448 .646 .448 .646 .536 .046 .536|-|-
sail stack stock-pair-5 D|-|-.3 .3 .055 .536 .655 .536 .655 .624 .055 .624|-|-
sail stack stock-pair-6 H|-|-.3 .3 .044 .624 .644 .624 .644 .712 .044 .712|-|-
sail stack stock-pair-7 D|-|-.3 .3 .053 .712 .653 .712 .653 .8 .053 .8|-|-
sail stack stock-block D|-|-|-.3 .3 .05 .144 .65 .144 .65 .8 .05 .8|-.3 .3 .05 .144 .65 .144 .65 .8 .05 .8
sail panel-1 panel-1-tray H|-.3 .3 .052 .8 .652 .8 .652 .8315 .052 .8315|-|-|-
slab panel-1 panel-1-tile V@carpet-worn|.0315 .044 0 -.3 .6 -.3 .6 .3 0 .3|-|-|-
sail panel-1 panel-1-plate H|-|-.3 .3 .052 .8 .652 .8 .652 .844 .052 .844|-.3 .3 .052 .8 .652 .8 .652 .844 .052 .844|-.3 .3 .052 .8 .652 .8 .652 .844 .052 .844
sail panel-2 panel-2-tray L|-.3 .3 .05 .844 .65 .844 .65 .8755 .05 .8755|-|-|-
slab panel-2 panel-2-tile V@carpet-worn|.0315 .044 0 -.3 .6 -.3 .6 .2 .5 .3 0 .3|-|-|-
sail panel-2 panel-2-plate V@carpet-worn|-|-.3 .3 .05 .844 .65 .844 .65 .888 .05 .888|-.3 .3 .05 .844 .65 .844 .65 .888 .05 .888|-.3 .3 .05 .844 .65 .844 .65 .888 .05 .888
sail panel-3 panel-3-tray H|-.3 .3 .054 .888 .654 .888 .654 .9195 .054 .9195|-|-|-
slab panel-3 panel-3-tile V@carpet-worn|.0315 .044 0 -.3 .6 -.3 .6 .3 0 .3|-|-|-
sail panel-3 panel-3-plate H|-|-.3 .3 .054 .888 .654 .888 .654 .932 .054 .932|-.3 .3 .054 .888 .654 .888 .654 .932 .054 .932|-.3 .3 .054 .888 .654 .888 .654 .932 .054 .932
sail panel-4 panel-4-tray L|-.3 .3 .048 .932 .648 .932 .648 .9635 .048 .9635|-|-|-
slab panel-4 panel-4-tile O@carpet-worn|.0315 .044 0 -.3 .6 -.3 .6 .3 0 .3|-|-|-
sail panel-4 panel-4-plate V@carpet-worn|-|-.3 .3 .048 .932 .648 .932 .648 .976 .048 .976|-.3 .3 .048 .932 .648 .932 .648 .976 .048 .976|-.3 .3 .048 .932 .648 .932 .648 .976 .048 .976
sail panel-5 panel-5-tray H|-.3 .3 .053 .976 .653 .976 .653 1.0075 .053 1.0075|-|-|-
slab panel-5 panel-5-tile V@carpet-worn|.0315 .044 0 -.3 .6 -.3 .6 .22 .52 .3 0 .3|-|-|-
sail panel-5 panel-5-plate H|-|-.3 .3 .053 .976 .653 .976 .653 1.02 .053 1.02|-.3 .3 .053 .976 .653 .976 .653 1.02 .053 1.02|-.3 .3 .053 .976 .653 .976 .653 1.02 .053 1.02
sail panel-6 panel-6-tray L|-.3 .3 .05 1.02 .65 1.02 .65 1.0515 .05 1.0515|-|-|-
slab panel-6 panel-6-tile V@carpet-worn|.0315 .044 0 -.3 .6 -.3 .6 .3 0 .3|-|-|-
sail panel-6 panel-6-plate V@carpet-worn|-|-.3 .3 .05 1.02 .65 1.02 .65 1.064 .05 1.064|-.3 .3 .05 1.02 .65 1.02 .65 1.064 .05 1.064|-.3 .3 .05 1.02 .65 1.02 .65 1.064 .05 1.064
slab panel-6 grommet-6 D|.044 .046 .46 .1034 .46 .1366 .4366 .16 .4034 .16 .38 .1366 .38 .1034 .4034 .08 .4366 .08|-|-|-
slab panel-3 grommet-3 D|.044 .046 .19 -.1166 .19 -.0834 .1666 -.06 .1334 -.06 .11 -.0834 .11 -.1166 .1334 -.14 .1666 -.14|-|-|-
sail crate crate-trough H@pallet-timber|-.3 .3 .75 .144 1.15 .144 1.15 .324 1.132 .324 1.132 .162 .768 .162 .768 .324 .75 .324|-.3 .3 .75 .144 1.15 .144 1.15 .324 1.12 .324 1.12 .174 .78 .174 .78 .324 .75 .324|-|-
sail crate crate-end-right L@pallet-timber|-.3 -.282 .768 .162 1.132 .162 1.132 .324 .768 .324|-.3 -.27 .78 .174 1.12 .174 1.12 .324 .78 .324|-|-
sail crate crate-end-left L@pallet-timber|.282 .3 .768 .162 1.132 .162 1.132 .324 .768 .324|.27 .3 .78 .174 1.12 .174 1.12 .324 .78 .324|-|-
sail crate crate-cleat-right D@pallet-timber|-.318 -.3 .85 .26 1.05 .26 1.05 .3 .85 .3|-|-|-
sail crate crate-cleat-left D@pallet-timber|.3 .318 .85 .26 1.05 .26 1.05 .3 .85 .3|-|-|-
sail crate crate-mass D@pallet-timber|-|-|-.3 .3 .75 .144 1.15 .144 1.15 .324 .75 .324|-.3 .3 .75 .144 1.15 .144 1.15 .324 .75 .324
turn pedestal-01 stem-01 O|1 0 .05 .03 .0125 .1875 .0125|-|-|-
cross pedestal-01 head-01 C|.1875 .2 -.045 -.045 .045 -.045 .045 .045 -.045 .045|-|-|-
cross pedestal-01 foot-01 O|-|0 .02 .05 -.0207 .05 .0207 .0207 .05 -.0207 .05 -.05 .0207 -.05 -.0207 -.0207 -.05 .0207 -.05|-|-
turn pedestal-01 post-01 C|-|1 .02 .0175 .2 .045|1 0 .05 .2 .04|1 0 .055 .2 .055
turn pedestal-02 stem-02 O|1 0 .05 .03 .0125 .1875 .0125|-|-|-
cross pedestal-02 head-02 C|.1875 .2 -.045 -.045 .045 -.045 .045 .045 -.045 .045|-|-|-
cross pedestal-02 foot-02 O|-|0 .02 .05 -.0207 .05 .0207 .0207 .05 -.0207 .05 -.05 .0207 -.05 -.0207 -.0207 -.05 .0207 -.05|-|-
turn pedestal-02 post-02 C|-|1 .02 .0175 .2 .045|1 0 .05 .2 .04|1 0 .055 .2 .055
turn pedestal-03 stem-03 O|1 0 .05 .03 .0125 .1875 .0125|-|-|-
cross pedestal-03 head-03 C|.1875 .2 -.045 -.045 .045 -.045 .045 .045 -.045 .045|-|-|-
cross pedestal-03 foot-03 O|-|0 .02 .05 -.0207 .05 .0207 .0207 .05 -.0207 .05 -.05 .0207 -.05 -.0207 -.0207 -.05 .0207 -.05|-|-
turn pedestal-03 post-03 C|-|1 .02 .0175 .2 .045|1 0 .05 .2 .04|1 0 .055 .2 .055
turn pedestal-04 stem-04 O|1 0 .05 .03 .0125 .1875 .0125|-|-|-
cross pedestal-04 head-04 C|.1875 .2 -.045 -.045 .045 -.045 .045 .045 -.045 .045|-|-|-
cross pedestal-04 foot-04 O|-|0 .02 .05 -.0207 .05 .0207 .0207 .05 -.0207 .05 -.05 .0207 -.05 -.0207 -.0207 -.05 .0207 -.05|-|-
turn pedestal-04 post-04 C|-|1 .02 .0175 .2 .045|1 0 .05 .2 .04|1 0 .055 .2 .055
turn pedestal-05 stem-05 O|1 0 .05 .03 .0125 .1875 .0125|-|-|-
cross pedestal-05 head-05 C|.1875 .2 -.045 -.045 .045 -.045 .045 .045 -.045 .045|-|-|-
cross pedestal-05 foot-05 O|-|0 .02 .05 -.0207 .05 .0207 .0207 .05 -.0207 .05 -.05 .0207 -.05 -.0207 -.0207 -.05 .0207 -.05|-|-
turn pedestal-05 post-05 C|-|1 .02 .0175 .2 .045|1 0 .05 .2 .04|1 0 .055 .2 .055
turn pedestal-06 stem-06 O|1 0 .05 .03 .0125 .1875 .0125|-|-|-
cross pedestal-06 head-06 C|.1875 .2 -.045 -.045 .045 -.045 .045 .045 -.045 .045|-|-|-
cross pedestal-06 foot-06 O|-|0 .02 .05 -.0207 .05 .0207 .0207 .05 -.0207 .05 -.05 .0207 -.05 -.0207 -.0207 -.05 .0207 -.05|-|-
turn pedestal-06 post-06 C|-|1 .02 .0175 .2 .045|1 0 .05 .2 .04|1 0 .055 .2 .055
turn pedestal-07 stem-07 O|1 0 .05 .03 .0125 .1875 .0125|-|-|-
cross pedestal-07 head-07 C|.1875 .2 -.045 -.045 .045 -.045 .045 .045 -.045 .045|-|-|-
cross pedestal-07 foot-07 O|-|0 .02 .05 -.0207 .05 .0207 .0207 .05 -.0207 .05 -.05 .0207 -.05 -.0207 -.0207 -.05 .0207 -.05|-|-
turn pedestal-07 post-07 C|-|1 .02 .0175 .2 .045|1 0 .05 .2 .04|1 0 .055 .2 .055
turn pedestal-08 stem-08 O|1 0 .05 .03 .0125 .1875 .0125|-|-|-
cross pedestal-08 head-08 C|.1875 .2 -.045 -.045 .045 -.045 .045 .045 -.045 .045|-|-|-
cross pedestal-08 foot-08 O|-|0 .02 .05 -.0207 .05 .0207 .0207 .05 -.0207 .05 -.05 .0207 -.05 -.0207 -.0207 -.05 .0207 -.05|-|-
turn pedestal-08 post-08 C|-|1 .02 .0175 .2 .045|1 0 .05 .2 .04|1 0 .055 .2 .055
turn pedestal-09 stem-09 O|1 0 .05 .03 .0125 .1875 .0125|-|-|-
cross pedestal-09 head-09 C|.1875 .2 -.045 -.045 .045 -.045 .045 .045 -.045 .045|-|-|-
cross pedestal-09 foot-09 O|-|0 .02 .05 -.0207 .05 .0207 .0207 .05 -.0207 .05 -.05 .0207 -.05 -.0207 -.0207 -.05 .0207 -.05|-|-
turn pedestal-09 post-09 C|-|1 .02 .0175 .2 .045|1 0 .05 .2 .04|1 0 .055 .2 .055
turn pedestal-10 stem-10 O|1 0 .05 .03 .0125 .1875 .0125|-|-|-
cross pedestal-10 head-10 C|.1875 .2 -.045 -.045 .045 -.045 .045 .045 -.045 .045|-|-|-
cross pedestal-10 foot-10 O|-|0 .02 .05 -.0207 .05 .0207 .0207 .05 -.0207 .05 -.05 .0207 -.05 -.0207 -.0207 -.05 .0207 -.05|-|-
turn pedestal-10 post-10 C|-|1 .02 .0175 .2 .045|1 0 .05 .2 .04|1 0 .055 .2 .055
turn pedestal-11 stem-11 O|1 0 .05 .03 .0125 .1875 .0125|-|-|-
cross pedestal-11 head-11 C|.1875 .2 -.045 -.045 .045 -.045 .045 .045 -.045 .045|-|-|-
cross pedestal-11 foot-11 O|-|0 .02 .05 -.0207 .05 .0207 .0207 .05 -.0207 .05 -.05 .0207 -.05 -.0207 -.0207 -.05 .0207 -.05|-|-
turn pedestal-11 post-11 C|-|1 .02 .0175 .2 .045|1 0 .05 .2 .04|1 0 .055 .2 .055
turn pedestal-12 stem-12 O|1 0 .05 .03 .0125 .1875 .0125|-|-|-
cross pedestal-12 head-12 C|.1875 .2 -.045 -.045 .045 -.045 .045 .045 -.045 .045|-|-|-
cross pedestal-12 foot-12 O|-|0 .02 .05 -.0207 .05 .0207 .0207 .05 -.0207 .05 -.05 .0207 -.05 -.0207 -.0207 -.05 .0207 -.05|-|-
turn pedestal-12 post-12 C|-|1 .02 .0175 .2 .045|1 0 .05 .2 .04|1 0 .055 .2 .055
cross strap-rear-top strap-rear-upper M@pet-strap|-.008 .008 0 -.311 .447 -.311 .447 .311 0 .311 0 .301 .441 .301 .441 -.301 0 -.301|-.0125 .0125 0 -.316 .449 -.316 .449 .316 0 .316 0 .301 .441 .301 .441 -.301 0 -.301|-.025 .025 0 -.316 .449 -.316 .449 .316 0 .316 0 .301 .441 .301 .441 -.301 0 -.301|-
cross pallet strap-rear-lower M@pet-strap|.207 .223 .48 -.311 .03 -.311 .03 .311 .48 .311 .48 .301 .04 .301 .04 -.301 .48 -.301|.2025 .2275 .48 -.316 .025 -.316 .025 .316 .48 .316 .48 .301 .04 .301 .04 -.301 .48 -.301|-|-
cross strap-front-top strap-front-upper M@pet-strap|-.008 .008 0 -.311 .447 -.311 .447 .311 0 .311 0 .301 .441 .301 .441 -.301 0 -.301|-.0125 .0125 0 -.316 .449 -.316 .449 .316 0 .316 0 .301 .441 .301 .441 -.301 0 -.301|-.025 .025 0 -.316 .449 -.316 .449 .316 0 .316 0 .301 .441 .301 .441 -.301 0 -.301|-
cross pallet strap-front-lower M@pet-strap|.477 .493 .48 -.311 .03 -.311 .03 .311 .48 .311 .48 .301 .04 .301 .04 -.301 .48 -.301|.4725 .4975 .48 -.316 .025 -.316 .025 .316 .48 .316 .48 .301 .04 .301 .04 -.301 .48 -.301|-|-
""")
s.finish(
    ["Twenty reclaimed raised floor panels stand strapped on a pallet beside a crate of twelve pedestals: a ragged stack of navy plates, the pedestal heads as a field of cyan lights.",
     "Zwanzig gebrauchte Doppelbodenplatten stehen umreift auf einer Palette neben einer Kiste mit zwölf Stützen: ein unruhiger Stapel marineblauer Platten, die Stützenköpfe als Feld zyanblauer Lichter.",
     "The tall stack of thin plates stepping a few millimetres in and out, visor tiles on the six loose panels at the top, two magenta straps round it; the low crate with the square heads standing above its rim; in the field the plates float on thin pedestals.",
     "Der hohe Stapel dünner Platten, die um Millimeter vor- und zurückspringen, Visierfliesen auf den sechs losen Platten oben, zwei magentafarbene Bänder darum; die niedrige Kiste mit den quadratischen Köpfen über dem Rand; im Feld schweben die Platten auf dünnen Stützen."],
    [["Every stock panel one plate with a bolder stacking offset; the six loose panels as tray and tile, the tile 12.5 mm, the worn one in holo, two cut carpet corners as 45° cuts of 100 mm; grommet holes as dark octagons on the tile; pedestals as cone foot, stem and square cyan head; straps 10 mm thick (6 mm over the top) as two U halves each; pallet as three combs, three cross boards and five deck boards.",
      "Jede Lagerplatte eine Platte mit kräftigerem Stapelversatz; die sechs losen Platten als Wanne und Fliese, die Fliese 12,5 mm, die abgetretene in Holo, zwei abgeschnittene Teppichecken als 45°-Schnitte von 100 mm; Kabellöcher als dunkle Achtecke auf der Fliese; Stützen als Kegelfuss, Schaft und quadratischer Zyankopf; Bänder 10 mm stark (6 mm über dem Stapel) in je zwei U-Hälften; Palette als drei Kämme, drei Querbretter und fünf Deckbretter.",
      "Carpet on the stock panels, worn patches, strap buckles, pedestal nuts and threads, nails.",
      "Teppich auf den Lagerplatten, abgetretene Stellen, Bandschlösser, Muttern und Gewinde der Stützen, Nägel."],
     ["Stock panels in seven pairs; each loose panel one plate, alternately hull and visor; crate as trough and two ends of 30 mm; each pedestal an octagonal foot under one flaring cyan funnel for stem and head; straps 25 mm wide and 15 mm thick (8 mm over the top); pallet as combs and one deck.",
      "Lagerplatten in sieben Paaren; jede lose Platte eine Platte, abwechselnd Rumpf und Visier; Kiste als Trog und zwei Stirnbretter von 30 mm; jede Stütze ein achteckiger Fuss unter einem sich weitenden Zyantrichter für Schaft und Kopf; Bänder 25 mm breit und 15 mm stark (8 mm über dem Stapel); Palette als Kämme und ein Deck.",
      "Tiles as own parts, cut corners, grommet holes, crate cleats, cross boards.",
      "Fliesen als eigene Teile, abgeschnittene Ecken, Kabellöcher, Kistenleisten, Querbretter."],
     ["Stock as one block down to the deck; six loose plates; crate as one mass; each pedestal one tapered cyan post; only the upper strap halves, 50 mm wide; pallet as deck on three combs with 50 mm base.",
      "Lager als ein Block bis aufs Deck; sechs lose Platten; Kiste als eine Masse; jede Stütze ein verjüngter Zyanpfosten; nur die oberen Bandhälften, 50 mm breit; Palette als Deck auf drei Kämmen mit 50 mm Sohle.",
      "Battens, lower strap halves, pedestal feet, crate hollow.",
      "Lagerhölzer, untere Bandhälften, Stützenfüsse, Kistenhohlraum."],
     ["Pallet, stock and crate as three blocks; six loose plates of true 44 mm, alternately hull and visor; twelve cyan posts of 110 mm.",
      "Palette, Lager und Kiste als drei Blöcke; sechs lose Platten in wahren 44 mm, abwechselnd Rumpf und Visier; zwölf Zyanpfosten von 110 mm.",
      "Straps, pallet openings, every trace but the stepping of the loose plates.",
      "Bänder, Palettenöffnungen, alle Spuren ausser dem Versatz der losen Platten."]])
fine_lines(s, {100: 0.12, 200: 0.08, 500: 0.04}, {500: 0.08})
paint_order(s)
