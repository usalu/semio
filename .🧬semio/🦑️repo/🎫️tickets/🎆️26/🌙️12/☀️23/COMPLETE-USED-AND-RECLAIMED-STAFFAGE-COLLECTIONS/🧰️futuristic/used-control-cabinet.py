"""🗄️ A building automation control cabinet waits on a pallet: tall navy slab on a dark plinth, the touch screen its cyan light, the isolator handle magenta, five chopped cable stubs on the roof.

See ../styles-brief.md and ../style-notes-futuristic.md.
"""
import sys
from pathlib import Path
K = next(p for p in Path(__file__).resolve().parents if (p / "slot.py").is_file())
sys.path.insert(0, str(K.parents[2] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️futuristic"))
from plant_studio import Plant
from fine_lines import fine_lines
from paint_order import paint_order

s = Plant("used-control-cabinet", "painted-steel", "polymer", "🧱️components")
s.cut("""
cross pallet skid-a D@softwood|-.3 -.2 0 -.39 .01 -.4 .022 -.4 .022 .4 .01 .4 0 .39|-.3 -.2 0 -.4 .025 -.4 .025 .4 0 .4|-|-
cross pallet skid-b D@softwood|-.05 .05 0 -.39 .01 -.4 .022 -.4 .022 .4 .01 .4 0 .39|-.05 .05 0 -.4 .025 -.4 .025 .4 0 .4|-|-
cross pallet skid-c D@softwood|.2 .3 0 -.39 .01 -.4 .022 -.4 .022 .4 .01 .4 0 .39|.2 .3 0 -.4 .025 -.4 .025 .4 0 .4|-|-
facet pallet bearer-near H@softwood|-.4 -.3 -.3 .022 -.2 .022 -.2 .1 -.05 .1 -.05 .022 .05 .022 .05 .1 .2 .1 .2 .022 .3 .022 .3 .122 -.3 .122|-.4 -.3 -.3 .025 -.2 .025 -.2 .095 -.05 .095 -.05 .025 .05 .025 .05 .095 .2 .095 .2 .025 .3 .025 .3 .12 -.3 .12|-.4 -.3 -.3 0 -.2 0 -.2 .09 -.05 .09 -.05 0 .05 0 .05 .09 .2 .09 .2 0 .3 0 .3 .1 -.3 .1|-
facet pallet bearer-mid H@softwood|-.05 .05 -.3 .022 -.2 .022 -.2 .1 -.05 .1 -.05 .022 .05 .022 .05 .1 .2 .1 .2 .022 .3 .022 .3 .122 -.3 .122|-.05 .05 -.3 .025 -.2 .025 -.2 .095 -.05 .095 -.05 .025 .05 .025 .05 .095 .2 .095 .2 .025 .3 .025 .3 .12 -.3 .12|-.05 .05 -.3 0 -.2 0 -.2 .09 -.05 .09 -.05 0 .05 0 .05 .09 .2 .09 .2 0 .3 0 .3 .1 -.3 .1|-
facet pallet bearer-far H@softwood|.3 .4 -.3 .022 -.2 .022 -.2 .1 -.05 .1 -.05 .022 .05 .022 .05 .1 .2 .1 .2 .022 .3 .022 .3 .122 -.3 .122|.3 .4 -.3 .025 -.2 .025 -.2 .095 -.05 .095 -.05 .025 .05 .025 .05 .095 .2 .095 .2 .025 .3 .025 .3 .12 -.3 .12|.3 .4 -.3 0 -.2 0 -.2 .09 -.05 .09 -.05 0 .05 0 .05 .09 .2 .09 .2 0 .3 0 .3 .1 -.3 .1|-
cross pallet deck-board-0 L@softwood|-.3 -.2 .122 -.4 .134 -.4 .144 -.39 .144 .39 .134 .4 .122 .4|-|-|-
cross pallet deck-board-1 H@softwood|-.175 -.075 .122 -.4 .134 -.4 .144 -.39 .144 .39 .134 .4 .122 .4|-|-|-
cross pallet deck-board-2 L@softwood|-.05 .05 .122 -.4 .134 -.4 .144 -.39 .144 .39 .134 .4 .122 .4|-|-|-
cross pallet deck-board-3 H@softwood|.075 .175 .122 -.4 .134 -.4 .144 -.39 .144 .39 .134 .4 .122 .4|-|-|-
cross pallet deck-board-4 L@softwood|.2 .3 .122 -.4 .134 -.4 .144 -.39 .144 .39 .134 .4 .122 .4|-|-|-
cross pallet deck L@softwood|-|-.3 .3 .12 -.4 .144 -.4 .144 .4 .12 .4|-.3 .3 .1 -.4 .124 -.4 .144 -.38 .144 .38 .124 .4 .1 .4|-
facet pallet pallet-glyph H@softwood|-|-|-|-.4 .4 -.3 0 -.175 0 -.175 .1 -.0625 .1 -.0625 0 .0625 0 .0625 .1 .175 .1 .175 0 .3 0 .3 .144 -.3 .144
facet pallet chock-front O@softwood|-.38 .38 .15 .144 .19 .144 .19 .164 .17 .184 .15 .184|-.38 .38 .15 .144 .19 .144 .19 .16 .165 .184 .15 .184|-.38 .38 .15 .144 .2 .144 .2 .154 .17 .184 .15 .184|-
facet pallet chock-back O@softwood|-.38 .38 -.19 .144 -.15 .144 -.15 .184 -.17 .184 -.19 .164|-.38 .38 -.19 .144 -.15 .144 -.15 .184 -.165 .184 -.19 .16|-.38 .38 -.2 .144 -.15 .144 -.15 .184 -.17 .184 -.2 .154|-
facet cabinet plinth D@plinth-steel|-.4 .4 -.15 0 .135 0 .15 .015 .15 .1 -.15 .1|-.4 .4 -.15 0 .13 0 .15 .02 .15 .1 -.15 .1|-.4 .4 -.15 0 .11 0 .15 .04 .15 .1 -.15 .1|-.4 .4 -.15 0 .15 0 .15 .12 -.15 .12
cross cabinet plinth-chip O@galvanised-steel|.15 .152 .02 -.36 .06 -.36 .06 -.33 .045 -.32 .02 -.32|-|-|-
facet cabinet side-right H|-.4 -.38 -.15 .1 .125 .1 .125 1.9 -.15 1.9|-.4 -.375 -.15 .1 .125 .1 .125 1.9 -.15 1.9|-.4 -.35 -.15 .1 .12 .1 .12 1.9 -.15 1.9|-
facet cabinet side-left H|.38 .4 -.15 .1 .125 .1 .125 1.9 -.15 1.9|.375 .4 -.15 .1 .125 .1 .125 1.9 -.15 1.9|.35 .4 -.15 .1 .12 .1 .12 1.9 -.15 1.9|-
slab cabinet roof L|1.88 1.9 -.15 -.38 .125 -.38 .125 .38 -.15 .38|1.875 1.9 -.15 -.375 .125 -.375 .125 .375 -.15 .375|1.85 1.9 -.15 -.35 .12 -.35 .12 .35 -.15 .35|-
slab cabinet floor D|.1 .12 -.15 -.38 .125 -.38 .125 .38 -.15 .38|-|-|-
cross cabinet back-panel D|-.15 -.135 .12 -.38 1.88 -.38 1.88 .38 .12 .38|-.15 -.117 .1 -.375 1.875 -.375 1.875 .375 .1 .375|-.15 -.117 .1 -.35 1.85 -.35 1.85 .35 .1 .35|-
facet cabinet cabinet-block H|-|-|-|-.4 .4 -.15 .12 .1 .12 .1 1.9 -.11 1.9 -.15 1.86
facet cabinet side-scuff-0 O@painted-steel|-.402 -.4 -.09 .445 .02 .425 .02 .455 -.09 .475|-|-|-
facet cabinet side-scuff-1 O@painted-steel|-.402 -.4 -.06 .39 .05 .37 .05 .4 -.06 .42|-|-|-
slab cabinet gland-0 O@polyamide|1.9 1.925 -.054 -.2068 -.054 -.1932 -.0637 -.1835 -.0773 -.1835 -.087 -.1932 -.087 -.2068 -.0773 -.2165 -.0637 -.2165|1.9 1.96 -.053 -.2072 -.053 -.1928 -.0633 -.1825 -.0777 -.1825 -.088 -.1928 -.088 -.2072 -.0777 -.2175 -.0633 -.2175|-|-
slab cabinet cable-stub-0 D@pvc-cable|1.925 1.96 -.0635 -.2029 -.0635 -.1971 -.0676 -.193 -.0734 -.193 -.0775 -.1971 -.0775 -.2029 -.0734 -.207 -.0676 -.207|-|-|-
slab cabinet gland-1 O@polyamide|1.9 1.925 -.054 -.1068 -.054 -.0932 -.0637 -.0835 -.0773 -.0835 -.087 -.0932 -.087 -.1068 -.0773 -.1165 -.0637 -.1165|1.9 1.96 -.053 -.1072 -.053 -.0928 -.0633 -.0825 -.0777 -.0825 -.088 -.0928 -.088 -.1072 -.0777 -.1175 -.0633 -.1175|-|-
slab cabinet cable-stub-1 D@pvc-cable|1.925 1.96 -.0635 -.1029 -.0635 -.0971 -.0676 -.093 -.0734 -.093 -.0775 -.0971 -.0775 -.1029 -.0734 -.107 -.0676 -.107|-|-|-
slab cabinet gland-2 O@polyamide|1.9 1.925 -.054 -.0068 -.054 .0068 -.0637 .0165 -.0773 .0165 -.087 .0068 -.087 -.0068 -.0773 -.0165 -.0637 -.0165|1.9 1.96 -.053 -.0072 -.053 .0072 -.0633 .0175 -.0777 .0175 -.088 .0072 -.088 -.0072 -.0777 -.0175 -.0633 -.0175|-|-
slab cabinet cable-stub-2 D@pvc-cable|1.925 1.96 -.0635 -.0029 -.0635 .0029 -.0676 .007 -.0734 .007 -.0775 .0029 -.0775 -.0029 -.0734 -.007 -.0676 -.007|-|-|-
slab cabinet gland-3 O@polyamide|1.9 1.925 -.054 .0932 -.054 .1068 -.0637 .1165 -.0773 .1165 -.087 .1068 -.087 .0932 -.0773 .0835 -.0637 .0835|1.9 1.96 -.053 .0928 -.053 .1072 -.0633 .1175 -.0777 .1175 -.088 .1072 -.088 .0928 -.0777 .0825 -.0633 .0825|-|-
slab cabinet cable-stub-3 D@pvc-cable|1.925 1.96 -.0635 .0971 -.0635 .1029 -.0676 .107 -.0734 .107 -.0775 .1029 -.0775 .0971 -.0734 .093 -.0676 .093|-|-|-
slab cabinet gland-4 O@polyamide|1.9 1.925 -.054 .1932 -.054 .2068 -.0637 .2165 -.0773 .2165 -.087 .2068 -.087 .1932 -.0773 .1835 -.0637 .1835|1.9 1.96 -.053 .1928 -.053 .2072 -.0633 .2175 -.0777 .2175 -.088 .2072 -.088 .1928 -.0777 .1825 -.0633 .1825|-|-
slab cabinet cable-stub-4 D@pvc-cable|1.925 1.96 -.0635 .1971 -.0635 .2029 -.0676 .207 -.0734 .207 -.0775 .2029 -.0775 .1971 -.0734 .193 -.0676 .193|-|-|-
slab door-face lamp-0 C@polymer|-.012 0 1.315 -.4912 1.315 -.4788 1.3062 -.47 1.2938 -.47 1.285 -.4788 1.285 -.4912 1.2938 -.5 1.3062 -.5|-|-|-
slab door-face label-ghost-0 H@painted-steel|-.002 0 1.238 -.507 1.262 -.507 1.262 -.463 1.238 -.463|-|-|-
slab door-face lamp-1 C@polymer|-.012 0 1.315 -.4412 1.315 -.4288 1.3062 -.42 1.2938 -.42 1.285 -.4288 1.285 -.4412 1.2938 -.45 1.3062 -.45|-|-|-
slab door-face label-ghost-1 H@painted-steel|-.002 0 1.238 -.457 1.262 -.457 1.262 -.413 1.238 -.413|-|-|-
slab door-face lamp-2 C@polymer|-.012 0 1.315 -.3912 1.315 -.3788 1.3062 -.37 1.2938 -.37 1.285 -.3788 1.285 -.3912 1.2938 -.4 1.3062 -.4|-|-|-
slab door-face label-ghost-2 H@painted-steel|-.002 0 1.238 -.407 1.262 -.407 1.262 -.363 1.238 -.363|-|-|-
slab cabinet gland-row O@polyamide|-|-|1.9 1.96 -.095 -.21 -.075 -.23 -.045 -.23 -.045 .23 -.075 .23 -.095 .21|1.9 1.96 -.108 -.23 -.033 -.23 -.033 .23 -.108 .23
facet cabinet eyebolt-0 O@galvanised-steel|.355 .365 .066 1.9 .104 1.9 .104 1.925 .092 1.939 .078 1.939 .066 1.925|.345 .37 .065 1.9 .105 1.9 .095 1.939 .075 1.939|-|-
facet cabinet eyebolt-1 O@galvanised-steel|-.365 -.355 .066 1.9 .104 1.9 .104 1.925 .092 1.939 .078 1.939 .066 1.925|-.37 -.345 .065 1.9 .105 1.9 .095 1.939 .075 1.939|-|-
facet cabinet eyebolt-2 O@galvanised-steel|.355 .365 -.104 1.9 -.066 1.9 -.066 1.925 -.078 1.939 -.092 1.939 -.104 1.925|.345 .37 -.105 1.9 -.065 1.9 -.075 1.939 -.095 1.939|-|-
facet cabinet eyebolt-3 O@galvanised-steel|-.365 -.355 -.104 1.9 -.066 1.9 -.066 1.925 -.078 1.939 -.092 1.939 -.104 1.925|-.37 -.345 -.105 1.9 -.065 1.9 -.075 1.939 -.095 1.939|-|-
cross cabinet mounting-plate O@galvanised-steel|-.135 -.117 .15 -.32 .18 -.35 1.82 -.35 1.85 -.32 1.85 .32 1.82 .35 .18 .35 .15 .32|-|-|-
cross cabinet duct-comb H@pvc-duct|-.117 -.057 .2 .35 1.82 .35 1.82 -.31 1.78 -.31 1.78 .31 1.56 .31 1.56 -.31 1.52 -.31 1.52 .31 1.3 .31 1.3 -.31 1.26 -.31 1.26 .31 1.04 .31 1.04 -.31 1 -.31 1 .31 .78 .31 .78 -.31 .74 -.31 .74 .31 .5 .31 .5 -.31 .46 -.31 .46 .31 .24 .31 .24 -.31 .2 -.31|-.117 -.057 .2 .35 1.82 .35 1.82 -.31 1.78 -.31 1.78 .31 1.56 .31 1.56 -.31 1.52 -.31 1.52 .31 1.3 .31 1.3 -.31 1.26 -.31 1.26 .31 1.04 .31 1.04 -.31 1 -.31 1 .31 .78 .31 .78 -.31 .74 -.31 .74 .31 .5 .31 .5 -.31 .46 -.31 .46 .31 .24 .31 .24 -.31 .2 -.31|-.117 -.057 .2 .35 1.82 .35 1.82 -.3 1.77 -.3 1.77 .3 1.29 .3 1.29 -.3 1.24 -.3 1.24 .3 .77 .3 .77 -.3 .72 -.3 .72 .3 .25 .3 .25 -.3 .2 -.3|-
cross cabinet duct-right H@pvc-duct|-.117 -.057 .2 -.35 1.82 -.35 1.82 -.31 .2 -.31|-.117 -.057 .2 -.35 1.82 -.35 1.82 -.31 .2 -.31|-.117 -.057 .2 -.35 1.82 -.35 1.82 -.3 .2 -.3|-
cross cabinet terminals-lower O|-.117 -.065 .327 -.29 .372 -.29 .372 .29 .327 .29|-.117 -.065 .325 -.29 .375 -.29 .375 .29 .325 .29|-.117 -.06 .325 -.29 .375 -.29 .375 .29 .325 .29|-
cross cabinet terminals-upper O|-.117 -.065 .598 -.29 .642 -.29 .642 .29 .598 .29|-.117 -.065 .595 -.29 .645 -.29 .645 .29 .595 .29|-.117 -.06 .595 -.29 .645 -.29 .645 .29 .595 .29|-
cross cabinet io-comb L|-.117 -.05 .84 -.29 .94 -.29 .94 -.23 .87 -.23 .87 -.1925 .94 -.1925 .94 -.1325 .87 -.1325 .87 -.095 .94 -.095 .94 -.035 .87 -.035 .87 .0025 .94 .0025 .94 .0625 .87 .0625 .87 .1 .94 .1 .94 .16 .84 .16|-.117 -.05 .84 -.29 .92 -.29 .94 -.27 .94 .14 .92 .16 .84 .16|-.117 -.05 .84 -.29 .94 -.29 .94 .29 .84 .29|-
cross cabinet coupling-relays H|-.117 -.04 .85 .18 .93 .18 .93 .29 .85 .29|-.117 -.04 .85 .18 .93 .18 .93 .29 .85 .29|-|-
cross cabinet controller-0 L|-.117 -.045 1.095 -.29 1.185 -.29 1.205 -.27 1.205 -.13 1.185 -.11 1.095 -.11|-.117 -.045 1.095 -.29 1.18 -.29 1.205 -.265 1.205 -.135 1.18 -.11 1.095 -.11|-|-
cross cabinet controller-1 L|-.117 -.045 1.095 -.09 1.185 -.09 1.205 -.07 1.205 .07 1.185 .09 1.095 .09|-.117 -.045 1.095 -.09 1.18 -.09 1.205 -.065 1.205 .065 1.18 .09 1.095 .09|-|-
cross cabinet controller-2 L|-.117 -.045 1.095 .11 1.185 .11 1.205 .13 1.205 .27 1.185 .29 1.095 .29|-.117 -.045 1.095 .11 1.18 .11 1.205 .135 1.205 .265 1.18 .29 1.095 .29|-|-
cross cabinet controller-band L|-|-|-.117 -.045 1.095 -.29 1.205 -.29 1.205 .29 1.095 .29|-
cross cabinet status-0 C|-.045 -.043 1.15 -.25 1.18 -.25 1.18 -.15 1.15 -.15|-|-|-
cross cabinet status-1 C|-.045 -.043 1.15 -.05 1.18 -.05 1.18 .05 1.15 .05|-|-|-
cross cabinet status-2 C|-.045 -.043 1.15 .15 1.18 .15 1.18 .25 1.15 .25|-|-|-
cross cabinet transformer D@transformer-core|-.117 .003 1.345 .14 1.455 .14 1.475 .16 1.475 .27 1.455 .29 1.345 .29|-.117 .003 1.345 .14 1.45 .14 1.475 .165 1.475 .265 1.45 .29 1.345 .29|-.117 0 1.345 .06 1.475 .06 1.475 .29 1.345 .29|-
cross cabinet power-supply-unit H|-.117 0 1.347 .06 1.472 .06 1.472 .12 1.347 .12|-.117 0 1.347 .06 1.472 .06 1.472 .12 1.347 .12|-|-
cross cabinet fuse-terminals O|-.117 -.05 1.375 -.28 1.445 -.28 1.445 0 1.375 0|-.117 -.05 1.375 -.28 1.445 -.28 1.445 0 1.375 0|-|-
cross cabinet main-switch H|-.117 -.04 1.625 -.3 1.715 -.3 1.715 -.23 1.625 -.23|-|-|-
cross cabinet residual-current-device L|-.117 -.04 1.625 -.21 1.715 -.21 1.715 -.138 1.625 -.138|-|-|-
cross cabinet circuit-breakers H|-.117 -.04 1.625 -.12 1.715 -.12 1.715 .024 1.625 .024|-|-|-
cross cabinet contactors L|-.117 -.03 1.63 .05 1.71 .05 1.71 .14 1.63 .14|-|-|-
cross cabinet fuse-holders H|-.117 -.04 1.625 .16 1.715 .16 1.715 .214 1.625 .214|-|-|-
cross cabinet switch-row H|-|-.117 -.04 1.625 -.3 1.715 -.3 1.715 .024 1.625 .024|-.117 -.04 1.62 -.3 1.72 -.3 1.72 .214 1.62 .214|-
cross cabinet contactor-row L|-|-.117 -.034 1.625 .05 1.715 .05 1.715 .214 1.625 .214|-|-
slab door door-leaf L|0 .025 0 -.78 .02 -.8 1.78 -.8 1.8 -.78 1.8 -.02 1.78 0 .02 0 0 -.02|0 .025 0 -.78 .02 -.8 1.78 -.8 1.8 -.78 1.8 -.02 1.78 0 .02 0 0 -.02|0 .03 0 -.76 .04 -.8 1.76 -.8 1.8 -.76 1.8 -.04 1.76 0 .04 0 0 -.04|0 .05 .02 -.8 1.38 -.8 1.38 0 .02 0
slab door door-head L|-|-|-|0 .05 1.54 -.8 1.8 -.8 1.8 0 1.54 0
slab door-face touch-panel D|-.012 0 1.4 -.485 1.415 -.5 1.525 -.5 1.54 -.485 1.54 -.315 1.525 -.3 1.415 -.3 1.4 -.315|-.012 0 1.39 -.49 1.41 -.51 1.53 -.51 1.55 -.49 1.55 -.31 1.53 -.29 1.41 -.29 1.39 -.31|-|-
slab door-face touch-screen C|-.014 -.012 1.424 -.478 1.516 -.478 1.516 -.322 1.424 -.322|-.022 -.012 1.42 -.48 1.52 -.48 1.52 -.32 1.42 -.32|-.03 0 1.37 -.5 1.53 -.5 1.53 -.3 1.37 -.3|0 .05 1.38 -.8 1.54 -.8 1.54 0 1.38 0
slab door-face lamp-strip C|-|-.012 0 1.285 -.5 1.315 -.5 1.315 -.37 1.285 -.37|-|-
slab door-face label-ghost-plant H@painted-steel|-.002 0 1.64 -.505 1.68 -.505 1.68 -.355 1.64 -.355|-.008 0 1.63 -.505 1.69 -.505 1.69 -.355 1.63 -.355|-|-
slab door-face rivet-hole-0 D@painted-steel|-.004 -.002 1.653 -.477 1.667 -.477 1.667 -.463 1.653 -.463|-|-|-
slab door-face rivet-hole-1 D@painted-steel|-.004 -.002 1.653 -.397 1.667 -.397 1.667 -.383 1.653 -.383|-|-|-
slab door-face isolator-plate D|-.012 0 1.55 -.69 1.56 -.7 1.61 -.7 1.62 -.69 1.62 -.64 1.61 -.63 1.56 -.63 1.55 -.64|-.012 0 1.55 -.69 1.56 -.7 1.61 -.7 1.62 -.69 1.62 -.64 1.61 -.63 1.56 -.63 1.55 -.64|-|-
slab door-face isolator-knob M|-.033 -.012 1.56 -.665 1.568 -.675 1.602 -.675 1.61 -.665 1.602 -.655 1.568 -.655|-.045 -.012 1.555 -.665 1.57 -.68 1.6 -.68 1.615 -.665 1.6 -.65 1.57 -.65|-.045 0 1.55 -.68 1.57 -.7 1.6 -.7 1.62 -.68 1.62 -.65 1.6 -.63 1.57 -.63 1.55 -.65|-
slab door-face swing-handle D|-.02 0 .83 -.765 .84 -.775 .97 -.775 .98 -.765 .98 -.755 .97 -.745 .84 -.745 .83 -.755|-.02 0 .83 -.765 .84 -.775 .97 -.775 .98 -.765 .98 -.755 .97 -.745 .84 -.745 .83 -.755|-.03 0 .83 -.79 .98 -.79 .98 -.74 .83 -.74|-
slab door-inside document-pocket O|.025 .055 .82 -.55 1.12 -.55 1.15 -.52 1.15 -.28 1.12 -.25 .82 -.25|.025 .055 .82 -.55 1.11 -.55 1.15 -.51 1.15 -.29 1.11 -.25 .82 -.25|-|-
""")
s.finish(
    ["A used building automation cabinet stands on a pallet: a tall shallow navy slab on a dark plinth, its touch screen the one cyan light, the isolator handle magenta, five chopped cable stubs in a row on the roof.",
     "Ein gebrauchter MSR-Schaltschrank steht auf einer Palette: eine hohe, flache dunkelblaue Scheibe auf dunklem Sockel, der Touchscreen das eine Zyanlicht, der Hauptschaltergriff magenta, fünf gekappte Kabelstummel in einer Reihe auf dem Dach.",
     "0.8 m wide, 0.3 m deep and 1.9 m high on a 144 mm pallet; the pale door leaf with cut corners carries panel, three lamps, isolator top right and the long handle; behind it the ordered rows between a comb of ducts.",
     "0,8 m breit, 0,3 m tief und 1,9 m hoch auf einer 144-mm-Palette; das helle Türblatt mit gekappten Ecken trägt Panel, drei Leuchten, Hauptschalter oben rechts und den langen Griff; dahinter die geordneten Reihen zwischen einem Kamm aus Kanälen."],
    [["Pallet as three skids, three bearer combs (cross board and its three blocks in one plate) and five deck boards; cabinet as two sides of 20 mm, roof, floor and back; ducts as one comb and one upright; I/O modules as one comb of five teeth, controllers and transformer with cut corners and a status light each; glands and stubs as octagons, eyes as lugs; label ghosts as darker plates, rivet holes as dark nodes, scuffs as two slanted holo plates, plinth chip as a holo facet.",
      "Palette als drei Kufen, drei Trägerkämme (Querbrett und seine drei Klötze in einer Platte) und fünf Deckbretter; Schrank als zwei Seiten von 20 mm, Dach, Boden und Rückwand; Kanäle als ein Kamm und ein Steher; E/A-Module als ein Kamm mit fünf Zähnen, Regler und Trafo mit gekappten Ecken und je einem Statuslicht; Verschraubungen und Stummel als Achtecke, Ösen als Laschen; Schildschatten als dunklere Platten, Nietlöcher als dunkle Knoten, Schrammen als zwei schräge Holo-Platten, Sockelabplatzer als Holo-Facette.",
      "DIN rails and plate rails, single terminals and breaker poles, door seal and hinges, nails of the chocks.",
      "Hutschienen und Plattenschienen, einzelne Klemmen und Schalterpole, Türdichtung und Scharniere, Nägel der Keile."],
     ["Deck one panel, skids 25 mm; walls 25 mm, back and mounting plate one sheet; gland and stub one octagonal post; switchgear in two rows, I/O one bar with cut corners; lamps one cyan strip of 30 mm, screen 10 mm proud, isolator handle 30 mm wide, plant label ghost 60 mm high.",
      "Deck eine Platte, Kufen 25 mm; Wände 25 mm, Rückwand und Montageplatte ein Blech; Verschraubung und Stummel ein achteckiger Pfosten; Schaltgeräte in zwei Reihen, E/A ein Stab mit gekappten Ecken; Leuchten ein Zyanstreifen von 30 mm, Bildschirm 10 mm vorstehend, Schaltergriff 30 mm breit, Anlagenschildschatten 60 mm hoch.",
      "Floor sheet, status lights, scuffs, plinth chip, rivet holes, small label ghosts.",
      "Bodenblech, Statuslichter, Schrammen, Sockelabplatzer, Nietlöcher, kleine Schildschatten."],
     ["Pallet as three bearer combs under one deck with wedge chocks of 50 mm; walls and roof 50 mm; glands one bar of 50 mm; duct comb with four rungs, devices as six bands and blocks; door with 40 mm corner facets, screen as a cyan plate 30 mm proud, isolator a magenta node of 70 mm, handle 50 mm.",
      "Palette als drei Trägerkämme unter einem Deck mit Keilen von 50 mm; Wände und Dach 50 mm; Verschraubungen ein Stab von 50 mm; Kanalkamm mit vier Sprossen, Geräte als sechs Bänder und Blöcke; Tür mit 40-mm-Eckfacetten, Bildschirm als Zyanplatte 30 mm vorstehend, Hauptschalter ein Magentaknoten von 70 mm, Griff 50 mm.",
      "Skids, eyes, panel frame, lamps, label ghosts, document pocket, relays and power supply as single parts.",
      "Kufen, Ösen, Panelrahmen, Leuchten, Schildschatten, Dokumententasche, Relais und Netzteil als Einzelteile."],
     ["Pallet one plate with three runners of 125 mm, plinth 120 mm, cabinet one block with a cut rear roof edge, gland bar of 75 mm; the door is 50 mm thick and the touch screen its full-width cyan band of 160 mm between leaf and head plate.",
      "Palette eine Platte mit drei Kufen von 125 mm, Sockel 120 mm, Schrank ein Block mit gekappter hinterer Dachkante, Verschraubungsstab von 75 mm; die Tür ist 50 mm dick und der Touchscreen ihr durchgehendes Zyanband von 160 mm zwischen Blatt und Kopfplatte.",
      "Interior, chocks, isolator, handle.",
      "Innenleben, Keile, Hauptschalter, Griff."]])
fine_lines(s, {200: 0.1, 500: 0.05}, {500: 0.08})
paint_order(s)
