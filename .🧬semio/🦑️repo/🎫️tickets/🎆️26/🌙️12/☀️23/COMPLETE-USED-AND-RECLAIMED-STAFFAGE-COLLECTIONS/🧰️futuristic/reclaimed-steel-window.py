"""🏭 A factory window of glazing bars leans in its rack: navy grid over holo panes, the centre-pivot vent as the cyan light, one bay empty, the flame-cut lug in magenta.

See ../styles-brief.md and ../style-notes-futuristic.md.
"""
import sys
from pathlib import Path
K = next(p for p in Path(__file__).resolve().parents if (p / "slot.py").is_file())
sys.path.insert(0, str(K.parents[2] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️futuristic"))
from plant_studio import Plant
from fine_lines import fine_lines
from paint_order import paint_order

s = Plant("reclaimed-steel-window", "rusted-window-steel", "sheet-glass", "🧱️components")
s.cut("""
cross rack runner-a D@rack-steel|.41 .49 0 -.18 0 .78 .02 .8 .08 .8 .08 -.2 .02 -.2|-|-|-
cross rack runner-b D@rack-steel|1.51 1.59 0 -.18 0 .78 .02 .8 .08 .8 .08 -.2 .02 -.2|-|-|-
cross rack post-a H@rack-steel|.425 .475 .08 .0105 2.15 .1916 2.15 .2418 .08 .0607|-|-|-
cross rack post-b H@rack-steel|1.525 1.575 .08 .0105 2.15 .1916 2.15 .2418 .08 .0607|-|-|-
cross rack trestle-a H@rack-steel|-|.41 .49 0 -.18 0 .78 .02 .8 .08 .8 .08 .0607 2.15 .2418 2.15 .1916 .08 .0105 .08 -.2 .02 -.2|.41 .49 0 -.2 0 .8 .08 .8 .08 .0607 2.15 .2418 2.15 .1916 .08 .0105 .08 -.2|.4 .5 0 -.2 0 .8 .08 .8 .08 .0858 2.15 .2669 2.15 .1916 .16 .0175 .16 -.19 .08 -.19 .08 -.2
cross rack trestle-b H@rack-steel|-|1.51 1.59 0 -.18 0 .78 .02 .8 .08 .8 .08 .0607 2.15 .2418 2.15 .1916 .08 .0105 .08 -.2 .02 -.2|1.51 1.59 0 -.2 0 .8 .08 .8 .08 .0607 2.15 .2418 2.15 .1916 .08 .0105 .08 -.2|1.5 1.6 0 -.2 0 .8 .08 .8 .08 .0858 2.15 .2669 2.15 .1916 .16 .0175 .16 -.19 .08 -.19 .08 -.2
cross rack strut-a L@rack-steel|.43 .47 .08 .7 .08 .745 1.5 .1849 1.455 .181|.43 .47 .08 .7 .08 .745 1.5 .1849 1.455 .181|.425 .475 .08 .695 .08 .745 1.5 .1849 1.45 .1806|.4 .5 .08 .67 .08 .76 1.56 .2153 1.38 .2015
cross rack strut-b L@rack-steel|1.53 1.57 .08 .7 .08 .745 1.5 .1849 1.455 .181|1.53 1.57 .08 .7 .08 .745 1.5 .1849 1.455 .181|1.525 1.575 .08 .695 .08 .745 1.5 .1849 1.45 .1806|1.5 1.6 .08 .67 .08 .76 1.56 .2153 1.38 .2015
cross rack mid-rail D@rack-steel|.475 1.525 1.55 .1514 1.56 .1414 1.59 .1414 1.6 .1514 1.6 .1814 1.59 .1914 1.56 .1914 1.55 .1814|.49 1.51 1.55 .1414 1.6 .1414 1.6 .1914 1.55 .1914|-|-
cross rack tie-front D@rack-steel|.49 1.51 0 -.125 0 -.075 .04 -.075 .05 -.085 .05 -.115 .04 -.125|.49 1.51 0 -.125 0 -.075 .05 -.075 .05 -.125|.49 1.51 0 -.125 0 -.075 .05 -.075 .05 -.125|.5 1.5 0 -.1375 0 -.0625 .075 -.0625 .075 -.1375
cross rack tie-rear D@rack-steel|.49 1.51 0 .625 0 .675 .04 .675 .05 .665 .05 .635 .04 .625|.49 1.51 0 .625 0 .675 .05 .675 .05 .625|.49 1.51 0 .625 0 .675 .05 .675 .05 .625|.5 1.5 0 .6125 0 .6875 .075 .6875 .075 .6125
facet bearer-a bearer-a L@bearer-softwood|-.19 .011 0 0 .1 0 .1 .07 .09 .08 .01 .08 0 .07|-.19 .011 0 0 .1 0 .1 .06 .08 .08 .02 .08 0 .06|-.19 .011 0 0 .1 0 .1 .08 0 .08|-
facet bearer-b bearer-b L@bearer-softwood|-.19 .011 0 0 .1 0 .1 .07 .09 .08 .01 .08 0 .07|-.19 .011 0 0 .1 0 .1 .06 .08 .08 .02 .08 0 .06|-.19 .011 0 0 .1 0 .1 .08 0 .08|-
facet window frame-sill D|-.0297 .0103 .01 -1.25 1.99 -1.25 1.995 -1.245 1.96 -1.21 .04 -1.21 .005 -1.245|-|-|-
facet window frame-head L|-.0297 .0103 .01 1.25 .005 1.245 .04 1.21 1.96 1.21 1.995 1.245 1.99 1.25|-|-|-
facet window frame-jamb-left H|-.0297 .0103 0 -1.24 .005 -1.245 .04 -1.21 .04 1.21 .005 1.245 0 1.24|-|-|-
facet window frame-jamb-right H|-.0297 .0103 2 -1.24 2 1.24 1.995 1.245 1.96 1.21 1.96 -1.21 1.995 -1.245|-|-|-
facet window frame-low D|-|-.0297 .0103 .02 -1.25 1.98 -1.25 1.99 -1.24 1.96 -1.21 .04 -1.21 .04 1.21 .01 1.24 0 1.23 0 -1.23|-.0297 .0103 .04 -1.25 1.96 -1.25 1.98 -1.23 1.95 -1.2 .05 -1.2 .05 1.2 .02 1.23 0 1.21 0 .925 -.09 .925 -.09 .875 0 .875 0 .025 -.09 .025 -.09 -.025 0 -.025 0 -1.21|-.0617 .0073 .1 -1.25 1.9 -1.25 1.95 -1.2 1.925 -1.175 .075 -1.175 .075 -.7875 1.925 -.7875 1.925 -.7125 .075 -.7125 .075 -.2875 1.925 -.2875 1.925 -.2125 .075 -.2125 .075 .2125 .4625 .2125 .4625 .2875 .075 .2875 .075 .7125 1.925 .7125 1.925 .7875 .075 .7875 .075 1.175 .05 1.2 0 1.15 0 .9375 -.09 .9375 -.09 .8625 0 .8625 0 .0375 -.09 .0375 -.09 -.0375 0 -.0375 0 -.8625 -.045 -.8625 -.045 -.9375 0 -.9375 0 -1.15
facet window frame-high L|-|-.0297 .0103 1.98 1.25 .02 1.25 .01 1.24 .04 1.21 1.96 1.21 1.96 -1.21 1.99 -1.24 2 -1.23 2 1.23|-.0297 .0103 1.96 1.25 .04 1.25 .02 1.23 .05 1.2 1.95 1.2 1.95 -1.2 1.98 -1.23 2 -1.21 2 -.925 2.09 -.925 2.09 -.875 2 -.875 2 -.025 2.09 -.025 2.09 .025 2 .025 2 .875 2.09 .875 2.09 .925 2 .925 2 1.21|-.0647 .0103 1.9 1.25 .1 1.25 .05 1.2 .075 1.175 .4625 1.175 .4625 -1.175 .5375 -1.175 .5375 1.175 .9625 1.175 .9625 .7875 1.0375 .7875 1.0375 1.175 1.4625 1.175 1.4625 -1.175 1.5375 -1.175 1.5375 1.175 1.925 1.175 1.925 -1.175 1.95 -1.2 2 -1.15 2 -.9375 2.09 -.9375 2.09 -.8625 2 -.8625 2 -.0375 2.09 -.0375 2.09 .0375 2 .0375 2 .8625 2.09 .8625 2.09 .9375 2 .9375 2 1.15
facet window bar-v05 H|-.026 .0103 .4825 -1.21 .5175 -1.21 .5175 1.21 .4825 1.21|-|-|-
facet window bar-v15 H|-.026 .0103 1.4825 -1.21 1.5175 -1.21 1.5175 1.21 1.4825 1.21|-|-|-
facet window bar-v10-lower H|-.026 .0103 .9825 -1.21 1.0175 -1.21 1.0175 -.2325 .9825 -.2325|-|-|-
facet window bar-v10-upper H|-.026 .0103 .9825 .7325 1.0175 .7325 1.0175 1.21 .9825 1.21|-|-|-
facet window bar-h05 D|-.022 .0103 .04 -.7675 1.96 -.7675 1.96 -.7325 .04 -.7325|-|-|-
facet window bar-h10 D|-.022 .0103 .04 -.2675 1.96 -.2675 1.96 -.2325 .04 -.2325|-|-|-
facet window bar-h15-left D|-.022 .0103 .04 .2325 .4825 .2325 .4825 .2675 .04 .2675|-|-|-
facet window bar-h15-right D|-.022 .0103 1.5175 .2325 1.96 .2325 1.96 .2675 1.5175 .2675|-|-|-
facet window bar-h20 D|-.022 .0103 .04 .7325 1.96 .7325 1.96 .7675 .04 .7675|-|-|-
facet window grid-lower H|-|-.026 .0103 .04 -.7675 .4825 -.7675 .4825 -1.21 .5175 -1.21 .5175 -.7675 .9825 -.7675 .9825 -1.21 1.0175 -1.21 1.0175 -.7675 1.4825 -.7675 1.4825 -1.21 1.5175 -1.21 1.5175 -.7675 1.96 -.7675 1.96 -.7325 1.5175 -.7325 1.5175 -.2675 1.4825 -.2675 1.4825 -.7325 1.0175 -.7325 1.0175 -.2675 .9825 -.2675 .9825 -.7325 .5175 -.7325 .5175 -.2675 .4825 -.2675 .4825 -.7325 .04 -.7325|-.027 .0103 .05 -.775 .475 -.775 .475 -1.2 .525 -1.2 .525 -.775 .975 -.775 .975 -1.2 1.025 -1.2 1.025 -.775 1.475 -.775 1.475 -1.2 1.525 -1.2 1.525 -.775 1.95 -.775 1.95 -.725 1.525 -.725 1.525 -.275 1.475 -.275 1.475 -.725 1.025 -.725 1.025 -.275 .975 -.275 .975 -.725 .525 -.725 .525 -.275 .475 -.275 .475 -.725 .05 -.725|-
facet window grid-vent H|-|-.026 .0103 .04 -.2675 1.96 -.2675 1.96 -.2325 1.5175 -.2325 1.5175 .2325 1.96 .2325 1.96 .2675 1.5175 .2675 1.5175 .7325 1.4825 .7325 1.4825 -.2325 .5175 -.2325 .5175 .7325 .4825 .7325 .4825 .2675 .04 .2675 .04 .2325 .4825 .2325 .4825 -.2325 .04 -.2325|-.027 .0103 .05 -.275 1.95 -.275 1.95 -.225 1.525 -.225 1.525 .225 1.95 .225 1.95 .275 1.525 .275 1.525 .725 1.475 .725 1.475 -.225 .525 -.225 .525 .725 .475 .725 .475 .275 .05 .275 .05 .225 .475 .225 .475 -.225 .05 -.225|-
facet window grid-upper H|-|-.026 .0103 .04 .7325 1.96 .7325 1.96 .7675 1.5175 .7675 1.5175 1.21 1.4825 1.21 1.4825 .7675 1.0175 .7675 1.0175 1.21 .9825 1.21 .9825 .7675 .5175 .7675 .5175 1.21 .4825 1.21 .4825 .7675 .04 .7675|-.027 .0103 .05 .725 1.95 .725 1.95 .775 1.525 .775 1.525 1.2 1.475 1.2 1.475 .775 1.025 .775 1.025 1.2 .975 1.2 .975 .775 .525 .775 .525 1.2 .475 1.2 .475 .775 .05 .775|-
facet window pane-11 O|.0018 .0058 .006 -1.244 .494 -1.244 .494 -.756 .006 -.756|-|-|-
facet window pane-12 O|.0018 .0058 .506 -1.244 .994 -1.244 .994 -.756 .506 -.756|-|-|-
facet window pane-13 O|.0018 .0058 1.006 -1.244 1.494 -1.244 1.494 -.756 1.006 -.756|-|-|-
facet window pane-21 O|.0018 .0058 .006 -.744 .494 -.744 .494 -.256 .006 -.256|-|-|-
facet window pane-22 O|.0018 .0058 .506 -.744 .994 -.744 .994 -.256 .506 -.256|-|-|-
facet window pane-23 O|.0018 .0058 1.006 -.744 1.494 -.744 1.494 -.256 1.006 -.256|-|-|-
facet window pane-24 O|.0018 .0058 1.506 -.744 1.994 -.744 1.994 -.256 1.506 -.256|-|-|-
facet window pane-31 O|.0018 .0058 .006 -.244 .494 -.244 .494 .244 .006 .244|-|-|-
facet window pane-34 O|.0018 .0058 1.506 -.244 1.994 -.244 1.994 .244 1.506 .244|-|-|-
facet window pane-41 O|.0018 .0058 .006 .256 .494 .256 .494 .744 .006 .744|-|-|-
facet window pane-44 O|.0018 .0058 1.506 .256 1.994 .256 1.994 .744 1.506 .744|-|-|-
facet window pane-52 O|.0018 .0058 .506 .756 .994 .756 .994 1.244 .506 1.244|-|-|-
facet window pane-53 O|.0018 .0058 1.006 .756 1.494 .756 1.494 1.244 1.006 1.244|-|-|-
facet window pane-54 O|.0018 .0058 1.506 .756 1.994 .756 1.994 1.244 1.506 1.244|-|-|-
facet window glass-left O|-|.0018 .0058 .006 -1.244 .494 -1.244 .494 .744 .006 .744|-|-
facet window glass-bottom O|-|.0018 .0058 .506 -1.244 1.494 -1.244 1.494 -.256 .506 -.256|-|-
facet window glass-right O|-|.0018 .0058 1.506 -.744 1.994 -.744 1.994 .744 1.506 .744|-|-
facet window glass-top O|-|.0018 .0058 .506 .756 1.994 .756 1.994 1.244 .506 1.244|-|-
facet window glass-field O|-|-|.0018 .0058 .03 -1.22 1.49 -1.22 1.49 -.25 .5 -.25 .5 .75 1.51 .75 1.51 -.75 1.97 -.75 1.97 1.22 .03 1.22|-.03 -.02 .06 -1.19 1.48 -1.19 1.48 -.25 .5 -.25 .5 .75 1.52 .75 1.52 -.75 1.94 -.75 1.94 1.19 .06 1.19
facet window crack-shard-low O|.0018 .0058 .006 .756 .494 .756 .494 .813 .063 1.244 .006 1.244|-.0002 .0078 .006 .756 .494 .756 .494 .806 .056 1.244 .006 1.244|-|-
facet window crack-shard-high V|.0018 .0058 .077 1.244 .494 .827 .494 1.244|-.0002 .0078 .084 1.244 .494 .834 .494 1.244|-.0002 .0078 .03 .775 .475 .775 .475 .86 .115 1.22 .03 1.22|-
facet window bay-shard O|.0018 .0058 1.52 -1.244 1.72 -1.244 1.66 -1.184 1.62 -1.224 1.58 -1.184|-|-|-
facet window lug-left-cut M@rusted-window-steel|-.0195 -.007 0 -.92 0 -.88 -.035 -.88 -.05 -.895 -.05 -.92|-.0257 -.0007 0 -.92 0 -.88 -.03 -.88 -.05 -.9 -.05 -.92|-.0297 .0103 0 -.93 0 -.87 -.04 -.87 -.06 -.89 -.06 -.93|-
facet window lug-left-2 D|-.0195 -.007 0 -.02 0 .02 -.09 .02 -.07 0 -.09 -.02|-.0257 -.0007 0 -.02 0 .02 -.07 .02 -.09 0 -.07 -.02|-|-
facet window lug-left-3 D|-.0195 -.007 0 .88 0 .92 -.09 .92 -.07 .9 -.09 .88|-.0257 -.0007 0 .88 0 .92 -.07 .92 -.09 .9 -.07 .88|-|-
facet window lug-right-1 D|-.0195 -.007 2 -.92 2.09 -.92 2.07 -.9 2.09 -.88 2 -.88|-.0257 -.0007 2 -.92 2.07 -.92 2.09 -.9 2.07 -.88 2 -.88|-|-
facet window lug-right-2 D|-.0195 -.007 2 -.02 2.09 -.02 2.07 0 2.09 .02 2 .02|-.0257 -.0007 2 -.02 2.07 -.02 2.09 0 2.07 .02 2 .02|-|-
facet window lug-right-3 D|-.0195 -.007 2 .88 2.09 .88 2.07 .9 2.09 .92 2 .92|-.0257 -.0007 2 .88 2.07 .88 2.09 .9 2.07 .92 2 .92|-|-
facet window mortar-left-2 O@rusted-window-steel|-.0215 -.005 -.065 -.024 -.025 -.024 -.025 .024 -.065 .024|-|-|-
facet window mortar-right-1 O@rusted-window-steel|-.0215 -.005 2.025 -.924 2.065 -.924 2.065 -.876 2.025 -.876|-|-|-
facet window mortar-right-3 O@rusted-window-steel|-.0215 -.005 2.025 .876 2.065 .876 2.065 .924 2.025 .924|-|-|-
facet window putty-sill L@linseed-putty|-.0082 .0018 .05 -1.21 .36 -1.21 .3475 -1.1975 .0625 -1.1975|-|-|-
facet window putty-bar-low L@linseed-putty|-.0082 .0018 .5175 -.7 .53 -.6875 .53 -.4325 .5175 -.42|-|-|-
facet window putty-transom L@linseed-putty|-.0082 .0018 1.08 -.2675 1.0925 -.28 1.3875 -.28 1.4 -.2675|-|-|-
facet window putty-bar-high L@linseed-putty|-.0082 .0018 .4825 .3 .4825 .62 .47 .6075 .47 .3125|-|-|-
facet window putty-head L@linseed-putty|-.0082 .0018 1.12 1.21 1.1325 1.1975 1.4575 1.1975 1.47 1.21|-|-|-
facet window putty-jamb L@linseed-putty|-.0082 .0018 1.96 -.2 1.96 .12 1.9475 .1075 1.9475 -.1875|-|-|-
facet window weather-stop D|-.0422 -.0297 .498 .25 .518 .25 .518 .735 1.482 .735 1.482 .25 1.502 .25 1.502 .755 .498 .755|-|-|-
facet vent vent-rail-bottom L|-.015 .015 .01 -.492 .974 -.492 .979 -.487 .954 -.462 .03 -.462 .005 -.487|-|-|-
facet vent vent-rail-top L|-.015 .015 .01 .492 .005 .487 .03 .462 .954 .462 .979 .487 .974 .492|-|-|-
facet vent vent-stile-left L|-.015 .015 0 -.482 .005 -.487 .03 -.462 .03 .462 .005 .487 0 .482|-|-|-
facet vent vent-stile-right L|-.015 .015 .984 -.482 .984 .482 .979 .487 .954 .462 .954 -.462 .979 -.487|-|-|-
facet vent vent-frame-low L|-|-.015 .015 .02 -.492 .964 -.492 .974 -.482 .954 -.462 .03 -.462 .03 .462 .01 .482 0 .472 0 -.472|-|-
facet vent vent-frame-high L|-|-.015 .015 .964 .492 .02 .492 .01 .482 .03 .462 .954 .462 .954 -.462 .974 -.482 .984 -.472 .984 .472|-|-
facet vent vent-leaf L|-|-|-.015 .015 0 -.452 .04 -.492 .944 -.492 .984 -.452 .984 .452 .944 .492 .04 .492 0 .452|-
facet vent vent-bar-upright D|-.012 .015 .477 -.462 .507 -.462 .507 .462 .477 .462|-|-|-
facet vent vent-bar-pivot H|-.014 .015 .03 -.015 .954 -.015 .954 .015 .03 .015|-|-|-
facet vent vent-cross H|-|-.012 .015 .477 -.462 .507 -.462 .507 -.015 .954 -.015 .954 .015 .507 .015 .507 .462 .477 .462 .477 .015 .03 .015 .03 -.015 .477 -.015|-.019 .019 .467 -.442 .517 -.442 .517 -.025 .934 -.025 .934 .025 .517 .025 .517 .442 .467 .442 .467 .025 .05 .025 .05 -.025 .467 -.025|-
facet vent vent-pane-low-left C|.007 .011 .007 -.485 .487 -.485 .487 -.005 .007 -.005|-|-|-
facet vent vent-pane-low-right C|.007 .011 .497 -.485 .977 -.485 .977 -.005 .497 -.005|-|-|-
facet vent vent-pane-high-left C|.007 .011 .007 .005 .487 .005 .487 .485 .007 .485|-|-|-
facet vent vent-pane-high-right C|.007 .011 .497 .005 .977 .005 .977 .485 .497 .485|-|-|-
facet vent vent-glass C|-|.005 .011 .007 -.485 .977 -.485 .977 .485 .007 .485|-.017 .017 .05 -.442 .934 -.442 .934 .442 .05 .442|-.0555 .0195 .03 -.462 .954 -.462 .954 .462 .03 .462
facet vent pivot-left C@rusted-window-steel|-.021 .024 .012 -.0083 .012 .0083 .0003 .02 -.0163 .02 -.028 .0083 -.028 -.0083 -.0163 -.02 .0003 -.02|-.03 .03 .017 -.0104 .017 .0104 .0024 .025 -.0184 .025 -.033 .0104 -.033 -.0104 -.0184 -.025 .0024 -.025|-|-
facet vent pivot-right C@rusted-window-steel|-.021 .024 1.012 -.0083 1.012 .0083 1.0003 .02 .9837 .02 .972 .0083 .972 -.0083 .9837 -.02 1.0003 -.02|-.03 .03 1.017 -.0104 1.017 .0104 1.0024 .025 .9816 .025 .967 .0104 .967 -.0104 .9816 -.025 1.0024 -.025|-|-
facet latch latch-lever H|-.0085 .004 -.012 -.009 .076 -.009 .085 0 .076 .009 -.012 .009|-|-|-
facet latch latch-knob C@rusted-window-steel|.004 .0215 .087 -.0037 .087 .0037 .0817 .009 .0743 .009 .069 .0037 .069 -.0037 .0743 -.009 .0817 -.009|-.0095 .0155 -.012 -.015 .07 -.015 .085 0 .07 .015 -.012 .015|-|-
""")
s.finish(
    ["A reclaimed factory window of rolled glazing bars leans in its L-shaped rack: a navy grid of 4 by 5 over holo panes with the centre-pivot vent as the cyan light.",
     "Ein gebrauchtes Industriefenster aus gewalzten Sprossen lehnt in seinem L-förmigen Bock: ein marineblaues Raster von 4 mal 5 über Holo-Scheiben mit dem Schwingflügel als zyanblauem Licht.",
     "Thin bars over square panes, the heavier lifted frame of the two-by-two vent in the middle, lugs sticking out of both jambs, one bay at the bottom right empty so that the rack post shows through, the short flame-cut lug in magenta.",
     "Dünne Sprossen über quadratischen Scheiben, der schwerere, hellere Rahmen des Flügels von zwei mal zwei Feldern in der Mitte, Maueranker an beiden Seiten, unten rechts ein leeres Feld, durch das der Bockpfosten zu sehen ist, der kurze abgebrannte Anker in Magenta."],
    [["Angles and T-bars as solid prisms 35 and 40 mm wide, frame mitred with chamfered corners, every pane its own plate; the cracked pane as two shards with an open 45° seam, glass teeth left in the empty bay, six putty remnants with slanted ends, mortar crust as holo bands on three fishtail lugs, pivots as cyan octagons, weather stop as one bent strip.",
      "Winkel und T-Sprossen als volle Prismen von 35 und 40 mm, Rahmen auf Gehrung mit gefasten Ecken, jede Scheibe eine eigene Platte; die gesprungene Scheibe als zwei Scherben mit offener 45°-Fuge, Glaszacken im leeren Feld, sechs Kittreste mit schrägen Enden, Mörtelkruste als Holo-Bänder auf drei Schwalbenschwanzankern, Lager als zyanblaue Achtecke, Wetterleiste als ein abgewinkelter Streifen.",
      "Rolled section with web and root radius, putty fillets of the vent, latch stud, notched flange, weld seams.",
      "Walzprofil mit Steg und Ausrundung, Kittfasen des Flügels, Vorreiberzapfen, ausgeklinkter Flansch, Schweissnähte."],
     ["Each trestle one plate of runner and post; frame and vent frame as two interlocking L plates each; the bars as three combs (below, around and above the vent); glass in four fields and the two shards with a seam of 20 mm; lugs 25 mm thick with a pointed end; vent cross as one plus, latch as one cyan bolt 30 mm wide.",
      "Jeder Bock eine Platte aus Kufe und Pfosten; Rahmen und Flügelrahmen je als zwei verschränkte L-Platten; die Sprossen als drei Kämme (unter, um und über dem Flügel); Glas in vier Feldern und die zwei Scherben mit 20 mm Fuge; Anker 25 mm stark mit spitzem Ende; Flügelkreuz als ein Plus, Vorreiber als ein zyanblauer Riegel von 30 mm.",
      "Putty, mortar crust, weather stop, glass teeth in the empty bay, single panes.",
      "Kitt, Mörtelkruste, Wetterleiste, Glaszacken im leeren Feld, einzelne Scheiben."],
     ["Frame members and bars widened to 50 mm, lugs drawn into the two frame plates as tabs 50 mm high; glass as one field open around vent and empty bay, the cracked pane as one visor plate with its corner cut at 45°; vent as chamfered leaf, cyan pane and cross standing 2 mm proud of each other; flame-cut lug as a magenta node of 60 mm.",
      "Rahmen und Sprossen auf 50 mm verbreitert, Anker als 50 mm hohe Laschen in die zwei Rahmenplatten gezeichnet; Glas als ein Feld, offen um Flügel und leeres Feld, die gesprungene Scheibe als eine Visierplatte mit 45° abgeschnittener Ecke; Flügel als gefastes Blatt, zyanblaue Scheibe und Kreuz mit je 2 mm Überstand; abgebrannter Anker als Magentaknoten von 60 mm.",
      "Mid rail of the rack, pivots, latch, runner tips.",
      "Mittelriegel des Bocks, Lager, Vorreiber, Kufenspitzen."],
     ["Members 75 mm wide and deep, trestles 100 mm with the bearers drawn into them; the lower frame plate carries the transoms, the upper one the uprights, so two plates weave the grid; glass as one field with the empty bay open; the vent as one full cyan plate between the bars; the flame-cut lug as a tab of half length.",
      "Stäbe 75 mm breit und tief, Böcke 100 mm mit eingezeichneten Kanthölzern; die untere Rahmenplatte trägt die Quersprossen, die obere die Längssprossen, zwei Platten weben so das Raster; Glas als ein Feld mit offenem leerem Feld; der Flügel als eine volle zyanblaue Platte zwischen den Sprossen; der abgebrannte Anker als Lasche halber Länge.",
      "Upright below the vent, right transom stub, cracked pane, vent frame and cross, magenta, mid rail.",
      "Längssprosse unter dem Flügel, rechter Quersprossenstummel, gesprungene Scheibe, Flügelrahmen und Kreuz, Magenta, Mittelriegel."]])
fine_lines(s, {200: 0.09, 500: 0.04}, {500: 0.08})
paint_order(s)
