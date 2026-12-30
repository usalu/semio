"""🛖 An octagonal larch pavilion under a stepped shingle roof: moss lies on the back courses, the fresh shingle patch glows cyan, a carved heart is magenta.

See ../styles-brief.md and ../style-notes-futuristic.md.
"""
import sys
from pathlib import Path
K = next(p for p in Path(__file__).resolve().parents if (p / "slot.py").is_file())
sys.path.insert(0, str(K.parents[2] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️futuristic"))
from plant_studio import Plant
from paint_order import paint_order

s = Plant("used-park-pavilion", "larch-weathered", "shingle-fresh", "🧱️components")
s.cut("""
slab slab plinth D@concrete-weathered|0 .1 2.2 -.9113 2.2 .9113 .9113 2.2 -.9113 2.2 -2.2 .9113 -2.2 -.9113 -.9113 -2.2 .9113 -2.2|0 .1 2.2 -.9113 2.2 .9113 .9113 2.2 -.9113 2.2 -2.2 .9113 -2.2 -.9113 -.9113 -2.2 .9113 -2.2|0 .1 2.2 -.9113 2.2 .9113 .9113 2.2 -.9113 2.2 -2.2 .9113 -2.2 -.9113 -.9113 -2.2 .9113 -2.2|0 .125 2.2 -.9113 2.2 .9113 .9113 2.2 -.9113 2.2 -2.2 .9113 -2.2 -.9113 -.9113 -2.2 .9113 -2.2
turn post-0 shoe-0 O@steel-galvanised|1 -.05 .04 0 .04|-|-|-
turn post-0 post-0 H|1 0 .07 1.92 .07 2.15 .3|1 -.05 .07 1.92 .07 2.15 .3|1 -.05 .07 1.9 .07 2.15 .32|-
turn post-1 shoe-1 O@steel-galvanised|1 -.05 .04 0 .04|-|-|-
turn post-1 post-1 H|1 0 .07 1.92 .07 2.15 .3|1 -.05 .07 1.92 .07 2.15 .3|1 -.05 .07 1.9 .07 2.15 .32|-
turn post-2 shoe-2 O@steel-galvanised|1 -.05 .04 0 .04|-|-|-
turn post-2 post-2 H|1 0 .07 1.92 .07 2.15 .3|1 -.05 .07 1.92 .07 2.15 .3|1 -.05 .07 1.9 .07 2.15 .32|-
turn post-3 shoe-3 O@steel-galvanised|1 -.05 .04 0 .04|-|-|-
turn post-3 post-3 H|1 0 .07 1.92 .07 2.15 .3|1 -.05 .07 1.92 .07 2.15 .3|1 -.05 .07 1.9 .07 2.15 .32|-
turn post-4 shoe-4 O@steel-galvanised|1 -.05 .04 0 .04|-|-|-
turn post-4 post-4 H|1 0 .07 1.92 .07 2.15 .3|1 -.05 .07 1.92 .07 2.15 .3|1 -.05 .07 1.9 .07 2.15 .32|-
turn post-5 shoe-5 O@steel-galvanised|1 -.05 .04 0 .04|-|-|-
turn post-5 post-5 H|1 0 .07 1.92 .07 2.15 .3|1 -.05 .07 1.92 .07 2.15 .3|1 -.05 .07 1.9 .07 2.15 .32|-
turn post-6 shoe-6 O@steel-galvanised|1 -.05 .04 0 .04|-|-|-
turn post-6 post-6 H|1 0 .07 1.92 .07 2.15 .3|1 -.05 .07 1.92 .07 2.15 .3|1 -.05 .07 1.9 .07 2.15 .32|-
turn post-7 shoe-7 O@steel-galvanised|1 -.05 .04 0 .04|-|-|-
turn post-7 post-7 H|1 0 .07 1.92 .07 2.15 .3|1 -.05 .07 1.92 .07 2.15 .3|1 -.05 .07 1.9 .07 2.15 .32|-
slab beam-0 plate-0 D|-.09 .09 -.07 -.7704 -.07 .7704 .07 .8284 .07 -.8284|-.09 .09 -.07 -.7704 -.07 .7704 .07 .8284 .07 -.8284|-|-
slab beam-1 plate-1 H|-.09 .09 .4953 -.5943 -.5943 .4953 -.5363 .6353 .6353 -.5363|-.09 .09 .4953 -.5943 -.5943 .4953 -.5363 .6353 .6353 -.5363|-|-
slab beam-2 plate-2 D|-.09 .09 .7704 -.07 -.7704 -.07 -.8284 .07 .8284 .07|-.09 .09 .7704 -.07 -.7704 -.07 -.8284 .07 .8284 .07|-|-
slab beam-3 plate-3 H|-.09 .09 .5943 .4953 -.4953 -.5943 -.6353 -.5363 .5363 .6353|-.09 .09 .5943 .4953 -.4953 -.5943 -.6353 -.5363 .5363 .6353|-|-
slab beam-4 plate-4 D|-.09 .09 .07 .7704 .07 -.7704 -.07 -.8284 -.07 .8284|-.09 .09 .07 .7704 .07 -.7704 -.07 -.8284 -.07 .8284|-|-
slab beam-5 plate-5 H|-.09 .09 -.4953 .5943 .5943 -.4953 .5363 -.6353 -.6353 .5363|-.09 .09 -.4953 .5943 .5943 -.4953 .5363 -.6353 -.6353 .5363|-|-
slab beam-6 plate-6 D|-.09 .09 -.7704 .07 .7704 .07 .8284 -.07 -.8284 -.07|-.09 .09 -.7704 .07 .7704 .07 .8284 -.07 -.8284 -.07|-|-
slab beam-7 plate-7 H|-.09 .09 -.5943 -.4953 .4953 .5943 .6353 .5363 -.5363 -.6353|-.09 .09 -.5943 -.4953 .4953 .5943 .6353 .5363 -.5363 -.6353|-|-
cross beam-0 portal-0 L|-|-|-|-.075 .075 -2.29 -.8744 -2.29 -.7244 -.16 -.7244 -.16 .7244 -2.29 .7244 -2.29 .8744 -.01 .8744 -.01 -.8744
facet beam-2 portal-2 L|-|-|-|-.075 .075 -.8744 -2.29 -.7244 -2.29 -.7244 -.16 .7244 -.16 .7244 -2.29 .8744 -2.29 .8744 -.01 -.8744 -.01
cross beam-4 portal-4 L|-|-|-|-.075 .075 -2.29 -.8744 -2.29 -.7244 -.16 -.7244 -.16 .7244 -2.29 .7244 -2.29 .8744 -.01 .8744 -.01 -.8744
facet beam-6 portal-6 L|-|-|-|-.075 .075 -.8744 -2.29 -.7244 -2.29 -.7244 -.16 .7244 -.16 .7244 -2.29 .8744 -2.29 .8744 -.01 -.8744 -.01
slab beam-0 soffit D|-|-|-.09 -.01 .07 -.8284 .07 .8284 -1.1016 2 -2.7584 2 -3.93 .8284 -3.93 -.8284 -2.7584 -2 -1.1016 -2|-
slab bench-1 seat-1 H@larch-worn|-.045 0 .2652 -.548 -.548 .2652 -.3797 .6696 .6696 -.3797|-.06 0 .2652 -.548 -.548 .2652 -.3797 .6696 .6696 -.3797|-|-
slab bench-1 leg-1-a D@larch-sheltered|-.45 -.045 .2333 -.4455 .1909 -.4031 .4031 -.1909 .4455 -.2333|-|-|-
slab bench-1 leg-1-b D@larch-sheltered|-.45 -.045 -.4031 .1909 -.4455 .2333 -.2333 .4455 -.1909 .4031|-|-|-
slab bench-1 bench-base-1 D@larch-sheltered|-|-.45 -.06 .2475 -.3889 -.3889 .2475 -.2475 .3889 .3889 -.2475|-|-
slab bench-2 seat-2 L@larch-worn|-.045 0 .575 -.2 -.575 -.2 -.742 .205 .742 .205|-.06 0 .575 -.2 -.575 -.2 -.742 .205 .742 .205|-|-
slab bench-2 leg-2-a D@larch-sheltered|-.45 -.045 .48 -.15 .42 -.15 .42 .15 .48 .15|-|-|-
slab bench-2 leg-2-b D@larch-sheltered|-.45 -.045 -.42 -.15 -.48 -.15 -.48 .15 -.42 .15|-|-|-
slab bench-2 bench-base-2 D@larch-sheltered|-|-.45 -.06 .45 -.1 -.45 -.1 -.45 .1 .45 .1|-|-
slab bench-3 seat-3 H@larch-worn|-.045 0 .548 .2652 -.2652 -.548 -.6696 -.3797 .3797 .6696|-.06 0 .548 .2652 -.2652 -.548 -.6696 -.3797 .3797 .6696|-|-
slab bench-3 leg-3-a D@larch-sheltered|-.45 -.045 .4455 .2333 .4031 .1909 .1909 .4031 .2333 .4455|-|-|-
slab bench-3 leg-3-b D@larch-sheltered|-.45 -.045 -.1909 -.4031 -.2333 -.4455 -.4455 -.2333 -.4031 -.1909|-|-|-
slab bench-3 bench-base-3 D@larch-sheltered|-|-.45 -.06 .3889 .2475 -.2475 -.3889 -.3889 -.2475 .2475 .3889|-|-
slab bench-4 seat-4 L@larch-worn|-.045 0 .2 .575 .2 -.575 -.205 -.742 -.205 .742|-.06 0 .2 .575 .2 -.575 -.205 -.742 -.205 .742|-|-
slab bench-4 leg-4-a D@larch-sheltered|-.45 -.045 .15 .48 .15 .42 -.15 .42 -.15 .48|-|-|-
slab bench-4 leg-4-b D@larch-sheltered|-.45 -.045 .15 -.42 .15 -.48 -.15 -.48 -.15 -.42|-|-|-
slab bench-4 bench-base-4 D@larch-sheltered|-|-.45 -.06 .1 .45 .1 -.45 -.1 -.45 -.1 .45|-|-
slab bench-5 seat-5 H@larch-worn|-.045 0 -.2652 .548 .548 -.2652 .3797 -.6696 -.6696 .3797|-.06 0 -.2652 .548 .548 -.2652 .3797 -.6696 -.6696 .3797|-|-
slab bench-5 leg-5-a D@larch-sheltered|-.45 -.045 -.2333 .4455 -.1909 .4031 -.4031 .1909 -.4455 .2333|-|-|-
slab bench-5 leg-5-b D@larch-sheltered|-.45 -.045 .4031 -.1909 .4455 -.2333 .2333 -.4455 .1909 -.4031|-|-|-
slab bench-5 bench-base-5 D@larch-sheltered|-|-.45 -.06 -.2475 .3889 .3889 -.2475 .2475 -.3889 -.3889 .2475|-|-
slab bench-6 seat-6 L@larch-worn|-.045 0 -.575 .2 .575 .2 .742 -.205 -.742 -.205|-.06 0 -.575 .2 .575 .2 .742 -.205 -.742 -.205|-|-
slab bench-6 leg-6-a D@larch-sheltered|-.45 -.045 -.48 .15 -.42 .15 -.42 -.15 -.48 -.15|-|-|-
slab bench-6 leg-6-b D@larch-sheltered|-.45 -.045 .42 .15 .48 .15 .48 -.15 .42 -.15|-|-|-
slab bench-6 bench-base-6 D@larch-sheltered|-|-.45 -.06 -.45 .1 .45 .1 .45 -.1 -.45 -.1|-|-
slab bench-7 seat-7 H@larch-worn|-.045 0 -.548 -.2652 .2652 .548 .6696 .3797 -.3797 -.6696|-.06 0 -.548 -.2652 .2652 .548 .6696 .3797 -.3797 -.6696|-|-
slab bench-7 leg-7-a D@larch-sheltered|-.45 -.045 -.4455 -.2333 -.4031 -.1909 -.1909 -.4031 -.2333 -.4455|-|-|-
slab bench-7 leg-7-b D@larch-sheltered|-.45 -.045 .1909 .4031 .2333 .4455 .4455 .2333 .4031 .1909|-|-|-
slab bench-7 bench-base-7 D@larch-sheltered|-|-.45 -.06 -.3889 -.2475 .2475 .3889 .3889 .2475 -.2475 -.3889|-|-
slab rail-1 top-rail-1 H|-.06 0 .4879 -.5303 -.5303 .4879 -.4879 .5303 .5303 -.4879|-.06 0 .4879 -.5303 -.5303 .4879 -.4879 .5303 .5303 -.4879|-|-
slab rail-1 lower-rail-1 D|-.4 -.34 .4879 -.5303 -.5303 .4879 -.4879 .5303 .5303 -.4879|-.4 -.34 .4879 -.5303 -.5303 .4879 -.4879 .5303 .5303 -.4879|-|-
slab balusters-1 baluster-1-1 L|.01 .29 .4455 -.4738 .4172 -.4455 .4455 -.4172 .4738 -.4455|-|-|-
slab balusters-1 baluster-1-2 L|.01 .29 .3182 -.3465 .2899 -.3182 .3182 -.2899 .3465 -.3182|-|-|-
slab balusters-1 baluster-1-3 L|.01 .29 .1909 -.2192 .1626 -.1909 .1909 -.1626 .2192 -.1909|-|-|-
slab balusters-1 baluster-1-4 L|.01 .29 .0636 -.0919 .0354 -.0636 .0636 -.0354 .0919 -.0636|-|-|-
slab balusters-1 baluster-1-5 L|.01 .29 -.0636 .0354 -.0919 .0636 -.0636 .0919 -.0354 .0636|-|-|-
slab balusters-1 baluster-1-6 L|.01 .29 -.1909 .1626 -.2192 .1909 -.1909 .2192 -.1626 .1909|-|-|-
slab balusters-1 baluster-1-7 L|.01 .29 -.3182 .2899 -.3465 .3182 -.3182 .3465 -.2899 .3182|-|-|-
slab balusters-1 baluster-1-8 L|.01 .29 -.4455 .4172 -.4738 .4455 -.4455 .4738 -.4172 .4455|-|-|-
slab balusters-1 baluster-band-1 D|-|.01 .29 .4985 -.5197 -.5197 .4985 -.4985 .5197 .5197 -.4985|-|-
slab rail-2 top-rail-2 H|-.06 0 .72 -.03 -.72 -.03 -.72 .03 .72 .03|-.06 0 .72 -.03 -.72 -.03 -.72 .03 .72 .03|-|-
slab rail-2 lower-rail-2 D|-.4 -.34 .72 -.03 -.72 -.03 -.72 .03 .72 .03|-.4 -.34 .72 -.03 -.72 -.03 -.72 .03 .72 .03|-|-
slab balusters-2 baluster-2-1 L|.01 .29 .65 -.02 .61 -.02 .61 .02 .65 .02|-|-|-
slab balusters-2 baluster-2-2 L|.01 .29 .47 -.02 .43 -.02 .43 .02 .47 .02|-|-|-
slab balusters-2 baluster-2-3 L|.01 .29 .29 -.02 .25 -.02 .25 .02 .29 .02|-|-|-
slab balusters-2 baluster-2-4 L|.01 .29 .11 -.02 .07 -.02 .07 .02 .11 .02|-|-|-
slab balusters-2 baluster-2-5 L|.01 .29 -.07 -.02 -.11 -.02 -.11 .02 -.07 .02|-|-|-
slab balusters-2 baluster-2-6 L|.01 .29 -.25 -.02 -.29 -.02 -.29 .02 -.25 .02|-|-|-
slab balusters-2 baluster-2-7 L|.01 .29 -.43 -.02 -.47 -.02 -.47 .02 -.43 .02|-|-|-
slab balusters-2 baluster-2-8 L|.01 .29 -.61 -.02 -.65 -.02 -.65 .02 -.61 .02|-|-|-
slab balusters-2 baluster-band-2 D|-|.01 .29 .72 -.015 -.72 -.015 -.72 .015 .72 .015|-|-
slab rail-3 top-rail-3 H|-.06 0 .5303 .4879 -.4879 -.5303 -.5303 -.4879 .4879 .5303|-.06 0 .5303 .4879 -.4879 -.5303 -.5303 -.4879 .4879 .5303|-|-
slab rail-3 lower-rail-3 D|-.4 -.34 .5303 .4879 -.4879 -.5303 -.5303 -.4879 .4879 .5303|-.4 -.34 .5303 .4879 -.4879 -.5303 -.5303 -.4879 .4879 .5303|-|-
slab balusters-3 baluster-3-1 L|.01 .29 .4738 .4455 .4455 .4172 .4172 .4455 .4455 .4738|-|-|-
slab balusters-3 baluster-3-2 L|.01 .29 .3465 .3182 .3182 .2899 .2899 .3182 .3182 .3465|-|-|-
slab balusters-3 baluster-3-3 L|.01 .29 .2192 .1909 .1909 .1626 .1626 .1909 .1909 .2192|-|-|-
slab balusters-3 baluster-3-4 L|.01 .29 .0919 .0636 .0636 .0354 .0354 .0636 .0636 .0919|-|-|-
slab balusters-3 baluster-3-5 L|.01 .29 -.0354 -.0636 -.0636 -.0919 -.0919 -.0636 -.0636 -.0354|-|-|-
slab balusters-3 baluster-3-6 L|.01 .29 -.1626 -.1909 -.1909 -.2192 -.2192 -.1909 -.1909 -.1626|-|-|-
slab balusters-3 baluster-3-7 L|.01 .29 -.2899 -.3182 -.3182 -.3465 -.3465 -.3182 -.3182 -.2899|-|-|-
slab balusters-3 baluster-3-8 L|.01 .29 -.4172 -.4455 -.4455 -.4738 -.4738 -.4455 -.4455 -.4172|-|-|-
slab balusters-3 baluster-band-3 D|-|.01 .29 .5197 .4985 -.4985 -.5197 -.5197 -.4985 .4985 .5197|-|-
slab rail-4 top-rail-4 H|-.06 0 .03 .72 .03 -.72 -.03 -.72 -.03 .72|-.06 0 .03 .72 .03 -.72 -.03 -.72 -.03 .72|-|-
slab rail-4 lower-rail-4 D|-.4 -.34 .03 .72 .03 -.72 -.03 -.72 -.03 .72|-.4 -.34 .03 .72 .03 -.72 -.03 -.72 -.03 .72|-|-
slab balusters-4 baluster-4-1 L|.01 .29 .02 .65 .02 .61 -.02 .61 -.02 .65|-|-|-
slab balusters-4 baluster-4-2 L|.01 .29 .02 .47 .02 .43 -.02 .43 -.02 .47|-|-|-
slab balusters-4 baluster-4-3 L|.01 .29 .02 .29 .02 .25 -.02 .25 -.02 .29|-|-|-
slab balusters-4 baluster-4-4 L|.01 .29 .02 .11 .02 .07 -.02 .07 -.02 .11|-|-|-
slab balusters-4 baluster-4-5 L|.01 .29 .02 -.07 .02 -.11 -.02 -.11 -.02 -.07|-|-|-
slab balusters-4 baluster-4-6 L|.01 .29 .02 -.25 .02 -.29 -.02 -.29 -.02 -.25|-|-|-
slab balusters-4 baluster-4-7 L|.01 .29 .02 -.43 .02 -.47 -.02 -.47 -.02 -.43|-|-|-
slab balusters-4 baluster-4-8 L|.01 .29 .02 -.61 .02 -.65 -.02 -.65 -.02 -.61|-|-|-
slab balusters-4 baluster-band-4 D|-|.01 .29 .015 .72 .015 -.72 -.015 -.72 -.015 .72|-|-
slab rail-5 top-rail-5 H|-.06 0 -.4879 .5303 .5303 -.4879 .4879 -.5303 -.5303 .4879|-.06 0 -.4879 .5303 .5303 -.4879 .4879 -.5303 -.5303 .4879|-|-
slab rail-5 lower-rail-5 D|-.4 -.34 -.4879 .5303 .5303 -.4879 .4879 -.5303 -.5303 .4879|-.4 -.34 -.4879 .5303 .5303 -.4879 .4879 -.5303 -.5303 .4879|-|-
slab balusters-5 baluster-5-1 L|.01 .29 -.4455 .4738 -.4172 .4455 -.4455 .4172 -.4738 .4455|-|-|-
slab balusters-5 baluster-5-2 L|.01 .29 -.3182 .3465 -.2899 .3182 -.3182 .2899 -.3465 .3182|-|-|-
slab balusters-5 baluster-5-3 L|.01 .29 -.1909 .2192 -.1626 .1909 -.1909 .1626 -.2192 .1909|-|-|-
slab balusters-5 baluster-5-4 L|.01 .29 -.0636 .0919 -.0354 .0636 -.0636 .0354 -.0919 .0636|-|-|-
slab balusters-5 baluster-5-5 L|.01 .29 .0636 -.0354 .0919 -.0636 .0636 -.0919 .0354 -.0636|-|-|-
slab balusters-5 baluster-5-6 L|.01 .29 .1909 -.1626 .2192 -.1909 .1909 -.2192 .1626 -.1909|-|-|-
slab balusters-5 baluster-5-7 L|.01 .29 .3182 -.2899 .3465 -.3182 .3182 -.3465 .2899 -.3182|-|-|-
slab balusters-5 baluster-5-8 L|.01 .29 .4455 -.4172 .4738 -.4455 .4455 -.4738 .4172 -.4455|-|-|-
slab balusters-5 baluster-band-5 D|-|.01 .29 -.4985 .5197 .5197 -.4985 .4985 -.5197 -.5197 .4985|-|-
slab rail-6 top-rail-6 H|-.06 0 -.72 .03 .72 .03 .72 -.03 -.72 -.03|-.06 0 -.72 .03 .72 .03 .72 -.03 -.72 -.03|-|-
slab rail-6 lower-rail-6 D|-.4 -.34 -.72 .03 .72 .03 .72 -.03 -.72 -.03|-.4 -.34 -.72 .03 .72 .03 .72 -.03 -.72 -.03|-|-
slab balusters-6 baluster-6-1 L|.01 .29 -.65 .02 -.61 .02 -.61 -.02 -.65 -.02|-|-|-
slab balusters-6 baluster-6-2 L|.01 .29 -.47 .02 -.43 .02 -.43 -.02 -.47 -.02|-|-|-
slab balusters-6 baluster-6-3 L|.01 .29 -.29 .02 -.25 .02 -.25 -.02 -.29 -.02|-|-|-
slab balusters-6 baluster-6-4 L|.01 .29 -.11 .02 -.07 .02 -.07 -.02 -.11 -.02|-|-|-
slab balusters-6 baluster-6-5 L|.01 .29 .07 .02 .11 .02 .11 -.02 .07 -.02|-|-|-
slab balusters-6 baluster-6-6 L|.01 .29 .25 .02 .29 .02 .29 -.02 .25 -.02|-|-|-
slab balusters-6 baluster-6-7 L|.01 .29 .43 .02 .47 .02 .47 -.02 .43 -.02|-|-|-
slab balusters-6 baluster-6-8 L|.01 .29 .61 .02 .65 .02 .65 -.02 .61 -.02|-|-|-
slab balusters-6 baluster-band-6 D|-|.01 .29 -.72 .015 .72 .015 .72 -.015 -.72 -.015|-|-
slab rail-7 top-rail-7 H|-.06 0 -.5303 -.4879 .4879 .5303 .5303 .4879 -.4879 -.5303|-.06 0 -.5303 -.4879 .4879 .5303 .5303 .4879 -.4879 -.5303|-|-
slab rail-7 lower-rail-7 D|-.4 -.34 -.5303 -.4879 .4879 .5303 .5303 .4879 -.4879 -.5303|-.4 -.34 -.5303 -.4879 .4879 .5303 .5303 .4879 -.4879 -.5303|-|-
slab balusters-7 baluster-7-1 L|.01 .29 -.4738 -.4455 -.4455 -.4172 -.4172 -.4455 -.4455 -.4738|-|-|-
slab balusters-7 baluster-7-2 L|.01 .29 -.3465 -.3182 -.3182 -.2899 -.2899 -.3182 -.3182 -.3465|-|-|-
slab balusters-7 baluster-7-3 L|.01 .29 -.2192 -.1909 -.1909 -.1626 -.1626 -.1909 -.1909 -.2192|-|-|-
slab balusters-7 baluster-7-4 L|.01 .29 -.0919 -.0636 -.0636 -.0354 -.0354 -.0636 -.0636 -.0919|-|-|-
slab balusters-7 baluster-7-5 L|.01 .29 .0354 .0636 .0636 .0919 .0919 .0636 .0636 .0354|-|-|-
slab balusters-7 baluster-7-6 L|.01 .29 .1626 .1909 .1909 .2192 .2192 .1909 .1909 .1626|-|-|-
slab balusters-7 baluster-7-7 L|.01 .29 .2899 .3182 .3182 .3465 .3465 .3182 .3182 .2899|-|-|-
slab balusters-7 baluster-7-8 L|.01 .29 .4172 .4455 .4455 .4738 .4738 .4455 .4455 .4172|-|-|-
slab balusters-7 baluster-band-7 D|-|.01 .29 -.5197 -.4985 .4985 .5197 .5197 .4985 -.4985 -.5197|-|-
slab bench-4 bench-ring L@larch-worn|-|-|-.08 0 3.405 .7477 2.3477 1.805 .8523 1.805 -.205 .7477 -.205 -.7477 .8523 -1.805 2.3477 -1.805 3.405 -.7477 3 -.5799 2.1799 -1.4 1.0201 -1.4 .2 -.5799 .2 .5799 1.0201 1.4 2.1799 1.4 3 .5799|-
slab bench-4 bench-base-ring D@larch-sheltered|-|-|-.45 -.08 3.3 .7042 2.3042 1.7 .8958 1.7 -.1 .7042 -.1 -.7042 .8958 -1.7 2.3042 -1.7 3.3 -.7042 3.1 -.6213 2.2213 -1.5 .9787 -1.5 .1 -.6213 .1 .6213 .9787 1.5 2.2213 1.5 3.1 .6213|-
slab balusters-4 baluster-ring D|-|-|-.05 .29 3.89 .8119 2.7419 1.96 1.1181 1.96 -.03 .8119 -.03 -.8119 1.1181 -1.96 2.7419 -1.96 3.89 -.8119 3.83 -.787 2.717 -1.9 1.143 -1.9 .03 -.787 .03 .787 1.143 1.9 2.717 1.9 3.83 .787|-
slab rail-4 rail-ring H|-|-|-.06 0 3.905 .8181 2.7481 1.975 1.1119 1.975 -.045 .8181 -.045 -.8181 1.1119 -1.975 2.7481 -1.975 3.905 -.8181 3.815 -.7808 2.7108 -1.885 1.1492 -1.885 .045 -.7808 .045 .7808 1.1492 1.885 2.7108 1.885 3.815 .7808|-.94 0 3.89 .8119 2.7419 1.96 1.1181 1.96 -.03 .8119 -.03 -.8119 1.1181 -1.96 2.7419 -1.96 3.89 -.8119 3.73 -.7456 2.6756 -1.8 1.1844 -1.8 .13 -.7456 .13 .7456 1.1844 1.8 2.6756 1.8 3.73 .7456
slab post-0 carved-heart M@larch-weathered|-.073 -.07 1.27 -.04 1.25 0 1.27 .04 1.284 .04 1.264 0 1.284 -.04|-.09 -.07 1.28 -.06 1.24 0 1.28 .06 1.31 .06 1.27 0 1.31 -.06|-.11 -.07 1.22 -.06 1.34 -.06 1.34 .06 1.22 .06|-
facet post-6 carved-initial O@larch-weathered|-.073 -.07 1.24 -.04 1.24 .04 1.255 .04 1.255 -.025 1.33 -.025 1.33 -.04|-|-|-
""")
from math import cos, sin, radians, sqrt
from bench_c import octa, r4

PITCH = radians(35)


def frustum(sheet, bone, sid, swatch, material, axis, a0, a1, r0, r1):
    """🔺 One octagonal roof tier: an octagon pushed along the vertical axis of its bone (`u` of an upright bone, `v` of a level one) from `a0` to `a1`, tapering from the half width `r0` to `r1`; trapezoids in both elevations, the octagon in plan."""
    big = max(r0, r1)
    ring = [[r4(a), r4(b)] for a, b in octa(0, 0, big)]
    taper = [r4(r0 / big), r4(r1 / big)]
    trapeze = [[a0, -r0], [a0, r0], [a1, r1], [a1, -r1]]
    if axis == "u":
        corners = [[a, v, w] for a, r in ((a0, r0), (a1, r1)) for v in (-r, r) for w in (-r, r)]
        views = (("e", trapeze, "w"), ("f", trapeze, "v"), ("p", ring, "u"))
        plane = "yz"
    else:
        corners = [[u, a, w] for a, r in ((a0, r0), (a1, r1)) for u in (-r, r) for w in (-r, r)]
        views = (("e", [[b, a] for a, b in trapeze], "w"), ("f", trapeze, "u"), ("p", ring, "v"))
        plane = "zx"
    sheet._solid(bone, sid, swatch, material, "body", {"kind": "extrude", "plane": plane, "profile": ring, "from": r4(a0), "to": r4(a1), "taperTo": taper})
    order = sheet._order(bone, corners, 0)
    lateral = sheet.fig.frames[bone]["o"][2]
    for view, points, sweep in views:
        span = (a0, a1) if view == "p" else (lateral - big, lateral + big) if sweep == "w" else (-big, big)
        sheet._shape(bone, sid, swatch, "body", order, {"kind": "poly", "points": [[r4(a), r4(b)] for a, b in points], "closed": True, "solid": {"kind": "extruded", "sweep": sweep, "z0": r4(span[0]), "z1": r4(span[1])}}, view)


def lying(sheet, side, sid, swatch, material, s0, s1, d0, d1, thick, corner):
    """🍃 A chamfered plate lying on roof side `side` (bone `roof-<side>`): `s0`..`s1` along the eave from the middle of the side, `d0`..`d1` up the slope from the eave edge, `thick` proud of the shingles."""
    bone = f"roof-{side}"
    angle = radians(45 * side)
    out, along = (cos(angle), sin(angle)), (-sin(angle), cos(angle))
    climb = (-out[0] * cos(PITCH), sin(PITCH), -out[1] * cos(PITCH))
    normal = (out[0] * sin(PITCH), cos(PITCH), out[1] * sin(PITCH))
    origin = sheet.fig.frames[bone]["o"]
    eave = (2.45 * out[0] - origin[0], 2.38 - origin[1], 2.45 * out[1] - origin[2])
    outline = [(s0 + corner, d0), (s1 - corner, d0), (s1, d0 + corner), (s1, d1 - corner), (s1 - corner, d1), (s0 + corner, d1), (s0, d1 - corner), (s0, d0 + corner)]
    m = (climb, normal, (-along[0], 0.0, -along[1]))
    w = sqrt(max(0.0, 1 + m[0][0] + m[1][1] + m[2][2])) / 2
    rotation = [r4((m[1][2] - m[2][1]) / (4 * w)), r4((m[2][0] - m[0][2]) / (4 * w)), r4((m[0][1] - m[1][0]) / (4 * w)), r4(w)]
    sheet._solid(bone, sid, swatch, material, "body", {"kind": "extrude", "plane": "zx", "profile": [[r4(-s), r4(d)] for s, d in outline], "from": 0, "to": thick, "transform": {"rotation": rotation, "translation": [r4(c) for c in eave]}})
    top = [[eave[0] + s * along[0] + d * climb[0] + thick * normal[0], eave[1] + d * climb[1] + thick * normal[1], eave[2] + s * along[1] + d * climb[2] + thick * normal[2]] for s, d in outline]
    order = sheet._order(bone, top, 0)
    if out[1] < -0.1:
        order["elevation"] = 56
    if out[0] > 0.1:
        order["front"] = 56
    order["plan"] = 69.5
    for view, (a, b, c) in (("e", (0, 1, 2)), ("f", (1, 2, 0)), ("p", (0, 2, 1))):
        depth = [p[c] + (origin[2] if view == "e" else 0) for p in top]
        sheet._shape(bone, sid, swatch, "body", order, {"kind": "poly", "points": [[r4(p[a]), r4(p[b])] for p in top], "closed": True, "solid": {"kind": "extruded", "sweep": "wuv"["efp".index(view)], "z0": r4(min(depth) - 0.001), "z1": r4(max(depth) + 0.001)}}, view)


fine, panel, module, glyph = s.sheets
for sheet in (fine, panel):
    frustum(sheet, "king", "roof-eave", "hull-deep", "shingle-weathered", "u", -.92, -.35, 2.45, 1.632)
    frustum(sheet, "king", "roof-body", "hull", "shingle-weathered", "u", -.35, .20, 1.632, .846)
    frustum(sheet, "king", "roof-crown", "hull-lift", "shingle-weathered", "u", .20, .5811, .846, .302)
    frustum(sheet, "finial", "cap", "holo", "zinc-weathered", "v", -.2114, .0075, .302, .06)
frustum(fine, "finial", "lantern-lower", "cyan", "zinc-weathered", "v", .0075, .1075, .06, .12)
frustum(fine, "finial", "lantern-upper", "cyan", "zinc-weathered", "v", .1075, .2675, .12, .04)
frustum(fine, "finial", "spike", "holo", "zinc-weathered", "v", .2675, .41, .04, .012)
frustum(panel, "finial", "lantern", "cyan", "zinc-weathered", "v", .0075, .41, .10, .02)
for sheet in (module, glyph):
    frustum(sheet, "king", "roof-eave", "hull-deep", "shingle-weathered", "u", -.92, -.17, 2.45, 1.375)
    frustum(sheet, "king", "roof-crown", "hull", "shingle-weathered", "u", -.17, .58, 1.375, .303)
frustum(module, "finial", "cap", "holo", "zinc-weathered", "v", -.2125, .0075, .303, .07)
frustum(module, "finial", "lantern", "cyan", "zinc-weathered", "v", .0075, .41, .07, .03)
frustum(glyph, "finial", "cap", "holo", "zinc-weathered", "v", -.2125, .41, .303, .06)

lying(fine, 4, "moss-4-eave", "holo", "moss", -.5, .3, .15, .75, .03, .06)
lying(fine, 4, "moss-4-upper", "holo", "moss", -.1, .4, 1.2, 1.6, .03, .05)
lying(fine, 3, "moss-3", "holo", "moss", -.4, .3, .5, 1.0, .03, .06)
lying(fine, 5, "moss-5", "holo", "moss", -.3, .5, .2, .7, .03, .06)
lying(fine, 2, "moss-2", "holo", "moss", .2, .5, .6, .9, .03, .04)
lying(fine, 7, "fresh-patch", "cyan", "shingle-fresh", -.35, .25, .9, 1.35, .012, .03)
lying(panel, 4, "moss-4-eave", "holo", "moss", -.5, .4, .15, .8, .04, .08)
lying(panel, 3, "moss-3", "holo", "moss", -.4, .3, .5, 1.05, .04, .08)
lying(panel, 5, "moss-5", "holo", "moss", -.3, .5, .2, .75, .04, .08)
lying(panel, 7, "fresh-patch", "cyan", "shingle-fresh", -.4, .3, .85, 1.4, .02, .05)
lying(module, 4, "moss-4-eave", "holo", "moss", -.5, .5, .2, .9, .06, .10)
lying(module, 3, "moss-3", "holo", "moss", -.45, .4, .4, 1.1, .06, .10)
lying(module, 5, "moss-5", "holo", "moss", -.4, .5, .2, .9, .06, .10)
lying(module, 7, "fresh-patch", "cyan", "shingle-fresh", -.45, .45, .8, 1.5, .04, .08)
lying(glyph, 7, "fresh-patch", "cyan", "shingle-fresh", -.5, .5, .7, 1.5, .08, .10)

s.finish(
    ["A used octagonal timber park pavilion 4 m across; its 35° shingle roof is a pitched navy crystal in octagonal tiers with the fresh patch as its cyan light.",
     "Ein gebrauchter achteckiger Holzpavillon von 4 m; sein 35°-Schindeldach ist ein geneigter marineblauer Kristall in achteckigen Stufen mit dem frischen Flicken als Zyanlicht.",
     "Eight octagonal posts flare into faceted capitals under a mitred ring of wall plates; benches and a baluster band on seven sides leave the entrance open; zinc cap and finial stand on the apex.",
     "Acht achteckige Pfosten weiten sich zu facettierten Kapitellen unter einem Kranz auf Gehrung gestossener Rähme; Bänke und ein Stakenband an sieben Seiten lassen den Eingang offen; Zinkkappe und Spitze stehen auf dem First."],
    [["Roof as three solid octagonal frustums at the true 35° pitch in three navy steps under a zinc cone, lantern gem and spike; the two knee braces of each post fused into one capital opening at 45°; square posts as octagons; moss as chamfered holo cushions lying on the slope of the back sides, the fresh patch a cyan plate 12 mm proud, the carved heart a magenta chevron, the initial a holo L; eight balusters of 40 mm per side.",
      "Dach als drei massive achteckige Pyramidenstümpfe in der wahren Neigung von 35° in drei Marinestufen unter Zinkkegel, Laternenstein und Spitze; die zwei Kopfbänder jedes Pfostens zu einem Kapitell verschmolzen, das sich unter 45° öffnet; quadratische Pfosten als Achtecke; Moos als gefaste Holo-Polster auf der Schräge der Rückseiten, der frische Flicken eine Zyanplatte, 12 mm vorstehend, das geschnitzte Herz ein Magenta-Winkel, die Initiale ein Holo-L; acht Staken von 40 mm je Seite.",
      "Rafters, king post and pendant inside the solid roof, hip bands, seat bearers and ledgers, drying checks, the tag, the worn hollow in the ground.",
      "Sparren, Kaiserstiel und Zapfen im massiven Dach, Gratbänder, Sitzträger und Streichbalken, Trockenrisse, das Tag, die ausgetretene Mulde im Boden."],
     ["The same three roof tiers; shoes merged into the posts; each bench a seat of 60 mm on one base block; the balusters of a side one dark band between two rails; three moss cushions; lantern and spike one tapered gem.",
      "Dieselben drei Dachstufen; Schuhe in die Pfosten aufgenommen; jede Bank ein Sitz von 60 mm auf einem Sockelblock; die Staken einer Seite ein dunkles Band zwischen zwei Holmen; drei Moospolster; Laterne und Spitze ein verjüngter Stein.",
      "Single balusters, bench legs, carved initial, small moss cushions.",
      "Einzelne Staken, Bankbeine, geschnitzte Initiale, kleine Moospolster."],
     ["Roof in two tiers over one soffit plate in place of the wall plates; benches, bases, baluster band and top rail each one ring open at the entrance; moss as three plates 60 mm thick on the slope; heart as a magenta node of 120 mm.",
      "Dach in zwei Stufen über einer Untersichtplatte anstelle der Rähme; Bänke, Sockel, Stakenband und Handlauf je ein am Eingang offener Ring; Moos als drei Platten von 60 mm auf der Schräge; Herz als Magenta-Knoten von 120 mm.",
      "Wall plates as parts of their own, lower rail, seat mitres.",
      "Rähme als eigene Teile, unterer Holm, Sitzgehrungen."],
     ["Roof in two tiers; the eight posts widened to 150 mm and joined in pairs by a lintel under the eave into four portals; bench and balustrade one parapet ring 160 mm thick; the fresh patch widened to 1 m by 0.8 m as the one cyan plate; cap and finial one cone.",
      "Dach in zwei Stufen; die acht Pfosten auf 150 mm verbreitert und paarweise durch einen Sturz unter der Traufe zu vier Portalen verbunden; Bank und Brüstung ein Brüstungsring von 160 mm; der frische Flicken auf 1 m mal 0,8 m verbreitert als die eine Zyanplatte; Kappe und Spitze ein Kegel.",
      "Capitals, soffit, moss, carved heart, seat as a part of its own.",
      "Kapitelle, Untersicht, Moos, geschnitztes Herz, Sitz als eigenes Teil."]])
paint_order(s)
