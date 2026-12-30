"""🌬️ A dismantled air handling unit waits on four timbers: two hollow navy shells of unequal length in a pale frame comb, the lever handles of both doors and the impeller its cyan lights, the isolator knob magenta, a dark dent band across one panel, torn violet stubs on both flanges and a dark hand stacker behind.

See ../styles-brief.md and ../style-notes-futuristic.md.
"""
import sys
from pathlib import Path
K = next(p for p in Path(__file__).resolve().parents if (p / "slot.py").is_file())
sys.path.insert(0, str(K.parents[2] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️futuristic"))
from plant_studio import Plant
from fine_lines import fine_lines
from paint_order import paint_order

s = Plant("used-air-handling-unit", "coated-steel", "polyamide", "🧱️components")
s.cut("""
sail bearers bearer-0 D@softwood|-.6 .6 .18 0 .28 0 .28 .09 .27 .1 .19 .1 .18 .09|-.6 .6 .18 0 .28 0 .28 .08 .26 .1 .2 .1 .18 .08|-.6 .6 .18 0 .28 0 .28 .07 .25 .1 .21 .1 .18 .07|-.6 .6 .155 0 .305 0 .305 .1 .155 .1
sail bearers bearer-1 D@softwood|-.6 .6 .78 0 .88 0 .88 .09 .87 .1 .79 .1 .78 .09|-.6 .6 .78 0 .88 0 .88 .08 .86 .1 .8 .1 .78 .08|-.6 .6 .78 0 .88 0 .88 .07 .85 .1 .81 .1 .78 .07|-.6 .6 .755 0 .905 0 .905 .1 .755 .1
sail bearers bearer-2 D@softwood|-.6 .6 1.43 0 1.53 0 1.53 .09 1.52 .1 1.44 .1 1.43 .09|-.6 .6 1.43 0 1.53 0 1.53 .08 1.51 .1 1.45 .1 1.43 .08|-.6 .6 1.43 0 1.53 0 1.53 .07 1.5 .1 1.46 .1 1.43 .07|-.6 .6 1.405 0 1.555 0 1.555 .1 1.405 .1
sail bearers bearer-3 D@softwood|-.6 .6 2.53 0 2.63 0 2.63 .09 2.62 .1 2.54 .1 2.53 .09|-.6 .6 2.53 0 2.63 0 2.63 .08 2.61 .1 2.55 .1 2.53 .08|-.6 .6 2.53 0 2.63 0 2.63 .07 2.6 .1 2.56 .1 2.53 .07|-.6 .6 2.505 0 2.655 0 2.655 .1 2.505 .1
sail filter-section f-plinth H@galvanised-steel|-.5 .5 .09 .1 .97 .1 .98 .11 .98 .2 .08 .2 .08 .11|-.5 .5 .1 .1 .96 .1 .98 .12 .98 .2 .08 .2 .08 .12|-.5 .5 .12 .1 .94 .1 .98 .14 .98 .25 .08 .25 .08 .14|-
slab filter-section f-floor D@galvanised-steel|.1 .15 0 -.5 .9 -.5 .9 .5 0 .5|.1 .15 0 -.5 .9 -.5 .9 .5 0 .5|-|-
slab filter-section f-rail O@aluminium|1.05 1.1 0 -.45 .05 -.45 .05 .45 .6 .45 .6 -.45 .65 -.45 .65 .45 .85 .45 .85 -.45 .9 -.45 .9 .49 .89 .5 .01 .5 0 .49|1.05 1.1 0 -.45 .06 -.45 .06 .44 .84 .44 .84 -.45 .9 -.45 .9 .48 .88 .5 .02 .5 0 .48|1.05 1.075 0 -.45 .9 -.45 .9 .46 .86 .5 .04 .5 0 .46|.975 1.075 0 -.5 .05 -.5 .05 -.425 .6 -.425 .6 -.5 .9 -.5 .9 .5 0 .5
slab filter-section f-roof L|1.05 1.1 .05 -.45 .6 -.45 .6 .45 .05 .45|1.05 1.1 .06 -.45 .84 -.45 .84 .44 .06 .44|1.075 1.1 .1 -.4 .8 -.4 .8 .4 .1 .4|1.075 1.1 .125 -.3 .775 -.3 .775 .375 .125 .375
slab filter-section f-roof-b L|1.05 1.1 .65 -.45 .85 -.45 .85 .45 .65 .45|-|-|-
sail filter-section f-back H|.45 .5 .08 .25 .98 .25 .98 1.15 .08 1.15|.45 .5 .08 .25 .98 .25 .98 1.15 .08 1.15|.45 .5 .08 .25 .98 .25 .98 1.15 .08 1.15|-
sail filter-section f-frame O@aluminium|-.5 -.45 .08 1.19 .08 .25 .13 .25 .13 1.15 .68 1.15 .68 .25 .73 .25 .73 1.15 .93 1.15 .93 .25 .98 .25 .98 1.19 .97 1.2 .09 1.2|-.5 -.45 .08 1.18 .08 .25 .13 .25 .13 1.15 .68 1.15 .68 .25 .73 .25 .73 1.15 .93 1.15 .93 .25 .98 .25 .98 1.18 .96 1.2 .1 1.2|-.5 -.45 .08 1.17 .08 .25 .13 .25 .13 1.15 .68 1.15 .68 .25 .73 .25 .73 1.15 .93 1.15 .93 .25 .98 .25 .98 1.17 .95 1.2 .11 1.2|-
sail filter-section f-panel H|-.5 -.45 .73 .25 .93 .25 .93 1.15 .73 1.15|-.5 -.45 .73 .25 .93 .25 .93 1.15 .73 1.15|-.5 -.45 .73 .25 .93 .25 .93 1.15 .73 1.15|-
cross filter-section f-intake-c H|0 .05 .15 -.45 1.05 -.45 1.05 .35 .95 .35 .95 -.35 .25 -.35 .25 .35 .15 .35|0 .05 .15 -.45 1.05 -.45 1.05 .35 .95 .35 .95 -.35 .25 -.35 .25 .35 .15 .35|0 .05 .15 -.45 1.05 -.45 1.05 .35 .95 .35 .95 -.35 .25 -.35 .25 .35 .15 .35|-
cross filter-section f-intake-jamb H|0 .05 .15 .35 1.05 .35 1.05 .45 .15 .45|0 .05 .15 .35 1.05 .35 1.05 .45 .15 .45|0 .05 .15 .35 1.05 .35 1.05 .45 .15 .45|-
cross filter-section f-flange-c O@galvanised-steel|-.03 0 .22 -.38 .98 -.38 .98 .35 .95 .35 .95 -.35 .25 -.35 .25 .35 .22 .35|-|-|-
cross filter-section f-flange-jamb O@galvanised-steel|-.03 0 .22 .35 .98 .35 .98 .38 .22 .38|-|-|-
sail filter-section f-stub-near V@connector-fabric|-.38 -.35 .05 .32 .05 1.08 .01 1.08 .022 .93 0 .74 .018 .57 .004 .41 .028 .32|-.38 -.35 .08 .32 .08 1.08 .02 1.08 .04 .86 .01 .62 .05 .32|-|-
sail filter-section f-stub-far V@connector-fabric|.35 .38 .05 .32 .05 1.08 .02 1.08 .006 .9 .026 .7 0 .52 .02 .32|.35 .38 .08 .32 .08 1.08 .04 1.08 .01 .8 .03 .5 .02 .32|-|-
slab filter-section f-stub-top V@connector-fabric|.95 .98 -.03 -.35 -.03 .35 -.06 .35 -.074 .17 -.05 0 -.08 -.15 -.058 -.35|.95 .98 0 -.35 0 .35 -.05 .35 -.07 .1 -.03 -.12 -.06 -.35|-|-
slab filter-section f-stub-bottom V@connector-fabric|.22 .25 -.03 -.35 -.03 .35 -.07 .35 -.052 .12 -.08 -.06 -.056 -.22 -.066 -.35|.22 .25 0 -.35 0 .35 -.04 .35 -.07 .05 -.04 -.2 -.06 -.35|-|-
cross filter-section f-stub-ring V@connector-fabric|-|-|-.08 0 .2 -.4 1 -.4 1 -.35 .25 -.35 .25 .35 .7 .35 .7 .4 .2 .4|-.08 0 .25 -.35 .95 -.35 .95 .1 .7 .35 .25 .35
cross filter-section f-wall O@galvanised-steel|.12 .145 .15 .14 .74 .14 .74 -.45 .765 -.45 .765 .14 1.05 .14 1.05 .165 .765 .165 .765 .45 .74 .45 .74 .165 .15 .165|.12 .145 .15 .14 .74 .14 .74 -.45 .765 -.45 .765 .14 1.05 .14 1.05 .165 .765 .165 .765 .45 .74 .45 .74 .165 .15 .165|-|-
sail filter-section f-bag-low-near V@filter-media|-.44 .135 .225 .26 .5 .26 .73 .335 .73 .475 .56 .5475 .73 .62 .73 .76 .5 .835 .225 .835|-.44 .135 .225 .26 .5 .26 .73 .34 .73 .5 .56 .55 .73 .6 .73 .78 .56 .85 .73 .92 .73 1.08 .5 1.14 .225 1.14|-.44 .44 .2 .26 .5 .26 .73 .36 .73 .6 .56 .7 .73 .8 .73 1.04 .5 1.14 .2 1.14|-
sail filter-section f-bag-up-near O@filter-media|-.44 .135 .225 .87 .5 .87 .73 .92 .73 1.09 .5 1.14 .225 1.14|-|-|-
sail filter-section f-bag-low-far O@filter-media|.17 .44 .225 .26 .5 .26 .73 .335 .73 .475 .56 .5475 .73 .62 .73 .76 .5 .835 .225 .835|.17 .44 .225 .26 .5 .26 .73 .34 .73 .5 .56 .55 .73 .6 .73 .78 .56 .85 .73 .92 .73 1.08 .5 1.14 .225 1.14|-|-
sail filter-section f-bag-up-far V@filter-media|.17 .44 .225 .87 .5 .87 .73 .92 .73 1.09 .5 1.14 .225 1.14|-|-|-
sail filter-section f-gauge C@polyamide|-.53 -.5 .8 .835 .815 .82 .845 .82 .86 .835 .86 .865 .845 .88 .815 .88 .8 .865|-.53 -.5 .79 .83 .81 .81 .85 .81 .87 .83 .87 .87 .85 .89 .81 .89 .79 .87|-|-
sail filter-section f-hinge-0 D@polyamide|-.515 -.5 .685 .37 .715 .37 .715 .45 .685 .45|-|-|-
sail filter-section f-hinge-1 D@polyamide|-.515 -.5 .685 1.03 .715 1.03 .715 1.11 .685 1.11|-|-|-
cross filter-section f-corner-0 D@polyamide|0 .05 1.05 -.504 1.104 -.504 1.104 -.45 1.1 -.45 1.1 -.5 1.05 -.5|-|-|-
cross filter-section f-corner-1 D@polyamide|.85 .9 1.05 -.504 1.104 -.504 1.104 -.45 1.1 -.45 1.1 -.5 1.05 -.5|-|-|-
cross filter-section f-corner-2 D@polyamide|0 .05 1.05 .5 1.1 .5 1.1 .45 1.104 .45 1.104 .504 1.05 .504|-|-|-
cross filter-section f-corner-3 D@polyamide|.85 .9 1.05 .5 1.1 .5 1.1 .45 1.104 .45 1.104 .504 1.05 .504|-|-|-
cross filter-section f-gasket-roof D@sealing-foam|.9 .903 1.06 -.42 1.09 -.39 1.09 -.1 1.078 -.05 1.06 -.07|-|-|-
cross filter-section f-gasket-post D@sealing-foam|.9 .903 .24 -.49 .27 -.475 .25 -.46 .56 -.46 .62 -.475 .58 -.49|-|-|-
cross filter-section f-gasket-back D@sealing-foam|.9 .903 .15 .46 .15 .49 .27 .49 .3 .475 .26 .46|-|-|-
slab filter-section f-block H|-|-|-|0 .975 0 -.5 .05 -.5 .05 -.425 .6 -.425 .6 -.5 .9 -.5 .9 .5 0 .5
facet filter-door fd-leaf L|0 .05 0 .01 .01 0 .89 0 .9 .01 .9 .54 .89 .55 .01 .55 0 .54|0 .05 0 .02 .02 0 .88 0 .9 .02 .9 .53 .88 .55 .02 .55 0 .53|0 .05 0 .04 .04 0 .86 0 .9 .04 .9 .51 .86 .55 .04 .55 0 .51|0 .075 0 0 .9 0 .9 .55 0 .55
facet filter-door fd-handle-0 C@polyamide|-.04 0 .225 .47 .238 .47 .238 .38 .262 .38 .262 .47 .275 .47 .275 .52 .225 .52|-.05 0 .23 .36 .27 .36 .27 .52 .23 .52|-.04 0 .15 .44 .75 .44 .75 .5 .15 .5|-.09 0 0 .43 .9 .43 .9 .53 0 .53
facet filter-door fd-handle-1 C@polyamide|-.04 0 .575 .47 .588 .47 .588 .38 .612 .38 .612 .47 .625 .47 .625 .52 .575 .52|-.05 0 .58 .36 .62 .36 .62 .52 .58 .52|-|-
facet filter-door fd-hinge-0 D@polyamide|-.015 0 .12 0 .2 0 .2 .03 .12 .03|-|-|-
facet filter-door fd-hinge-1 D@polyamide|-.015 0 .78 0 .86 0 .86 .03 .78 .03|-|-|-
sail fan-section n-plinth H@galvanised-steel|-.5 .5 1.29 .1 2.77 .1 2.78 .11 2.78 .2 1.28 .2 1.28 .11|-.5 .5 1.3 .1 2.76 .1 2.78 .12 2.78 .2 1.28 .2 1.28 .12|-.5 .5 1.32 .1 2.74 .1 2.78 .14 2.78 .25 1.28 .25 1.28 .14|-
slab fan-section n-floor D@galvanised-steel|.1 .15 0 -.5 1.5 -.5 1.5 .5 0 .5|.1 .15 0 -.5 1.5 -.5 1.5 .5 0 .5|-|-
slab fan-section n-rail O@aluminium|1.05 1.1 0 -.45 .05 -.45 .05 .45 .35 .45 .35 -.45 .4 -.45 .4 .45 1.1 .45 1.1 -.45 1.15 -.45 1.15 .45 1.45 .45 1.45 -.45 1.5 -.45 1.5 .49 1.49 .5 .01 .5 0 .49|1.05 1.1 0 -.45 .06 -.45 .06 .44 1.44 .44 1.44 -.45 1.5 -.45 1.5 .48 1.48 .5 .02 .5 0 .48|1.05 1.075 0 -.45 1.5 -.45 1.5 .46 1.46 .5 .04 .5 0 .46|.975 1.075 0 -.5 .4 -.5 .4 -.425 1.1 -.425 1.1 -.5 1.5 -.5 1.5 .5 0 .5
slab fan-section n-roof L|1.05 1.1 .05 -.45 .35 -.45 .35 .45 .05 .45|1.05 1.1 .06 -.45 1.44 -.45 1.44 .44 .06 .44|1.075 1.1 .1 -.4 1.4 -.4 1.4 .4 .1 .4|1.075 1.1 .125 -.3 1.375 -.3 1.375 .375 .125 .375
slab fan-section n-roof-b L|1.05 1.1 .4 -.45 1.1 -.45 1.1 .45 .4 .45|-|-|-
slab fan-section n-roof-c L|1.05 1.1 1.15 -.45 1.45 -.45 1.45 .45 1.15 .45|-|-|-
sail fan-section n-back H|.45 .5 1.28 .25 2.78 .25 2.78 1.15 1.28 1.15|.45 .5 1.28 .25 2.78 .25 2.78 1.15 1.28 1.15|.45 .5 1.28 .25 2.78 .25 2.78 1.15 1.28 1.15|-
sail fan-section n-frame O@aluminium|-.5 -.45 1.28 1.19 1.28 .25 1.33 .25 1.33 1.15 1.63 1.15 1.63 .25 1.68 .25 1.68 1.15 2.38 1.15 2.38 .25 2.43 .25 2.43 1.15 2.73 1.15 2.73 .25 2.78 .25 2.78 1.19 2.77 1.2 1.29 1.2|-.5 -.45 1.28 1.18 1.28 .25 1.33 .25 1.33 1.15 1.63 1.15 1.63 .25 1.68 .25 1.68 1.15 2.38 1.15 2.38 .25 2.43 .25 2.43 1.15 2.73 1.15 2.73 .25 2.78 .25 2.78 1.18 2.76 1.2 1.3 1.2|-.5 -.45 1.28 1.17 1.28 .25 1.33 .25 1.33 1.15 1.63 1.15 1.63 .25 1.68 .25 1.68 1.15 2.38 1.15 2.38 .25 2.43 .25 2.43 1.15 2.73 1.15 2.73 .25 2.78 .25 2.78 1.17 2.75 1.2 1.31 1.2|-
sail fan-section n-panel-lower H|-.5 -.45 1.33 .25 1.63 .25 1.63 .62 1.61 .585 1.35 .585 1.33 .62|-.5 -.45 1.33 .25 1.63 .25 1.63 .62 1.61 .585 1.35 .585 1.33 .62|-.5 -.45 1.33 .25 1.63 .25 1.63 1.15 1.33 1.15|-
sail fan-section n-dent D|-.488 -.45 1.33 .62 1.35 .585 1.61 .585 1.63 .62 1.61 .655 1.35 .655|-.48 -.45 1.33 .62 1.35 .585 1.61 .585 1.63 .62 1.61 .655 1.35 .655|-.505 -.5 1.33 .62 1.37 .56 1.59 .56 1.63 .62 1.59 .68 1.37 .68|-.52 -.5 1.28 .58 1.68 .58 1.68 .66 1.28 .66
sail fan-section n-panel-upper H|-.5 -.45 1.33 .62 1.35 .655 1.61 .655 1.63 .62 1.63 1.15 1.33 1.15|-.5 -.45 1.33 .62 1.35 .655 1.61 .655 1.63 .62 1.63 1.15 1.33 1.15|-|-
sail fan-section n-panel-right H|-.5 -.45 2.43 .25 2.73 .25 2.73 1.15 2.43 1.15|-.5 -.45 2.43 .25 2.73 .25 2.73 1.15 2.43 1.15|-.5 -.45 2.43 .25 2.73 .25 2.73 1.15 2.43 1.15|-
cross fan-section n-discharge-c H|1.45 1.5 .15 -.45 1.05 -.45 1.05 .35 .85 .35 .85 -.35 .35 -.35 .35 .35 .15 .35|1.45 1.5 .15 -.45 1.05 -.45 1.05 .35 .85 .35 .85 -.35 .35 -.35 .35 .35 .15 .35|1.45 1.5 .15 -.45 1.05 -.45 1.05 .35 .85 .35 .85 -.35 .35 -.35 .35 .35 .15 .35|-
cross fan-section n-discharge-jamb H|1.45 1.5 .15 .35 1.05 .35 1.05 .45 .15 .45|1.45 1.5 .15 .35 1.05 .35 1.05 .45 .15 .45|1.45 1.5 .15 .35 1.05 .35 1.05 .45 .15 .45|-
cross fan-section n-flange-c O@galvanised-steel|1.5 1.53 .32 -.38 .88 -.38 .88 .35 .85 .35 .85 -.35 .35 -.35 .35 .35 .32 .35|-|-|-
cross fan-section n-flange-jamb O@galvanised-steel|1.5 1.53 .32 .35 .88 .35 .88 .38 .32 .38|-|-|-
sail fan-section n-stub-near V@connector-fabric|-.38 -.35 2.81 .42 2.855 .42 2.84 .55 2.86 .7 2.834 .86 2.85 .98 2.81 .98|-.38 -.35 2.78 .42 2.84 .42 2.81 .6 2.85 .78 2.82 .98 2.78 .98|-|-
sail fan-section n-stub-far V@connector-fabric|.35 .38 2.81 .42 2.85 .42 2.836 .6 2.86 .8 2.84 .98 2.81 .98|.35 .38 2.78 .42 2.82 .42 2.85 .62 2.81 .8 2.83 .98 2.78 .98|-|-
slab fan-section n-stub-top V@connector-fabric|.85 .88 1.53 -.35 1.575 -.35 1.56 -.2 1.58 -.05 1.555 .15 1.57 .35 1.53 .35|.85 .88 1.5 -.35 1.56 -.35 1.53 -.1 1.57 .12 1.54 .35 1.5 .35|-|-
slab fan-section n-stub-bottom V@connector-fabric|.32 .35 1.53 -.35 1.574 -.35 1.552 -.12 1.58 .1 1.56 .35 1.53 .35|.32 .35 1.5 -.35 1.55 -.35 1.57 -.05 1.53 .15 1.56 .35 1.5 .35|-|-
cross fan-section n-stub-ring V@connector-fabric|-|-|1.5 1.58 .3 -.4 .9 -.4 .9 -.35 .35 -.35 .35 .35 .65 .35 .65 .4 .3 .4|1.5 1.58 .35 -.35 .85 -.35 .85 .1 .65 .35 .35 .35
cross fan-section n-bulkhead-near O@galvanised-plate|.365 .385 .15 -.45 1.05 -.45 1.05 0 .85 0 .85 -.104 .704 -.25 .496 -.25 .35 -.104 .35 0 .15 0|.36 .385 .15 -.45 1.05 -.45 1.05 0 .85 0 .85 -.104 .704 -.25 .496 -.25 .35 -.104 .35 0 .15 0|-|-
cross fan-section n-bulkhead-far O@galvanised-plate|.365 .385 .15 0 .35 0 .35 .104 .496 .25 .704 .25 .85 .104 .85 0 1.05 0 1.05 .45 .15 .45|.36 .385 .15 0 .35 0 .35 .104 .496 .25 .704 .25 .85 .104 .85 0 1.05 0 1.05 .45 .15 .45|-|-
cross fan-section n-cone H@galvanised-steel|.385 .5 .4 -.083 .517 -.2 .683 -.2 .8 -.083 .8 .083 .683 .2 .517 .2 .4 .083|-|-|-
cross fan-section n-impeller C@painted-steel|.5 .67 .35 -.104 .496 -.25 .704 -.25 .85 -.104 .85 .104 .704 .25 .496 .25 .35 .104|.39 .67 .35 -.104 .496 -.25 .704 -.25 .85 -.104 .85 .104 .704 .25 .496 .25 .35 .104|.4 .67 .35 -.104 .496 -.25 .704 -.25 .85 -.104 .85 .104 .704 .25 .496 .25 .35 .104|-
cross fan-section n-motor L@motor-casing|.67 1.06 .5 -.041 .559 -.1 .641 -.1 .7 -.041 .7 .041 .641 .1 .559 .1 .5 .041|.67 1.06 .5 -.041 .559 -.1 .641 -.1 .7 -.041 .7 .041 .641 .1 .559 .1 .5 .041|.67 1.06 .48 -.05 .55 -.12 .65 -.12 .72 -.05 .72 .05 .65 .12 .55 .12 .48 .05|-
sail fan-section n-terminal H@motor-casing|-.055 .055 2.08 .79 2.19 .79 2.19 .845 2.18 .855 2.09 .855 2.08 .845|-|-|-
sail fan-section n-pedestal H@painted-steel|-.12 .12 1.92 .31 2.36 .31 2.3 .6 1.98 .6|-.16 .16 1.9 .25 2.38 .25 2.38 .31 2.36 .31 2.3 .6 1.98 .6 1.92 .31 1.9 .31|-.16 .16 1.9 .25 2.38 .25 2.3 .58 1.98 .58|-
sail fan-section n-skid-near L@painted-steel|-.16 -.12 1.9 .25 2.38 .25 2.38 .31 1.9 .31|-|-|-
sail fan-section n-skid-far L@painted-steel|.12 .16 1.9 .25 2.38 .25 2.38 .31 1.9 .31|-|-|-
sail fan-section n-isolator D@polyamide|-.57 -.5 2.61 .84 2.71 .84 2.71 .97 2.7 .98 2.62 .98 2.61 .97|-.57 -.5 2.6 .83 2.72 .83 2.72 .99 2.6 .99|-|-
sail fan-section n-isolator-knob M@polyamide|-.6 -.57 2.63 .898 2.648 .88 2.672 .88 2.69 .898 2.69 .922 2.672 .94 2.648 .94 2.63 .922|-.6 -.57 2.62 .893 2.643 .87 2.677 .87 2.7 .893 2.7 .927 2.677 .95 2.643 .95 2.62 .927|-.56 -.5 2.58 .82 2.7 .82 2.7 .98 2.58 .98|-
sail fan-section n-cable D@cable-sheath|-.545 -.525 2.65 .76 2.67 .74 2.67 .84 2.65 .84|-|-|-
sail fan-section n-ghost O@label-ghost|-.503 -.5 2.46 .82 2.58 .82 2.58 .9 2.46 .9|-.51 -.5 2.45 .81 2.58 .81 2.58 .91 2.45 .91|-|-
sail fan-section n-hinge-0 D@polyamide|-.515 -.5 2.385 .37 2.415 .37 2.415 .45 2.385 .45|-|-|-
sail fan-section n-hinge-1 D@polyamide|-.515 -.5 2.385 1.03 2.415 1.03 2.415 1.11 2.385 1.11|-|-|-
cross fan-section n-corner-0 D@polyamide|0 .05 1.05 -.504 1.104 -.504 1.104 -.45 1.1 -.45 1.1 -.5 1.05 -.5|-|-|-
cross fan-section n-corner-1 D@polyamide|1.45 1.5 1.05 -.504 1.104 -.504 1.104 -.45 1.1 -.45 1.1 -.5 1.05 -.5|-|-|-
cross fan-section n-corner-2 D@polyamide|0 .05 1.05 .5 1.1 .5 1.1 .45 1.104 .45 1.104 .504 1.05 .504|-|-|-
cross fan-section n-corner-3 D@polyamide|1.45 1.5 1.05 .5 1.1 .5 1.1 .45 1.104 .45 1.104 .504 1.05 .504|-|-|-
sail fan-section n-scratch-0 O@galvanised-steel|-.503 -.5 1.72 .11 1.9 .11 1.88 .135 1.83 .122 1.8 .16 1.76 .128 1.73 .145|-|-|-
sail fan-section n-scratch-1 O@galvanised-steel|-.503 -.5 2.17 .11 2.34 .11 2.33 .14 2.29 .125 2.25 .165 2.22 .13 2.18 .138|-|-|-
sail fan-section n-rivet-0 D|-.506 -.503 2.47 .86 2.482 .848 2.494 .86 2.482 .872|-|-|-
sail fan-section n-rivet-1 D|-.506 -.503 2.546 .86 2.558 .848 2.57 .86 2.558 .872|-|-|-
slab fan-section n-block H|-|-|-|0 .975 0 -.5 .4 -.5 .4 -.425 1.1 -.425 1.1 -.5 1.5 -.5 1.5 .5 0 .5
facet fan-door nd-leaf L|0 .05 0 .01 .01 0 .89 0 .9 .01 .9 .69 .89 .7 .01 .7 0 .69|0 .05 0 .02 .02 0 .88 0 .9 .02 .9 .68 .88 .7 .02 .7 0 .68|0 .05 0 .04 .04 0 .86 0 .9 .04 .9 .66 .86 .7 .04 .7 0 .66|0 .075 0 0 .9 0 .9 .7 0 .7
facet fan-door nd-handle-0 C@polyamide|-.04 0 .225 .62 .238 .62 .238 .53 .262 .53 .262 .62 .275 .62 .275 .67 .225 .67|-.05 0 .23 .51 .27 .51 .27 .67 .23 .67|-.04 0 .15 .59 .75 .59 .75 .65 .15 .65|-.09 0 0 .58 .9 .58 .9 .68 0 .68
facet fan-door nd-handle-1 C@polyamide|-.04 0 .575 .62 .588 .62 .588 .53 .612 .53 .612 .62 .625 .62 .625 .67 .575 .67|-.05 0 .58 .51 .62 .51 .62 .67 .58 .67|-|-
facet fan-door nd-hinge-0 D@polyamide|-.015 0 .12 0 .2 0 .2 .03 .12 .03|-|-|-
facet fan-door nd-hinge-1 D@polyamide|-.015 0 .78 0 .86 0 .86 .03 .78 .03|-|-|-
sail stacker s-leg-a D@stacker-steel|-.4 .78 1.61 .03 1.69 .03 1.69 .075 1.61 .075|-.44 .78 1.61 .02 1.69 .02 1.69 .075 1.61 .075|-.44 .7 1.61 0 1.69 0 1.69 .075 1.61 .075|-
sail stacker s-leg-b D@stacker-steel|-.4 .78 2.37 .03 2.45 .03 2.45 .075 2.37 .075|-.44 .78 2.37 .02 2.45 .02 2.45 .075 2.37 .075|-.44 .7 2.37 0 2.45 0 2.45 .075 2.37 .075|-
cross stacker s-roller-a H@polyamide|.34 .4 0 -.4245 .0205 -.445 .0495 -.445 .07 -.4245 .07 -.3955 .0495 -.375 .0205 -.375 0 -.3955|-|-|-
cross stacker s-roller-b H@polyamide|1.1 1.16 0 -.4245 .0205 -.445 .0495 -.445 .07 -.4245 .07 -.3955 .0495 -.375 .0205 -.375 0 -.3955|-|-|-
sail stacker s-crossbeam H@stacker-steel|.7 .78 1.69 .03 2.37 .03 2.37 .11 1.69 .11|.7 .78 1.69 .02 2.37 .02 2.37 .11 1.69 .11|.7 .9 1.61 0 1.8 0 1.8 .04 2.26 .04 2.26 0 2.45 0 2.45 .11 2.11 .11 2.11 .26 1.95 .26 1.95 .11 1.61 .11|-
sail stacker s-post-a D@stacker-steel|.7 .78 1.75 .11 1.8 .11 1.8 1.15 1.75 1.15|.7 .78 1.75 .11 1.8 .11 1.8 1.09 2.26 1.09 2.26 .11 2.31 .11 2.31 1.15 1.75 1.15|.7 .78 1.74 .11 1.8 .11 1.8 1.09 2.26 1.09 2.26 .11 2.32 .11 2.32 1.15 1.74 1.15|.7 .9 1.65 0 1.775 0 1.775 1.025 2.285 1.025 2.285 0 2.41 0 2.41 1.15 1.65 1.15
sail stacker s-post-b D@stacker-steel|.7 .78 2.26 .11 2.31 .11 2.31 1.15 2.26 1.15|-|-|-
sail stacker s-top-bar H@stacker-steel|.7 .78 1.8 1.09 2.26 1.09 2.26 1.15 1.8 1.15|-|-|-
slab stacker s-cylinder L@stacker-steel|.11 .6 .716 .726 .736 .706 .764 .706 .784 .726 .784 .754 .764 .774 .736 .774 .716 .754|.11 .6 .716 .726 .736 .706 .764 .706 .784 .726 .784 .754 .764 .774 .736 .774 .716 .754|-|-
sail stacker s-pump D@stacker-steel|.78 .89 1.95 .12 2.11 .12 2.11 .25 2.1 .26 1.96 .26 1.95 .25|.78 .89 1.95 .12 2.11 .12 2.11 .26 1.95 .26|-|-
sail stacker s-castor-plate H@stacker-steel|.78 .92 1.73 .1 2.33 .1 2.33 .12 1.73 .12|.78 .92 1.74 0 1.82 0 1.82 .07 2.24 .07 2.24 0 2.32 0 2.32 .12 1.74 .12|-|-
cross stacker s-castor-a D@polyamide|.48 .52 0 .839 .029 .81 .071 .81 .1 .839 .1 .881 .071 .91 .029 .91 0 .881|-|-|-
cross stacker s-castor-b D@polyamide|.98 1.02 0 .839 .029 .81 .071 .81 .1 .839 .1 .881 .071 .91 .029 .91 0 .881|-|-|-
sail stacker s-drawbar H@stacker-steel|.82 .85 2.015 .26 2.045 .26 2.045 1.06 2.015 1.06|.815 .855 2.015 .26 2.045 .26 2.045 1.05 2.18 1.05 2.18 1.09 1.88 1.09 1.88 1.05 2.015 1.05|.8 .85 2.005 .26 2.055 .26 2.055 1.04 2.18 1.04 2.18 1.09 1.88 1.09 1.88 1.04 2.005 1.04|-
sail stacker s-grip D@rubber|.815 .855 1.88 1.06 2.18 1.06 2.18 1.09 1.88 1.09|-|-|-
cross stacker-forks s-fork-a H@stacker-steel|.47 .59 .04 .64 .04 -.2 .082 -.52 .1 -.52 .1 .65 .05 .65|.47 .59 .04 .63 .04 -.2 .08 -.52 .1 -.52 .1 .65 .06 .65|.47 .59 .04 .62 .04 -.2 .07 -.5 .1 -.5 .1 .62|.47 1.03 0 .7 0 -.5 .1 -.5 .1 .575 .65 .575 .65 .7
cross stacker-forks s-fork-b H@stacker-steel|.91 1.03 .04 .64 .04 -.2 .082 -.52 .1 -.52 .1 .65 .05 .65|.91 1.03 .04 .63 .04 -.2 .08 -.52 .1 -.52 .1 .65 .06 .65|.91 1.03 .04 .62 .04 -.2 .07 -.5 .1 -.5 .1 .62|-
sail stacker-forks s-shank-a D@stacker-steel|.62 .65 1.75 .1 1.87 .1 1.87 .65 1.75 .65|.62 .7 1.75 .1 1.87 .1 1.87 .5 2.19 .5 2.19 .1 2.31 .1 2.31 .65 1.75 .65|.62 .7 1.75 .1 1.87 .1 1.87 .5 2.19 .5 2.19 .1 2.31 .1 2.31 .65 1.75 .65|-
sail stacker-forks s-shank-b D@stacker-steel|.62 .65 2.19 .1 2.31 .1 2.31 .65 2.19 .65|-|-|-
sail stacker-forks s-bar-0 H@stacker-steel|.65 .7 1.75 .16 2.31 .16 2.31 .22 1.75 .22|-|-|-
sail stacker-forks s-bar-1 H@stacker-steel|.65 .7 1.75 .57 2.31 .57 2.31 .63 1.75 .63|-|-|-
slab stacker-forks s-rod O@galvanised-steel|.13 .6 .73 .732 .742 .72 .758 .72 .77 .732 .77 .748 .758 .76 .742 .76 .73 .748|-|-|-
sail stacker-forks s-rod-head H@stacker-steel|.7 .77 1.99 .6 2.07 .6 2.07 .63 1.99 .63|-|-|-
""")
s.finish(["Two hollow navy shells of 0.9 and 1.5 m stand 0.3 m apart on plinths and four dark timbers; a pale aluminium comb of posts frames the panels and the two paler door leaves, whose lever handles are the cyan lights, with the octagonal impeller glowing in the discharge opening; the isolator knob is the one magenta mark and a dark dent band crosses the panel left of the fan door.",
          "Zwei hohle marineblaue Schalen von 0,9 und 1,5 m stehen mit 0,3 m Abstand auf Sockeln und vier dunklen Kanthölzern; ein heller Aluminiumkamm aus Pfosten rahmt die Paneele und die zwei helleren Türblätter, deren Hebelgriffe die Zyanlichter sind, dazu das achteckige Laufrad leuchtend in der Ausblasöffnung; der Knauf des Reparaturschalters ist die eine Magentamarke, ein dunkles Dellenband quert das Paneel links der Ventilatortür.",
          "Casing 1.0 x 1.0 m on a 100 mm plinth and 100 mm timbers, walls, roof, floor and doors 50 mm, openings 700 x 700 and 700 x 500 mm, impeller 500 mm across, stubs torn back to 20 to 80 mm; the hand stacker behind stays two navy steps darker than the unit, its mast 1.15 m, its forks 120 mm wide under the fan section.",
          "Gehäuse 1,0 x 1,0 m auf 100 mm Sockel und 100 mm Kanthölzern, Wände, Dach, Boden und Türen 50 mm, Öffnungen 700 x 700 und 700 x 500 mm, Laufrad 500 mm, Stutzen auf 20 bis 80 mm abgerissen; der Hochhubwagen dahinter bleibt zwei Marinestufen dunkler als das Gerät, Mast 1,15 m, Gabel 120 mm breit unter dem Ventilatorteil."],
         [["Each section is plates round a real room: plinth, dark floor, a roof of two or three lifted panels in a pale comb of 50 mm rails with a dark corner piece on each of its four upper corners, rear wall, the frame comb with its fixed panels and an end wall round its opening; the filter wall is one cross, the bags four wedges with pocket tips, the fan an octagonal cone, impeller and motor on a tapered pedestal; the dent is a recessed hexagon between two notched panel halves, the stubs four ragged strips on a flange ring; two jagged pale scrapes on the fan base frame above the forks, two dark rivet holes in the pale label ghost and three torn dark gasket strips on the joint face of the filter section.",
           "Jeder Teil besteht aus Platten um einen echten Raum: Sockel, dunkler Boden, ein Dach aus zwei oder drei helleren Paneelen in einem hellen Kamm aus 50 mm Riegeln mit einem dunklen Eckstück auf jeder der vier oberen Ecken, Rückwand, Rahmenkamm mit festen Paneelen und eine Stirnwand um ihre Öffnung; die Filterwand ist ein Kreuz, die Taschen vier Keile mit Spitzen, der Ventilator achteckige Düse, Laufrad und Motor auf verjüngter Konsole; die Delle ist ein vertieftes Sechseck zwischen zwei gekerbten Paneelhälften, die Stutzen vier ausgefranste Streifen an einem Flanschring; zwei gezackte helle Schrammen am Grundrahmen des Ventilatorteils über der Gabel, zwei dunkle Nietlöcher im hellen Schildschatten und drei gerissene dunkle Dichtungsstreifen auf der Trennfläche des Filterteils.",
           "Panel screws, seals, the lower corner pieces, gauge hoses, blades and motor fins.",
           "Paneelschrauben, Dichtungen, die unteren Eckstücke, Manometerschläuche, Schaufeln und Motorrippen."],
          ["The flange is merged into stubs of 30 mm strips with three tears each, the bags are one wedge row per column, cone and impeller one octagon from the bulkhead, the skids part of the pedestal, the roof one panel in a ring of 60 mm rails; mast, castor truck, drawbar with grip and fork carriage of the stacker are one plate each; levers are bars of 40 x 160 mm.",
           "Der Flansch geht in Stutzen aus 30 mm Streifen mit je drei Rissen auf, die Taschen sind eine Keilreihe je Spalte, Düse und Laufrad ein Achteck ab der Trennwand, die Kufen Teil der Konsole, das Dach ein Paneel in einem Ring aus 60 mm Riegeln; Mast, Rollenwagen, Deichsel mit Griff und Gabelschlitten des Hochhubwagens sind je eine Platte; die Hebel sind Stäbe von 40 x 160 mm.",
           "Hinges, corner pieces, cable stub, terminal box, rollers, piston rod, the separate flange ring, fork scratches, rivet holes and gasket remnants.",
           "Scharniere, Eckstücke, Kabelstumpf, Klemmenkasten, Lastrollen, Kolbenstange, der eigene Flanschring, Gabelkratzer, Nietlöcher und Dichtungsreste."],
          ["Plinth and floor are one step, the frame comb keeps its 50 mm posts round three plain panels, the roof panel lies 25 mm proud on a pale frame plate that shows as a ring of 100 mm, each stub is one torn ring of 50 mm fabric with a side missing, the bags one block with two tips, pedestal and skids one wedge; both handles of a door are one cyan strip of 60 mm, the isolator one magenta block, the dent a dark hexagon of 120 mm standing 5 mm proud of its panel; the stacker is legs, chassis with pump and castors, mast portal, drawbar, two forks and a carriage.",
           "Sockel und Boden sind eine Stufe, der Rahmenkamm behält seine 50 mm Pfosten um drei glatte Paneele, das Dachpaneel liegt 25 mm erhaben auf einer hellen Rahmenplatte, die als Ring von 100 mm sichtbar bleibt, jeder Stutzen ist ein gerissener Ring aus 50 mm Stoff mit fehlender Seite, die Taschen ein Block mit zwei Spitzen, Konsole und Kufen ein Keil; beide Griffe einer Tür sind ein Zyanstreifen von 60 mm, der Reparaturschalter ein Magentablock, die Delle ein dunkles Sechseck von 120 mm, 5 mm vor ihrem Paneel; der Hochhubwagen besteht aus Radarmen, Fahrwerk mit Pumpe und Rollen, Mastportal, Deichsel, zwei Zinken und Schlitten.",
           "Filter wall, bulkhead, gauge, label ghost, cylinder; 41 parts stay because seven bones move alone and both shells stay hollow.",
           "Filterwand, Trennwand, Manometer, Schildschatten, Zylinder; 41 Teile bleiben, weil sieben Knochen einzeln fahren und beide Schalen hohl bleiben."],
          ["Two solid blocks with a pocket for the door leaf of 75 mm, each under a pale frame band of 100 mm and a roof panel set in by 125 mm, each leaf with one full-height cyan strip of 100 mm at its handle edge, the dent a full-width dark band of 80 mm, each stub a plate with a torn corner, timbers 150 mm wide; the stacker is one portal plate and one angle of forks and carriage.",
           "Zwei massive Blöcke mit Tasche für das 75 mm dicke Türblatt, jeder unter einem hellen Rahmenband von 100 mm und einem um 125 mm eingerückten Dachpaneel, jedes Blatt mit einem raumhohen Zyanstreifen von 100 mm an der Griffkante, die Delle ein durchgehendes dunkles Band von 80 mm, jeder Stutzen eine Platte mit gerissener Ecke, Kanthölzer 150 mm breit; der Hochhubwagen ist eine Portalplatte und ein Winkel aus Gabel und Schlitten.",
           "Interior, the posts of the frame comb, plinth step, isolator, impeller light.",
           "Innenleben, die Pfosten des Rahmenkamms, Sockelstufe, Reparaturschalter, Laufradlicht."]])
fine_lines(s, {200: 0.1, 500: 0.05}, {500: 0.08})
paint_order(s)
