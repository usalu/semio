"""🪟 A box window of two pine frames in one deep ring leans on a slender A: navy leaves over holo glass, the espagnolette as the cyan line down the middle, one bay empty, one pane split, the sawn lug in magenta.

See ../styles-brief.md and ../style-notes-futuristic.md.
"""
import sys
from pathlib import Path
K = next(p for p in Path(__file__).resolve().parents if (p / "slot.py").is_file())
sys.path.insert(0, str(K.parents[2] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️futuristic"))
from plant_studio import Plant
from fine_lines import fine_lines
from paint_order import paint_order

s = Plant("reclaimed-box-window", "painted-pine", "window-glass", "🧱️components")
s.cut("""
cross rack runner-a D@rack-steel|.005 .065 0 -.24 0 .61 .01 .62 .06 .62 .06 -.25 .01 -.25|.005 .065 0 -.23 0 .6 .02 .62 .06 .62 .06 -.25 .02 -.25|-|-
cross rack runner-b D@rack-steel|1.035 1.095 0 -.24 0 .61 .01 .62 .06 .62 .06 -.25 .01 -.25|1.035 1.095 0 -.23 0 .6 .02 .62 .06 .62 .06 -.25 .02 -.25|-|-
cross rack a-frame-a H@rack-steel|.01 .06 .06 .1115 1.875 .2703 1.885 .2803 1.885 .3625 1.875 .3725 .06 .5312 .06 .4812 1.62 .3447 1.62 .2982 .06 .1617|.01 .06 .06 .1115 1.865 .2694 1.885 .2894 1.885 .3534 1.865 .3734 .06 .5312 .06 .4812 1.55 .3508 1.55 .2921 .06 .1617|-|-
cross rack a-frame-b H@rack-steel|1.04 1.09 .06 .1115 1.875 .2703 1.885 .2803 1.885 .3625 1.875 .3725 .06 .5312 .06 .4812 1.62 .3447 1.62 .2982 .06 .1617|1.04 1.09 .06 .1115 1.865 .2694 1.885 .2894 1.885 .3534 1.865 .3734 .06 .5312 .06 .4812 1.55 .3508 1.55 .2921 .06 .1617|-|-
cross rack trestle-a H@rack-steel|-|-|.005 .065 0 .1063 0 .1663 1.7726 .3214 0 .4764 0 .62 .06 .62 .06 .5312 1.845 .375 1.885 .335 1.885 .3078 1.845 .2677|-.0025 .0725 0 .1063 0 .2063 1.3154 .3214 0 .4365 0 .62 .075 .62 .075 .5299 1.855 .3741 1.885 .3441 1.885 .2987 1.855 .2686
cross rack trestle-b H@rack-steel|-|-|1.035 1.095 0 .1063 0 .1663 1.7726 .3214 0 .4764 0 .62 .06 .62 .06 .5312 1.845 .375 1.885 .335 1.885 .3078 1.845 .2677|1.0275 1.1025 0 .1063 0 .2063 1.3154 .3214 0 .4365 0 .62 .075 .62 .075 .5299 1.855 .3741 1.885 .3441 1.885 .2987 1.855 .2686
cross rack skid-a D@rack-steel|-|-|.005 .065 0 -.25 0 .1063 .1 .115 .12 -.114 .06 -.114 .06 -.25|-.0025 .0725 0 -.25 0 .1063 .12 .1168 .12 -.114 .075 -.114 .075 -.25
cross rack skid-b D@rack-steel|-|-|1.035 1.095 0 -.25 0 .1063 .1 .115 .12 -.114 .06 -.114 .06 -.25|1.0275 1.1025 0 -.25 0 .1063 .12 .1168 .12 -.114 .075 -.114 .075 -.25
cross rack strut-a L@rack-steel|.015 .055 .8 .2264 .85 .2308 .85 .4119 .8 .4163|-|-|-
cross rack strut-b L@rack-steel|1.045 1.085 .8 .2264 .85 .2308 .85 .4119 .8 .4163|-|-|-
cross rack ridge D@rack-steel|.06 1.04 1.835 .3064 1.845 .2964 1.875 .2964 1.885 .3064 1.885 .3364 1.875 .3464 1.845 .3464 1.835 .3364|.06 1.04 1.835 .2964 1.885 .2964 1.885 .3464 1.835 .3464|.065 1.035 1.825 .2914 1.885 .2914 1.885 .3514 1.825 .3514|.0725 1.0275 1.81 .284 1.885 .284 1.885 .359 1.81 .359
cross rack tie-front L@rack-steel|.065 1.035 0 -.175 0 -.125 .04 -.125 .05 -.135 .05 -.165 .04 -.175|.065 1.035 0 -.175 0 -.125 .05 -.125 .05 -.175|-|-
cross rack tie-rear L@rack-steel|.065 1.035 0 .495 0 .545 .04 .545 .05 .535 .05 .505 .04 .495|.065 1.035 0 .495 0 .545 .05 .545 .05 .495|-|-
cross bearer-a wedge-a L@bearer-softwood|0 .1 0 -.114 .05 -.114 .06 -.104 .041 .115 0 .115|0 .1 0 -.114 .06 -.114 .04 .115 0 .115|-|-
cross bearer-b wedge-b L@bearer-softwood|0 .1 0 -.114 .05 -.114 .06 -.104 .041 .115 0 .115|0 .1 0 -.114 .06 -.114 .04 .115 0 .115|-|-
facet window outer-low D|.07 .115 0 -.89 .01 -.9 1.09 -.9 1.1 -.89 1.01 -.81 .09 -.81 .09 .81 0 .89|.07 .115 0 -.88 .02 -.9 1.08 -.9 1.1 -.88 1.01 -.81 .09 -.81 .09 .81 0 .88 0 .54 -.06 .54 -.08 .515 -.06 .49 0 .49|-|-
facet window outer-high H|.07 .115 1.1 -.89 1.1 .89 1.09 .9 .01 .9 0 .89 .09 .81 1.01 .81 1.01 -.81|.07 .115 1.1 -.88 1.1 -.51 1.16 -.51 1.18 -.485 1.16 -.46 1.1 -.46 1.1 .49 1.16 .49 1.18 .515 1.16 .54 1.1 .54 1.1 .88 1.08 .9 .02 .9 0 .88 .09 .81 1.01 .81 1.01 .39 .09 .39 .09 .3 1.01 .3 1.01 -.81|-|-
facet window outer-transom H|.07 .115 .09 .3 1.01 .3 1.01 .39 .09 .39|-|-|-
facet window lining-low H|-.07 .07 0 -.89 .01 -.9 1.09 -.9 1.1 -.89 1.07 -.87 .03 -.87 .03 .87 0 .89|-.07 .07 0 -.88 .02 -.9 1.08 -.9 1.1 -.88 1.06 -.86 .04 -.86 .04 .86 0 .88|-|-
facet window lining-high D|-.07 .07 1.1 -.89 1.1 .89 1.09 .9 .01 .9 0 .89 .03 .87 1.07 .87 1.07 -.87|-.07 .07 1.1 -.88 1.1 .88 1.08 .9 .02 .9 0 .88 .04 .86 1.06 .86 1.06 -.86|-|-
facet window inner-low D|-.115 -.07 0 -.89 .01 -.9 1.09 -.9 1.1 -.89 1.055 -.855 .045 -.855 .045 .855 0 .89|-.115 -.07 0 -.88 .02 -.9 1.08 -.9 1.1 -.88 1.05 -.85 .05 -.85 .05 .85 0 .88|-|-
facet window inner-high L|-.115 -.07 1.1 -.89 1.1 .89 1.09 .9 .01 .9 0 .89 .045 .855 1.055 .855 1.055 -.855|-.115 -.07 1.1 -.88 1.1 .88 1.08 .9 .02 .9 0 .88 .05 .85 1.05 .85 1.05 .38 .05 .38 .05 .31 1.05 .31 1.05 -.85|-|-
facet window inner-transom L|-.115 -.07 .045 .31 1.055 .31 1.055 .375 .045 .375|-|-|-
facet window ring-low D|-|-|-.115 .115 0 -.86 .04 -.9 1.06 -.9 1.1 -.86 1.01 -.81 .09 -.81 .09 .81 0 .86|-.115 .115 0 -.85 .05 -.9 1.05 -.9 1.1 -.85 1 -.8 .1 -.8 .1 .8 0 .85 0 .555 -.09 .555 -.09 .48 0 .48 0 -.445 -.045 -.445 -.045 -.52 0 -.52
facet window ring-high L|-|-|-.115 .115 1.1 -.86 1.1 .86 1.06 .9 .04 .9 0 .86 .09 .81 1.01 .81 1.01 .39 .09 .39 .09 .3 1.01 .3 1.01 -.81|-.115 .115 1.1 -.85 1.1 -.52 1.19 -.52 1.19 -.445 1.1 -.445 1.1 .48 1.19 .48 1.19 .555 1.1 .555 1.1 .85 1.05 .9 .05 .9 0 .85 .1 .8 1 .8 1 .395 .1 .395 .1 .295 1 .295 1 -.8
facet window inner-top-comb H|-.133 -.095 .033 .375 1.067 .375 1.067 .812 1.012 .812 1.012 .43 .605 .43 .605 .812 .495 .812 .495 .43 .088 .43 .088 .812 .033 .812|-.133 -.095 .033 .38 1.067 .38 1.067 .867 1.007 .867 1.007 .44 .61 .44 .61 .867 .49 .867 .49 .44 .093 .44 .093 .867 .033 .867|-|-
facet window inner-top-rail H|-.133 -.095 .033 .812 1.067 .812 1.067 .857 1.057 .867 .043 .867 .033 .857|-|-|-
facet window inner-top-glass O|-.108 -.105 .078 .42 1.022 .42 1.022 .822 .078 .822|-.108 -.102 .093 .44 1.007 .44 1.007 .85 .093 .85|-|-
facet window outer-top-comb L|.052 .09 .075 .375 1.025 .375 1.025 .77 .97 .77 .97 .43 .605 .43 .605 .77 .495 .77 .495 .43 .13 .43 .13 .77 .075 .77|.052 .09 .075 .375 1.025 .375 1.025 .825 .965 .825 .965 .435 .61 .435 .61 .825 .49 .825 .49 .435 .135 .435 .135 .825 .075 .825|-|-
facet window outer-top-rail L|.052 .09 .075 .77 1.025 .77 1.025 .815 1.015 .825 .085 .825 .075 .815|-|-|-
facet window outer-top-glass O|.077 .08 .12 .42 .98 .42 .98 .78 .12 .78|.075 .081 .135 .435 .965 .435 .965 .81 .135 .81|-|-
facet window top-glass O|-|-|.07 .08 .09 .39 1.01 .39 1.01 .81 .09 .81|.055 .07 .1 .395 1 .395 1 .8 .1 .8
facet window lug-sawn M@wrought-iron|.043 .059 0 -.505 0 -.465 -.02 -.465 -.03 -.475 -.03 -.505|.07 .095 0 -.51 0 -.46 -.02 -.46 -.04 -.48 -.04 -.51|.02 .08 0 -.515 0 -.455 -.015 -.455 -.045 -.485 -.045 -.515|-
facet window lug-a-high D@wrought-iron|.043 .059 0 .495 0 .535 -.08 .535 -.065 .515 -.08 .495|-|.02 .08 0 .485 0 .545 -.08 .545 -.08 .485|-
facet window lug-b-low D@wrought-iron|.043 .059 1.1 -.505 1.18 -.505 1.165 -.485 1.18 -.465 1.1 -.465|-|.02 .08 1.1 -.515 1.18 -.515 1.18 -.455 1.1 -.455|-
facet window lug-b-high D@wrought-iron|.043 .059 1.1 .495 1.18 .495 1.165 .515 1.18 .535 1.1 .535|-|.02 .08 1.1 .485 1.18 .485 1.18 .545 1.1 .545|-
facet window crust-a-high O@lime-mortar|.039 .063 -.06 .491 -.03 .491 -.03 .539 -.06 .539|-|-|-
facet window crust-b-low O@lime-mortar|.039 .063 1.13 -.509 1.16 -.509 1.16 -.461 1.13 -.461|-|-|-
facet window crust-b-high O@lime-mortar|.039 .063 1.13 .491 1.16 .491 1.16 .539 1.13 .539|-|-|-
facet window flake-sill O@painted-pine|-.117 -.115 .2 -.895 .2 -.873 .4 -.873 .42 -.895|-|-|-
cross window smear-jamb-low O@lime-mortar|1.1 1.102 -.74 -.02 -.7 -.04 -.5 -.04 -.46 -.01 -.46 .02 -.58 .035 -.74 .035|-|-|-
cross window smear-jamb-mid O@lime-mortar|1.1 1.102 -.2 -.035 -.02 -.035 .02 -.005 .02 .03 -.1 .03 -.13 .01 -.2 .01|-|-|-
cross window smear-jamb-high O@lime-mortar|1.1 1.102 .36 -.01 .4 -.04 .66 -.04 .7 -.01 .7 .04 .52 .04 .5 .025 .36 .025|-|-|-
slab window smear-head O@lime-mortar|.9 .902 .3 -.04 .62 -.04 .66 -.01 .66 .035 .48 .035 .45 .015 .3 .015|-|-|-
cross window nail-low-in C@wrought-iron|1.1 1.104 -.811 -.067 -.789 -.067 -.789 -.045 -.811 -.045|-|-|-
cross window nail-low-out C@wrought-iron|1.1 1.104 -.811 .045 -.789 .045 -.789 .067 -.811 .067|-|-|-
cross window nail-mid-in C@wrought-iron|1.1 1.104 -.071 -.067 -.049 -.067 -.049 -.045 -.071 -.045|-|-|-
cross window nail-mid-out C@wrought-iron|1.1 1.104 -.071 .045 -.049 .045 -.049 .067 -.071 .067|-|-|-
cross window nail-high-in C@wrought-iron|1.1 1.104 .769 -.067 .791 -.067 .791 -.045 .769 -.045|-|-|-
cross window nail-high-out C@wrought-iron|1.1 1.104 .769 .045 .791 .045 .791 .067 .769 .067|-|-|-
facet inner-a inner-a-low H|-.007 .031 0 -.514 0 -.017 .01 -.007 1.167 -.007 1.177 -.017 1.122 -.062 .055 -.062 .055 -.469|-.007 .031 0 -.504 0 -.027 .02 -.007 1.157 -.007 1.177 -.027 1.117 -.067 .06 -.067 .06 -.464|-|-
facet inner-a inner-a-high H|-.007 .031 1.177 -.017 1.177 -.514 1.167 -.524 .01 -.524 0 -.514 .055 -.469 1.122 -.469 1.122 -.062|-.007 .031 1.177 -.027 1.177 -.504 1.157 -.524 .02 -.524 0 -.504 .06 -.464 1.117 -.464 1.117 -.067|-|-
facet inner-a inner-a-leaf H|-|-|0 .04 .057 -.524 .057 -.104 .097 -.064 1.127 -.064 1.167 -.104 1.167 -.524 1.107 -.524 1.107 -.124 .117 -.124 .117 -.524|-
facet inner-a inner-a-pane O|.0165 .0225 .045 -.479 .885 -.479 .78 -.4 .78 -.052 .045 -.052|.015 .023 .06 -.464 .78 -.464 .78 -.067 .06 -.067|.012 .026 .117 -.524 .8 -.524 .8 -.124 .117 -.124|.02 .06 .067 -.524 .067 -.074 .76 -.074 .76 -.524
facet inner-a inner-a-bare V|.0165 .0225 .885 -.479 1.132 -.479 1.132 -.2 1.03 -.052 .78 -.052 .78 -.4|.015 .023 .78 -.464 1.117 -.464 1.117 -.067 .78 -.067|.012 .026 .8 -.524 1.107 -.524 1.107 -.124 .8 -.124|.02 .06 .76 -.524 .76 -.074 1.162 -.074 1.162 -.524
facet inner-a inner-a-tooth O|.0165 .0225 1.132 -.2 1.132 -.052 1.03 -.052|-|-|-
facet inner-a flake-a-rail O@painted-pine|-.009 -.007 .01 -.46 .01 -.3 .025 -.285 .045 -.285 .045 -.36 .03 -.375 .03 -.46|-|-|-
facet inner-a flake-a-rail-short O@painted-pine|-.009 -.007 .012 -.21 .012 -.1 .042 -.1 .042 -.18 .027 -.21|-|-|-
facet inner-a flake-a-stile O@painted-pine|-.009 -.007 .075 -.05 .075 -.018 .26 -.018 .29 -.035 .29 -.05|-|-|-
facet inner-a inner-a-hinge-low C@wrought-iron|-.008 .008 .15 -.008 .22 -.008 .22 .008 .15 .008|-|-|-
facet inner-a inner-a-hinge-high C@wrought-iron|-.008 .008 .96 -.008 1.03 -.008 1.03 .008 .96 .008|-|-|-
facet inner-b inner-b-low H|-.007 .031 0 .514 .055 .469 .055 .062 1.122 .062 1.177 .017 1.167 .007 .01 .007 0 .017|-.007 .031 0 .504 .06 .464 .06 .067 1.117 .067 1.177 .027 1.157 .007 .02 .007 0 .027|-|-
facet inner-b inner-b-high H|-.007 .031 1.177 .017 1.122 .062 1.122 .469 .055 .469 0 .514 .01 .524 1.167 .524 1.177 .514|-.007 .031 1.177 .027 1.117 .067 1.117 .464 .06 .464 0 .504 .02 .524 1.157 .524 1.177 .504|-|-
facet inner-b inner-b-leaf H|-|-|0 .04 .057 .524 .117 .524 .117 .124 1.107 .124 1.107 .524 1.167 .524 1.167 .104 1.127 .064 .097 .064 .057 .104|-
facet inner-b inner-b-pane O|-|-|.012 .026 .117 .124 1.107 .124 1.107 .524 .117 .524|.02 .06 .067 .074 1.162 .074 1.162 .524 .067 .524
facet inner-b shard-low O|.0165 .0225 .045 .052 .045 .479 1.075 .479 .848 .252 .788 .252 .588 .052|.015 .023 .06 .067 .06 .464 1.01 .464 .613 .067|-|-
facet inner-b shard-high V|.0165 .0225 .612 .052 .795 .235 .855 .235 1.099 .479 1.132 .479 1.132 .052|.015 .023 .648 .067 1.045 .464 1.117 .464 1.117 .067|-|-
facet inner-b flake-b-rail O@painted-pine|-.009 -.007 .01 .07 .01 .26 .025 .275 .045 .275 .045 .15 .03 .135 .03 .07|-|-|-
facet inner-b flake-b-rail-short O@painted-pine|-.009 -.007 .012 .34 .012 .45 .027 .45 .042 .435 .042 .34|-|-|-
facet inner-b flake-b-stile O@painted-pine|-.009 -.007 .26 .018 .26 .05 .37 .05 .4 .035 .4 .018|-|-|-
facet inner-b inner-strip L|-.019 -.007 0 .5115 .01 .5015 1.167 .5015 1.177 .5115 1.177 .5365 1.167 .5465 .01 .5465 0 .5365|-|-|-
facet inner-b inner-bolt C@wrought-iron|-.031 -.019 -.008 .5165 1.185 .5165 1.185 .5315 -.008 .5315|-.031 -.007 0 .509 1.177 .509 1.177 .539 0 .539|-.03 0 .057 .499 1.167 .499 1.167 .549 .057 .549|-.02 .02 .067 .4865 1.162 .4865 1.162 .5615 .067 .5615
facet inner-b inner-gear D@wrought-iron|-.035 -.031 .547 .514 .557 .504 .617 .504 .627 .514 .627 .534 .617 .544 .557 .544 .547 .534|-|-|-
facet inner-b inner-b-hinge-low C@wrought-iron|-.008 .008 .15 -.008 .22 -.008 .22 .008 .15 .008|-|-|-
facet inner-b inner-b-hinge-high C@wrought-iron|-.008 .008 .96 -.008 1.03 -.008 1.03 .008 .96 .008|-|-|-
facet handle-inner inner-lever D@wrought-iron|-.006 .006 .01 .008 .01 -.008 -.1 -.008 -.108 -.014 -.124 -.014 -.132 -.006 -.132 .006 -.124 .014 -.108 .014 -.1 .008|-.008 .008 .01 .015 .01 -.015 -.105 -.015 -.13 0 -.105 .015|-|-
facet outer-a outer-a-low L|-.011 .027 0 -.472 0 -.017 .01 -.007 1.13 -.007 1.14 -.017 1.085 -.062 .055 -.062 .055 -.427|-.011 .027 0 -.462 0 -.027 .02 -.007 1.12 -.007 1.14 -.027 1.08 -.067 .06 -.067 .06 -.422|-|-
facet outer-a outer-a-high L|-.011 .027 1.14 -.017 1.14 -.472 1.13 -.482 .01 -.482 0 -.472 .055 -.427 1.085 -.427 1.085 -.062|-.011 .027 1.14 -.027 1.14 -.462 1.12 -.482 .02 -.482 0 -.462 .06 -.422 .71 -.422 .71 -.067 .74 -.067 .74 -.422 1.08 -.422 1.08 -.067|-|-
facet outer-a outer-a-leaf L|-|-|-.011 .027 .015 -.482 .015 -.062 .055 -.022 1.085 -.022 1.125 -.062 1.125 -.482 1.065 -.482 1.065 -.082 .76 -.082 .76 -.482 .7 -.482 .7 -.082 .075 -.082 .075 -.482|-
facet outer-a outer-a-bar H|-.011 .027 .71 -.427 .74 -.427 .74 -.062 .71 -.062|-|-|-
facet outer-a outer-a-pane O|.012 .019 .045 -.437 .72 -.437 .72 -.052 .045 -.052|.012 .02 .06 -.422 .71 -.422 .71 -.067 .06 -.067|.004 .018 .075 -.482 .7 -.482 .7 -.082 .075 -.082|-
facet outer-a outer-a-sheet V|-|-|-|-.02 .02 .025 -.482 .025 -.032 .72 -.032 .72 -.482
facet outer-a flake-oa-stile O@painted-pine|.027 .029 .08 -.058 .08 -.028 .22 -.028 .25 -.043 .25 -.058|-|-|-
facet outer-a bay-shard-low O|.012 .019 .74 -.427 .83 -.427 .74 -.36|-|-|-
facet outer-a bay-shard-high O|.012 .019 1.085 -.062 1.085 -.15 1.02 -.062|-|-|-
slab outer-a drip H|-.482 -.007 .02 .027 .06 .027 .02 .062|-.482 -.007 .02 .027 .06 .027 .02 .062|-.482 -.022 .015 .027 .075 .027 .015 .077|-
facet outer-b outer-b-low L|-.011 .027 0 .472 .055 .427 .055 .062 1.085 .062 1.14 .017 1.13 .007 .01 .007 0 .017|-.011 .027 0 .462 .06 .422 .06 .067 1.08 .067 1.14 .027 1.12 .007 .02 .007 0 .027|-|-
facet outer-b outer-b-high L|-.011 .027 1.14 .017 1.085 .062 1.085 .427 .055 .427 0 .472 .01 .482 1.13 .482 1.14 .472|-.011 .027 1.14 .027 1.08 .067 1.08 .422 .74 .422 .74 .067 .71 .067 .71 .422 .06 .422 0 .462 .02 .482 1.12 .482 1.14 .462|-|-
facet outer-b outer-b-leaf L|-|-|-.011 .027 .015 .022 .015 .442 .055 .482 1.085 .482 1.125 .442 1.125 .022 1.065 .022 1.065 .422 .075 .422 .075 .022|-
facet outer-b outer-b-bar H|-.011 .027 .71 .062 .74 .062 .74 .427 .71 .427|-|-|-
facet outer-b outer-b-pane O|.012 .019 .045 .052 1.095 .052 1.095 .437 .045 .437|.012 .02 .06 .067 1.08 .067 1.08 .422 .06 .422|.004 .018 .075 .022 1.065 .022 1.065 .422 .075 .422|-
facet outer-b outer-b-sheet V|-|-|-|-.02 .02 .025 .032 .025 .482 1.12 .482 1.12 .032
facet outer-b flake-ob-rail O@painted-pine|.027 .029 .018 .06 .018 .31 .033 .31 .048 .295 .048 .16 .038 .15 .038 .06|-|-|-
facet outer-b outer-strip D|-.023 -.011 0 .4695 .01 .4595 1.13 .4595 1.14 .4695 1.14 .4945 1.13 .5045 .01 .5045 0 .4945|-|-|-
facet outer-b outer-bolt C@wrought-iron|-.035 -.023 -.008 .4745 1.148 .4745 1.148 .4895 -.008 .4895|-.035 -.011 0 .467 1.14 .467 1.14 .497 0 .497|-|-
facet handle-outer outer-lever D@wrought-iron|-.006 .006 .01 .008 .01 -.008 -.1 -.008 -.108 -.014 -.124 -.014 -.132 -.006 -.132 .006 -.124 .014 -.108 .014 -.1 .008|-.008 .008 .01 .015 .01 -.015 -.105 -.015 -.13 0 -.105 .015|-|-
""")
s.finish(
    ["A dismantled box window leans on its slender A-frame: two pine frames in one deep navy ring, hull leaves over holo glass, and the espagnolette bolt as one cyan line down the middle of the casement pair.",
     "Ein ausgebautes Kastenfenster lehnt an seinem schlanken A-Bock: zwei Kiefernrahmen in einem tiefen marineblauen Ring, Flügel im Hüllenblau über Holo-Glas und die Baskülstange als eine zyanblaue Linie in der Mitte des Flügelpaars.",
     "A tall casement pair under a broad transom with two squat transom lights; the ring shaded in two L plates, dark at sill and hinge side a, lit at head and side b; the outer leaves a step paler than the inner ones, the upper bay of one of them empty, one inner pane split along a stepped 45° seam, three fishtail lugs and the sawn one in magenta.",
     "Ein hohes Flügelpaar unter einem breiten Kämpfer mit zwei gedrungenen Oberlichtern; der Ring in zwei L-Platten schattiert, dunkel an Sohle und Bandseite a, hell an Kopf und Seite b; die äußeren Flügel eine Stufe blasser als die inneren, das obere Feld des einen leer, eine innere Scheibe entlang einer gestuften 45°-Fuge gespalten, drei Schwalbenschwanz-Bankeisen und das abgesägte in Magenta."],
    [["Outer frame, lining and inner frame as three rings of two mitred L plates each with chamfered corners, the lining thickened inward to 30 mm; inner transom widened to 65 mm and the inner leaves shortened below it; each pair of transom lights as one comb plate with a top rail and one sheet of glass; each leaf as two L plates, the crack as an open seam of 17 mm with one step, two glass teeth in the empty bay, the inner pane in front of that bay as a visor field of its own with the two teeth cut into it as holo, paint flakes as nine holo chips 2 mm proud on the lower rails and stiles of the leaves and on the sill, mortar smears as four holo patches on the back of the lining at jamb b and head, six cyan nail heads of 22 mm along both edges of that jamb, drip as a wedge, bolts as cyan strips of 15 mm on their cover strips, levers as dark bars with an octagonal knob, inner hinges as cyan dashes, mortar crust as holo bands on three lugs; each trestle as an inverted V with a gusset at the apex.",
      "Außenrahmen, Futter und Innenrahmen als drei Ringe aus je zwei L-Platten auf Gehrung mit gefasten Ecken, das Futter nach innen auf 30 mm verstärkt; innerer Kämpfer auf 65 mm verbreitert und die Innenflügel darunter gekürzt; jedes Oberlichtpaar als eine Kammplatte mit Oberschenkel und einer Glastafel; jeder Flügel als zwei L-Platten, der Sprung als offene Fuge von 17 mm mit einer Stufe, zwei Glaszacken im leeren Feld, die innere Scheibe vor diesem Feld als eigenes Visierfeld, in das die zwei Zacken als Holo geschnitten sind, Farbschuppen als neun Holo-Splitter 2 mm erhaben auf den unteren Schenkeln und Höhenschenkeln der Flügel und auf der Sohle, Mörtelschlieren als vier Holo-Flecken auf dem Futterrücken an Seite b und Kopf, sechs zyanblaue Nagelköpfe von 22 mm entlang beider Kanten dieser Seite, Wetterschenkel als Keil, Stangen als zyanblaue Streifen von 15 mm auf ihren Schlagleisten, Hebel als dunkle Stäbe mit achteckigem Knauf, innere Bänder als zyanblaue Striche, Mörtelkruste als Holo-Bänder auf drei Bankeisen; jeder Bock als umgekehrtes V mit Knotenblech am First.",
      "Rebates and glazing rebates, putty fillets, mortar smears and nail heads on jamb a, outer hinges and outer gear case, keeps, turn buttons, branches of the crack.",
      "Fälze und Kittfälze, Kittfasen, Mörtelschlieren und Nagelköpfe an Seite a, äußere Bänder und äußerer Getriebekasten, Schließbleche, Vorreiber, Verästelung des Sprungs."],
     ["Transoms drawn into the lit L plates as arms, the three whole lugs into the outer ring as pointed tabs; transom lights as one comb each without top rail, stiles 60 mm; glazing bars as arms of the outer leaves; cover strip and bolt as one cyan strip of 30 mm; the crack as a straight seam of 25 mm; the inner pane in front of the empty bay as a visor field; levers as pointed bars 30 mm wide; lining 40 mm.",
      "Kämpfer als Arme in die hellen L-Platten gezeichnet, die drei ganzen Bankeisen als spitze Laschen in den äußeren Ring; Oberlichter als je ein Kamm ohne Oberschenkel, Schenkel 60 mm; Sprossen als Arme der Außenflügel; Schlagleiste und Stange als ein zyanblauer Streifen von 30 mm; der Sprung als gerade Fuge von 25 mm; die innere Scheibe vor dem leeren Feld als Visierfeld; Hebel als spitze Stäbe von 30 mm Breite; Futter 40 mm.",
      "Cross struts of the A, hinges, gear case, mortar crust, glass teeth, paint flakes, mortar smears, nail heads, chamfered rail ends.",
      "Querstreben des A, Bänder, Getriebekasten, Mörtelkruste, Glaszacken, Farbschuppen, Mörtelschlieren, Nagelköpfe, gefaste Schenkelenden."],
     ["The box as one ring of full depth in two L plates with the transom as arm, the leaves set into its opening; each leaf one plate open towards the meeting side (inner pair and outer a) or towards the hinge (outer b) over its pane, the pane of outer a ending at the glazing bar and the inner pane in front of the empty bay a visor field; one sheet for the transom lights; bolt 50 mm wide; levers as dark nodes of 60 mm; lugs as blocks 60 mm high, the sawn one cut at 45° in magenta; each trestle an A with its rear foot and legs of 60 mm, the front foot with the wedge a dark skid of its own.",
      "Der Kasten als ein Ring voller Tiefe aus zwei L-Platten mit dem Kämpfer als Arm, die Flügel in seine Öffnung gesetzt; jeder Flügel eine Platte, offen zur Schlagseite (inneres Paar und außen a) oder zum Band (außen b), über seiner Scheibe, die Scheibe von außen a endet an der Sprosse, und die innere Scheibe vor dem leeren Feld ist ein Visierfeld; eine Tafel für die Oberlichter; Stange 50 mm breit; Hebel als dunkle Knoten von 60 mm; Bankeisen als 60 mm hohe Klötze, das abgesägte mit 45°-Schnitt in Magenta; jeder Bock ein A mit hinterem Fuß und Beinen von 60 mm, der vordere Fuß mit dem Keil eine eigene dunkle Kufe.",
      "Lining and second frame as rings of their own, crack, transom light frames, outer bolt, base ties, the runner between the legs.",
      "Futter und zweiter Rahmen als eigene Ringe, Sprung, Oberlichtrahmen, äußere Stange, Fußriegel, die Kufe zwischen den Beinen."],
     ["Ring members 100 mm with the lugs as tabs of 75 mm, the sawn one half as long; each leaf one sheet, the inner pair holo, the outer pair visor, outer a ending below its empty bay and the inner sheet in front of it visor from there up; the bolt as a cyan band of 75 mm between the inner sheets; trestles 75 mm thick with legs of 100 mm, the wedges as bumps on the dark front skids.",
      "Ringglieder 100 mm mit den Bankeisen als Laschen von 75 mm, das abgesägte halb so lang; jeder Flügel eine Tafel, das innere Paar Holo, das äußere Visier, außen a endet unter seinem leeren Feld, und die innere Tafel davor ist von dort an Visier; die Stange als zyanblaues Band von 75 mm zwischen den inneren Tafeln; Böcke 75 mm stark mit Beinen von 100 mm, die Keile als Höcker auf den dunklen vorderen Kufen.",
      "Leaf frames, glazing bar, drip, levers, magenta, second transom glass.",
      "Flügelrahmen, Sprosse, Wetterschenkel, Hebel, Magenta, zweites Oberlichtglas."]])
fine_lines(s, {100: 0.14, 200: 0.09, 500: 0.04}, {500: 0.06})
paint_order(s)
