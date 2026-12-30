"""🚪 A four-panel softwood door leans in its own frame against an A-shaped timber rack: pale stiles around deep coffers in a navy portal, the brass plate and drooping lever as the cyan light, the scuffed foot as a holo band.

See ../styles-brief.md and ../style-notes-futuristic.md.
"""
import sys
from pathlib import Path
K = next(p for p in Path(__file__).resolve().parents if (p / "slot.py").is_file())
sys.path.insert(0, str(K.parents[2] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️futuristic"))
from plant_studio import Plant
from fine_lines import fine_lines
from paint_order import paint_order

s = Plant("reclaimed-panel-door", "painted-softwood", "tarnished-brass", "🧱️components")
s.cut("""
cross rack bearer-1 D@sawn-softwood|.085 .185 0 -.45 0 .45 .065 .45 .08 .435 .08 -.45|.085 .185 0 -.45 0 .45 .06 .45 .08 .43 .08 -.45|.085 .185 0 -.45 0 .45 .04 .45 .08 .41 .08 -.45|.085 .21 0 -.45 0 .45 .03 .45 .08 .4 .08 -.45
cross rack bearer-2 D@sawn-softwood|1.015 1.115 0 -.45 0 .45 .065 .45 .08 .435 .08 -.45|1.015 1.115 0 -.45 0 .45 .06 .45 .08 .43 .08 -.45|1.015 1.115 0 -.45 0 .45 .04 .45 .08 .41 .08 -.45|.99 1.115 0 -.45 0 .45 .03 .45 .08 .4 .08 -.45
cross rack stop-batten L@sawn-softwood|.085 1.115 .08 -.45 .08 -.41 .112 -.41 .12 -.418 .12 -.45|.085 1.115 .08 -.45 .08 -.4 .115 -.4 .13 -.415 .13 -.45|-|-
cross rack post-1 H@sawn-softwood|.105 .165 .08 -.22 .08 -.139 2.05 .1377 2.05 .0769 2.03 .0541|.105 .165 .08 -.22 .08 -.139 2.05 .1377 2.05 .0969 2.01 .0513|-|-
cross rack post-2 H@sawn-softwood|1.035 1.095 .08 -.22 .08 -.139 2.05 .1377 2.05 .0769 2.03 .0541|1.035 1.095 .08 -.22 .08 -.139 2.05 .1377 2.05 .0969 2.01 .0513|-|-
cross rack strut-1 D@sawn-softwood|.105 .165 .08 .365 .08 .445 1.5 .0604 1.4 .0463 .1 .3503|.105 .165 .08 .375 .08 .445 1.5 .0604 1.4 .0463 .12 .3456|-|-
cross rack strut-2 D@sawn-softwood|1.035 1.095 .08 .365 .08 .445 1.5 .0604 1.4 .0463 .1 .3503|1.035 1.095 .08 .375 .08 .445 1.5 .0604 1.4 .0463 .12 .3456|-|-
cross rack trestle-1 H@sawn-softwood|-|-|.105 .165 .08 -.22 2.05 .0569 2.05 .1377 1.5 .0604 .08 .445 .08 .355 1.4 .0463 .08 -.139|.085 .21 .08 -.22 2.05 .0569 2.05 .1819 1.5 .1046 .08 .445 .08 .305 1.132 .0529 .08 -.095
cross rack trestle-2 H@sawn-softwood|-|-|1.035 1.095 .08 -.22 2.05 .0569 2.05 .1377 1.5 .0604 .08 .445 .08 .355 1.4 .0463 .08 -.139|.99 1.115 .08 -.22 2.05 .0569 2.05 .1819 1.5 .1046 .08 .445 .08 .305 1.132 .0529 .08 -.095
cross rack rail-top L@sawn-softwood|.008 1.192 1.95 .1236 1.95 .1536 1.85 .1396 1.85 .1095|0 1.2 1.95 .1236 1.95 .1536 1.85 .1396 1.85 .1095|0 1.2 1.95 .1236 1.95 .1736 1.85 .1596 1.85 .1095|0 1.2 1.96 .1693 1.96 .2443 1.84 .2274 1.84 .1524
cross rack rail-low L@sawn-softwood|.008 1.192 .7 -.0521 .7 -.0221 .6 -.0361 .6 -.0661|0 1.2 .7 -.0521 .7 -.0221 .6 -.0361 .6 -.0661|0 1.2 .7 -.0521 .7 -.0021 .6 -.0161 .6 -.0661|-
cross rack grain-top-1 O@sawn-softwood|0 .008 1.95 .1236 1.95 .1536 1.85 .1396 1.85 .1095|-|-|-
cross rack grain-top-2 O@sawn-softwood|1.192 1.2 1.95 .1236 1.95 .1536 1.85 .1396 1.85 .1095|-|-|-
cross rack grain-low-1 O@sawn-softwood|0 .008 .7 -.0521 .7 -.0221 .6 -.0361 .6 -.0661|-|-|-
cross rack grain-low-2 O@sawn-softwood|1.192 1.2 .7 -.0521 .7 -.0221 .6 -.0361 .6 -.0661|-|-|-
cross jamb-hinge lining-hinge D|0 1.992 -.012 -.064 -.006 -.07 .012 -.07 .012 .07 -.006 .07 -.012 .064|-|-|-
cross jamb-lock lining-lock D|0 1.992 .012 -.064 .006 -.07 -.012 -.07 -.012 .07 .006 .07 .012 .064|-|-|-
cross frame lining-head D|0 .885 1.992 -.152 1.998 -.158 2.016 -.158 2.016 -.018 1.998 -.018 1.992 -.024|-|-|-
cross jamb-hinge angle-hinge H|-|0 1.992 -.012 -.07 .013 -.07 .013 .063 .066 .063 .066 .088 -.012 .088|-|-
cross jamb-lock angle-lock H|-|0 1.992 .012 -.07 -.013 -.07 -.013 .063 -.066 .063 -.066 .088 .012 .088|-|-
cross frame angle-head L|-|-.054 .939 1.992 -.158 1.992 0 2.07 0 2.07 -.025 2.017 -.025 2.017 -.158|-|-
cross jamb-hinge arch-pull-hinge H|0 2.017 .012 -.064 .012 -.096 .073 -.096 .081 -.088 .081 -.064|0 2.017 .013 -.06 .013 -.096 .061 -.096 .081 -.076 .081 -.06|-|-
cross jamb-lock arch-pull-lock H|.09 2.017 -.012 -.064 -.012 -.096 -.073 -.096 -.081 -.088 -.081 -.064|.09 2.017 -.013 -.06 -.013 -.096 -.061 -.096 -.081 -.076 -.081 -.06|-|-
cross frame arch-pull-head L|-.069 .954 2.017 -.158 2.017 -.184 2.077 -.184 2.085 -.176 2.085 -.158|-.069 .954 2.017 -.148 2.017 -.184 2.065 -.184 2.085 -.164 2.085 -.148|-|-
cross jamb-hinge arch-push-hinge H|0 2 .066 .07 .066 .082 .06 .088 -.004 .088 -.004 .07|-|-|-
cross jamb-lock arch-push-lock H|0 2 -.066 .07 -.066 .082 -.06 .088 .004 .088 .004 .07|-|-|-
cross frame arch-push-head L|-.054 .939 2 -.018 2 0 2.064 0 2.07 -.006 2.07 -.018|-|-|-
cross jamb-lock sawn-end O@painted-softwood|.082 .09 -.017 -.074 -.017 -.092 -.071 -.092 -.077 -.086 -.077 -.074|.075 .09 -.018 -.065 -.018 -.091 -.06 -.091 -.076 -.075 -.076 -.065|-|-
cross jamb-hinge post-hinge H|-|-|0 2.016 .012 -.096 .051 -.096 .081 -.066 .081 .088 .012 .088|-
cross jamb-lock post-lock H|-|-|0 2.016 -.012 -.096 -.051 -.096 -.081 -.066 -.081 .088 -.012 .088|-
cross frame head-beam L|-|-|-.069 .954 2.016 -.184 2.055 -.184 2.085 -.154 2.085 0 2.016 0|-
facet frame portal H|-|-|-|-.184 0 -.069 0 .056 0 .056 1.96 .829 1.96 .829 0 .954 0 .954 2.005 .874 2.085 .011 2.085 -.069 2.005
slab jamb-hinge plaster-hinge-1 L@lime-plaster|.012 .03 .41 -.03 .44 -.05 .53 -.05 .58 -.02 .58 .02 .55 .048 .47 .048 .41 .01|.013 .033 .4 -.03 .44 -.05 .55 -.05 .59 -.01 .59 .03 .55 .05 .44 .05 .4 .02|-|-
slab jamb-hinge plaster-hinge-2 L@lime-plaster|.012 .03 1.35 -.02 1.37 -.045 1.44 -.045 1.47 -.02 1.47 .015 1.44 .04 1.39 .04 1.35 .01|-|-|-
slab jamb-lock plaster-lock-1 L@lime-plaster|-.03 -.012 .73 -.02 .75 -.05 .84 -.05 .87 -.02 .87 .02 .85 .05 .77 .05 .73 .01|-|-|-
slab jamb-lock plaster-lock-2 L@lime-plaster|-.03 -.012 1.57 -.03 1.6 -.05 1.74 -.05 1.77 -.02 1.77 .03 1.74 .046 1.62 .046 1.57 0|-.033 -.013 1.56 -.03 1.6 -.05 1.74 -.05 1.78 -.01 1.78 .03 1.74 .05 1.6 .05 1.56 .02|-|-
slab frame plaster-head H@lime-plaster|2.016 2.034 .26 -.12 .29 -.14 .46 -.14 .5 -.1 .5 -.07 .47 -.04 .3 -.04 .26 -.08|-|-|-
facet jamb-hinge nail-hinge-1 D|-.098 -.096 .494 .041 .506 .041 .506 .053 .494 .053|-|-|-
facet jamb-hinge nail-hinge-2 D|-.098 -.096 1.494 .041 1.506 .041 1.506 .053 1.494 .053|-|-|-
facet jamb-lock nail-lock-1 D|-.098 -.096 .594 -.053 .606 -.053 .606 -.041 .594 -.041|-|-|-
facet jamb-lock nail-lock-2 D|-.098 -.096 1.594 -.053 1.606 -.053 1.606 -.041 1.594 -.041|-|-|-
cross jamb-hinge hinge-frame-1 O@painted-hinge-steel|.186 .256 .032 -.0983 .0247 -.091 .0143 -.091 .007 -.0983 .007 -.1087 .0143 -.116 .0247 -.116 .032 -.1087|-|-|-
cross jamb-hinge hinge-frame-2 O@painted-hinge-steel|.941 1.011 .032 -.0983 .0247 -.091 .0143 -.091 .007 -.0983 .007 -.1087 .0143 -.116 .0247 -.116 .032 -.1087|-|-|-
cross jamb-hinge hinge-frame-3 O@painted-hinge-steel|1.696 1.766 .032 -.0983 .0247 -.091 .0143 -.091 .007 -.0983 .007 -.1087 .0143 -.116 .0247 -.116 .032 -.1087|-|-|-
turn leaf hinge-leaf-1 O@painted-hinge-steel|1 .25 .0125 .32 .0125|1 .18 .015 .32 .015|-|-
turn leaf hinge-leaf-2 O@painted-hinge-steel|1 1.005 .0125 1.075 .0125|1 .935 .015 1.075 .015|-|-
turn leaf hinge-leaf-3 O@painted-hinge-steel|1 1.76 .0125 1.83 .0125|1 1.69 .015 1.83 .015|-|-
facet leaf stile-hinge L|-.0065 .0335 .01 -.0075 0 -.0175 0 -.1175 2.01 -.1175 2.01 -.0175 2 -.0075|-.0065 .0335 .02 -.0075 0 -.0275 0 -.1175 2.01 -.1175 2.01 -.0275 1.99 -.0075|-|-
facet leaf stile-lock L|-.0065 .0335 .01 -.8925 0 -.8825 0 -.7825 2.01 -.7825 2.01 -.8825 2 -.8925|-.0065 .0335 .02 -.8925 0 -.8725 0 -.7825 2.01 -.7825 2.01 -.8725 1.99 -.8925|-|-
facet leaf cross-upper H|-.0065 .0335 2.01 -.1175 2.01 -.7825 1.9 -.7825 1.9 -.52 1.88 -.5 1.12 -.5 1.12 -.4 1.88 -.4 1.9 -.38 1.9 -.1175|-.0065 .0335 2.01 -.1175 2.01 -.7825 1.9 -.7825 1.9 -.53 1.87 -.5 1.12 -.5 1.12 -.4 1.87 -.4 1.9 -.37 1.9 -.1175|-|-
facet leaf cross-lower H|-.0065 .0335 1.12 -.1175 1.12 -.7825 .96 -.7825 .96 -.52 .94 -.5 .22 -.5 .2 -.52 .2 -.7825 0 -.7825 0 -.1175 .2 -.1175 .2 -.38 .22 -.4 .94 -.4 .96 -.38 .96 -.1175|-.0065 .0335 1.12 -.1175 1.12 -.7825 .96 -.7825 .96 -.53 .93 -.5 .23 -.5 .2 -.53 .2 -.7825 0 -.7825 0 -.1175 .2 -.1175 .2 -.37 .23 -.4 .93 -.4 .96 -.37 .96 -.1175|-|-
facet leaf panel-upper D|.0075 .0195 1.12 -.1175 1.12 -.7825 1.9 -.7825 1.9 -.1175|0 .025 1.12 -.1175 1.12 -.7825 1.9 -.7825 1.9 -.1175|-|-.0165 -.0065 1.12 -.16 1.12 -.74 1.86 -.74 1.86 -.16
facet leaf panel-lower D|.0075 .0195 .2 -.1175 .2 -.7825 .96 -.7825 .96 -.1175|0 .025 .2 -.1175 .2 -.7825 .96 -.7825 .96 -.1175|-|-.0165 -.0065 .2 -.16 .2 -.74 .96 -.74 .96 -.16
facet leaf field-upper-hinge L|0 .0075 1.185 -.1625 1.165 -.1825 1.165 -.335 1.185 -.355 1.835 -.355 1.855 -.335 1.855 -.1825 1.835 -.1625|-|-|-
facet leaf field-upper-lock L|0 .0075 1.185 -.545 1.165 -.565 1.165 -.7175 1.185 -.7375 1.835 -.7375 1.855 -.7175 1.855 -.565 1.835 -.545|-|-|-
facet leaf field-lower-hinge L|0 .0075 .265 -.1625 .245 -.1825 .245 -.335 .265 -.355 .895 -.355 .915 -.335 .915 -.1825 .895 -.1625|-|-|-
facet leaf field-lower-lock L|0 .0075 .265 -.545 .245 -.565 .245 -.7175 .265 -.7375 .895 -.7375 .915 -.7175 .915 -.565 .895 -.545|-|-|-
facet leaf leaf-slab L|-|-|-.0065 .0435 .04 -.0075 0 -.0475 0 -.8525 .04 -.8925 1.97 -.8925 2.01 -.8525 2.01 -.0475 1.97 -.0075|-.0065 .0685 0 -.0635 0 -.8365 1.874 -.8365 1.954 -.7565 1.954 -.0635
facet leaf coffer-upper-hinge D|-|-|-.0165 -.0065 1.15 -.1175 1.12 -.1475 1.12 -.37 1.15 -.4 1.87 -.4 1.9 -.37 1.9 -.1475 1.87 -.1175|-
facet leaf coffer-upper-lock D|-|-|-.0165 -.0065 1.15 -.5 1.12 -.53 1.12 -.7525 1.15 -.7825 1.87 -.7825 1.9 -.7525 1.9 -.53 1.87 -.5|-
facet leaf coffer-lower-hinge D|-|-|-.0165 -.0065 .23 -.1175 .2 -.1475 .2 -.37 .23 -.4 .93 -.4 .96 -.37 .96 -.1475 .93 -.1175|-
facet leaf coffer-lower-lock D|-|-|-.0165 -.0065 .23 -.5 .2 -.53 .2 -.7525 .23 -.7825 .93 -.7825 .96 -.7525 .96 -.53 .93 -.5|-
facet leaf coffer-push-upper-hinge D|-|-|.0435 .0535 1.15 -.1175 1.12 -.1475 1.12 -.37 1.15 -.4 1.87 -.4 1.9 -.37 1.9 -.1475 1.87 -.1175|-
facet leaf coffer-push-upper-lock D|-|-|.0435 .0535 1.15 -.5 1.12 -.53 1.12 -.7525 1.15 -.7825 1.87 -.7825 1.9 -.7525 1.9 -.53 1.87 -.5|-
facet leaf coffer-push-lower-hinge D|-|-|.0435 .0535 .23 -.1175 .2 -.1475 .2 -.37 .23 -.4 .93 -.4 .96 -.37 .96 -.1475 .93 -.1175|-
facet leaf coffer-push-lower-lock D|-|-|.0435 .0535 .23 -.5 .2 -.53 .2 -.7525 .23 -.7825 .93 -.7825 .96 -.7525 .96 -.53 .93 -.5|-
facet leaf panel-push-upper D|-|-|-|.0685 .0785 1.12 -.16 1.12 -.74 1.86 -.74 1.86 -.16
facet leaf panel-push-lower D|-|-|-|.0685 .0785 .2 -.16 .2 -.74 .96 -.74 .96 -.16
facet leaf scuff O@painted-softwood|-.0085 -.0065 .02 -.03 .02 -.87 .07 -.87 .07 -.6 .09 -.58 .09 -.3 .07 -.28 .07 -.03|-.0125 -.0065 .02 -.03 .02 -.87 .08 -.87 .08 -.62 .11 -.59 .11 -.3 .08 -.27 .08 -.03|-.0165 -.0065 .03 -.06 .03 -.83 .1 -.83 .1 -.06|-.0365 -.0065 0 -.0635 0 -.8365 .1 -.8365 .1 -.0635
facet leaf flake-1 O@painted-softwood|-.0085 -.0065 1.2 -.8 1.2 -.84 1.23 -.87 1.29 -.87 1.29 -.83 1.26 -.8|-.0125 -.0065 1.2 -.79 1.2 -.85 1.23 -.88 1.3 -.88 1.3 -.82 1.27 -.79|-|-
facet leaf flake-2 O@painted-softwood|-.0085 -.0065 .76 -.81 .76 -.86 .8 -.88 .85 -.88 .85 -.84 .82 -.81|-|-|-
facet leaf flake-3 O@painted-softwood|-.0085 -.0065 1 -.3 1 -.36 1.03 -.39 1.07 -.39 1.07 -.33 1.04 -.3|-.0125 -.0065 .99 -.28 .99 -.36 1.03 -.4 1.09 -.4 1.09 -.32 1.05 -.28|-|-
facet leaf flake-4 O@painted-softwood|-.0085 -.0065 1.48 -.03 1.48 -.07 1.51 -.1 1.57 -.1 1.57 -.05 1.55 -.03|-|-|-
facet leaf flake-5 O@painted-softwood|-.0085 -.0065 1.93 -.52 1.93 -.6 1.95 -.62 1.99 -.62 1.99 -.55 1.96 -.52|-|-|-
facet leaf screw-hole-1 D|-.0085 -.0065 1.55 -.456 1.55 -.444 1.562 -.444 1.562 -.456|-|-|-
facet leaf screw-hole-2 D|-.0085 -.0065 1.61 -.456 1.61 -.444 1.622 -.444 1.622 -.456|-|-|-
facet leaf plate-pull C|-.0165 -.0065 .894 -.8535 .884 -.8435 .884 -.8055 .894 -.7955 1.124 -.7955 1.134 -.8055 1.134 -.8435 1.124 -.8535|-.0165 -.0065 .899 -.8545 .884 -.8395 .884 -.8095 .899 -.7945 1.119 -.7945 1.134 -.8095 1.134 -.8395 1.119 -.8545|-|-
facet leaf plate-push C|.0335 .0435 .894 -.8535 .884 -.8435 .884 -.8055 .894 -.7955 1.124 -.7955 1.134 -.8055 1.134 -.8435 1.124 -.8535|.0335 .0435 .899 -.8545 .884 -.8395 .884 -.8095 .899 -.7945 1.119 -.7945 1.134 -.8095 1.134 -.8395 1.119 -.8545|-|-
facet leaf keyhole D@painted-hinge-steel|-.0185 -.0165 .962 -.8305 .962 -.8185 .982 -.8185 .982 -.8305|-|-|-
slab lever lever-pull C|-.0095 .0095 -.0095 -.03 -.0095 -.0775 .124 -.0775 .124 -.0585 .0095 -.0585 .0095 -.03|-.0125 .0125 -.0125 -.03 -.0125 -.085 .129 -.085 .129 -.06 .0125 -.06 .0125 -.03|-.015 .015 -.015 -.02 -.015 -.095 .125 -.095 .125 -.065 .015 -.065 .015 -.02|-
slab lever lever-push C|-.0095 .0095 -.0095 .03 -.0095 .0775 .124 .0775 .124 .0585 .0095 .0585 .0095 .03|-.0125 .0125 -.0125 .03 -.0125 .085 .129 .085 .129 .06 .0125 .06 .0125 .03|-.015 .015 -.015 .03 -.015 .105 .125 .105 .125 .075 .015 .075 .015 .03|-
slab lever lever-set C|-|-|-|-.0375 .0375 -.0375 -.095 .12 -.095 .12 -.02 .0375 -.02 .0375 .055 .12 .055 .12 .13 -.0375 .13
""")
s.finish(
    ["A reclaimed four-panel softwood door leans in its own frame against an A-shaped timber rack: pale stiles around deep coffers in a navy portal, the brass plate with its drooping lever as the cyan light.",
     "Eine gebrauchte Kassettentür aus Nadelholz lehnt in ihrer eigenen Zarge an einem A-förmigen Holzständer: helle Friese um tiefe Kassetten in einem marineblauen Portal, das Messingschild mit dem hängenden Drücker als zyanblaues Licht.",
     "The tall leaf with two long coffers over two slightly shorter ones and a broad lock rail between, the architrave standing 69 mm proud on both sides and above, everything tilted back by 8 degrees on posts and raking struts whose rail ends stick out left and right; the scuffed band along the foot of the leaf is the trace that stays to the coarsest scale.",
     "Das hohe Blatt mit zwei langen Kassetten über zwei etwas kürzeren und einem breiten Schlossfries dazwischen, die Bekleidung beidseits und oben 69 mm vorstehend, alles um 8 Grad zurückgeneigt auf Pfosten und schrägen Streben, deren Riegelenden links und rechts überstehen; das abgestossene Band am Fuss des Blatts ist die Spur, die bis zum gröbsten Massstab bleibt."],
    [["Leaf as two pale stiles and two deeper crosses (top rail with upper muntin, lock rail with lower muntin and bottom rail) whose inner corners are cut at 45 degrees, behind them one coffer sheet per pair of panels and four octagonal raised fields; lining boards, stepped architraves and their head pieces as chamfered prisms on their own bones, the lock-side architrave sawn off 90 mm above the floor with a holo cut face; hinges as octagonal knuckles of 25 mm, halved between jamb and leaf; brass plates of 58 by 250 mm and bent levers in cyan; five paint flakes and the stepped scuff band as holo plates 2 mm proud; plaster lumps as faceted plates on the lining backs; rack timbers with cut ends, rail ends capped with pale end grain.",
      "Blatt als zwei helle Längsfriese und zwei tiefere Kreuze (oberer Querfries mit oberem Mittelfries, Schlossfries mit unterem Mittelfries und Sockelfries), deren Innenecken unter 45 Grad geschnitten sind, dahinter je Kassettenpaar eine Füllungsplatte und vier achteckige Spiegel; Futterbretter, gestufte Bekleidungen und ihre Kopfstücke als gefaste Prismen auf eigenen Knochen, die schlossseitige Bekleidung 90 mm über dem Boden abgesägt mit Holo-Schnittfläche; Bänder als achteckige Rollen von 25 mm, geteilt zwischen Zarge und Blatt; Messingschilder von 58 auf 250 mm und gekröpfte Drücker in Zyan; fünf Farbabplatzer und das gestufte Scheuerband als Holo-Platten mit 2 mm Überstand; Putzreste als facettierte Platten auf den Futterrücken; Ständerhölzer mit geschnittenen Enden, Riegelenden mit hellem Hirnholz.",
      "Rebate lip of the leaf, panel mouldings, lock forend and latch, hinge flaps and pins, the step in the rebate-side architrave, plaster stipple and end-grain hatch.",
      "Falzüberschlag des Blatts, Kassettenprofile, Schlossstulp und Falle, Bandlappen und Stifte, die Stufe der falzseitigen Bekleidung, Putzpunktierung und Hirnholzschraffur."],
     ["Leaf as stiles and crosses with 30 mm corner cuts over two coffer sheets of 25 mm; each jamb an angle of lining and far architrave with the near architrave leg of its own, the head likewise; one barrel of 30 mm per hinge on the leaf; plates 60 mm wide, levers 25 mm; two flakes of 80 mm and the scuff band 60 to 90 mm high, 6 mm proud; one plaster lump per jamb, 20 mm thick; stop batten 50 by 50 mm, rails 30 mm.",
      "Blatt als Längsfriese und Kreuze mit 30 mm Eckschnitten über zwei Füllungsplatten von 25 mm; jede Zargenseite ein Winkel aus Futter und hinterer Bekleidung mit eigenem vorderem Bekleidungsschenkel, der Kopf ebenso; je Band eine Rolle von 30 mm am Blatt; Schilder 60 mm breit, Drücker 25 mm; zwei Abplatzer von 80 mm und das Scheuerband 60 bis 90 mm hoch mit 6 mm Überstand; je Zargenseite ein Putzrest von 20 mm; Anschlagleiste 50 auf 50 mm, Riegel 30 mm.",
      "Raised fields, frame halves of the hinges, keyhole, screw and nail holes, three flakes, three plaster lumps, end grain of the rails.",
      "Spiegel, Zargenhälften der Bänder, Schlüsselloch, Schraub- und Nagellöcher, drei Abplatzer, drei Putzreste, Hirnholz der Riegel."],
     ["Leaf as one slab of 50 mm with corners cut by 40 mm and four octagonal coffers standing 10 mm proud on each face; frame as two posts and a head beam of 69 mm with a 30 mm facet; post and strut of each rack side as one A-shaped trestle plate, rails 50 mm; scuff as a plain band of 70 mm; a bar of 30 mm per lever.",
      "Blatt als eine Platte von 50 mm mit um 40 mm geschnittenen Ecken und vier achteckigen Kassetten auf jeder Seite mit 10 mm Überstand; Zarge als zwei Pfosten und ein Sturzbalken von 69 mm mit 30 mm Fase; Pfosten und Strebe jeder Ständerseite als eine A-förmige Bockplatte, Riegel 50 mm; Scheuerband als glattes Band von 70 mm; je Drücker ein Stab von 30 mm.",
      "Lining, hinges, brass plates, flakes, plaster, sawn architrave foot, stop batten.",
      "Futter, Bänder, Messingschilder, Abplatzer, Putz, abgesägter Bekleidungsfuss, Anschlagleiste."],
     ["Bearers and trestles 125 mm wide, grown towards the middle, one top rail of 75 mm; frame as one portal plate with legs and head of 125 mm; leaf a slab of 75 mm inside it with one cut corner and the two coffer pairs as dark bands on both faces; the scuff a holo band of 100 mm across the whole foot, 30 mm proud; both levers one cyan bar of 75 mm through the leaf with a grip on each side.",
      "Lagerhölzer und Böcke 125 mm breit, zur Mitte gewachsen, ein oberer Riegel von 75 mm; Zarge als eine Portalplatte mit Schenkeln und Sturz von 125 mm; das Blatt darin eine Platte von 75 mm mit einer geschnittenen Ecke und den zwei Kassettenpaaren als dunklen Bändern auf beiden Seiten; das Scheuerband ein Holo-Band von 100 mm über den ganzen Fuss mit 30 mm Überstand; beide Drücker ein Zyanstab von 75 mm durch das Blatt mit je einem Griff.",
      "Lower rail, muntins, single coffers, jambs and head as separate parts.",
      "Unterer Riegel, Mittelfriese, einzelne Kassetten, Zargenschenkel und Sturz als eigene Teile."]])
fine_lines(s, {200: 0.07, 500: 0.05}, {500: 0.08})
paint_order(s)
