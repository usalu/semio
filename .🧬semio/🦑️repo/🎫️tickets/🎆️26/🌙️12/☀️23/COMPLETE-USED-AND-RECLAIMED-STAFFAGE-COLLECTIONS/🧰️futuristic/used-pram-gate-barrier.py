"""🚧 Two offset tube hoops close a gravel path to an S: pale holo and deep navy bands for the red-white coat stand out from a lifted path with the worn S sunk in deep navy, the free ends rubbed to bare zinc glow cyan, four rust feet are magenta rings.

See ../styles-brief.md and ../style-notes-futuristic.md.
"""
import sys
from pathlib import Path
K = next(p for p in Path(__file__).resolve().parents if (p / "slot.py").is_file())
sys.path.insert(0, str(K.parents[2] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️futuristic"))
from plant_studio import Plant
from fine_lines import fine_lines
from paint_order import paint_order

s = Plant("used-pram-gate-barrier", "steel-white-coated", "steel-scuffed-zinc", "🧱️components")
s.cut("""
slab path verge-a L@gravel-water-bound|-.1 -.01 -1.6 -1.5 1.6 -1.5 1.6 -.424 1.224 -.8 .376 -.8 -.624 .2 -.976 .2 -1.6 -.424|-.1 -.02 -1.6 -1.5 1.6 -1.5 1.6 -.424 1.224 -.8 .376 -.8 -.624 .2 -.976 .2 -1.6 -.424|-.12 -.03 -1.6 -1.5 1.6 -1.5 1.6 -.424 1.224 -.8 .376 -.8 -.624 .2 -.976 .2 -1.6 -.424|-.15 -.04 -1.6 -1.5 1.6 -1.5 1.6 -.424 1.224 -.8 .376 -.8 -.624 .2 -.976 .2 -1.6 -.424
slab path worn-line D@gravel-water-bound|-.1 -.025 -1.6 .424 -1.224 .8 -.376 .8 .624 -.2 .976 -.2 1.5 .324 1.5 -.524 1.224 -.8 .376 -.8 -.624 .2 -.976 .2 -1.6 -.424|-.1 -.04 -1.6 .424 -1.224 .8 -.376 .8 .624 -.2 .976 -.2 1.5 .324 1.5 -.524 1.224 -.8 .376 -.8 -.624 .2 -.976 .2 -1.6 -.424|-.12 -.06 -1.6 .424 -1.224 .8 -.376 .8 .624 -.2 .976 -.2 1.5 .324 1.5 -.524 1.224 -.8 .376 -.8 -.624 .2 -.976 .2 -1.6 -.424|-.15 -.08 -1.6 .424 -1.224 .8 -.376 .8 .624 -.2 .976 -.2 1.5 .324 1.5 -.524 1.224 -.8 .376 -.8 -.624 .2 -.976 .2 -1.6 -.424
slab path worn-exit D@gravel-water-bound|-.1 -.025 1.5 .324 1.6 .424 1.6 -.424 1.5 -.524|-.1 -.04 1.5 .324 1.6 .424 1.6 -.424 1.5 -.524|-.12 -.06 1.5 .324 1.6 .424 1.6 -.424 1.5 -.524|-.15 -.08 1.5 .324 1.6 .424 1.6 -.424 1.5 -.524
slab path verge-b L@gravel-water-bound|-.1 -.01 -1.6 .424 -1.224 .8 -.376 .8 .624 -.2 .976 -.2 1.6 .424 1.6 1.5 -1.6 1.5|-.1 -.02 -1.6 .424 -1.224 .8 -.376 .8 .624 -.2 .976 -.2 1.6 .424 1.6 1.5 -1.6 1.5|-.12 -.03 -1.6 .424 -1.224 .8 -.376 .8 .624 -.2 .976 -.2 1.6 .424 1.6 1.5 -1.6 1.5|-.15 -.04 -1.6 .424 -1.224 .8 -.376 .8 .624 -.2 .976 -.2 1.6 .424 1.6 1.5 -1.6 1.5
slab path gum-1 O@gravel-water-bound|-.026 -.019 -0.368 0.612 -0.358 0.602 -0.342 0.602 -0.332 0.612 -0.332 0.628 -0.342 0.638 -0.358 0.638 -0.368 0.628|-|-|-
slab path gum-2 O@gravel-water-bound|-.026 -.019 0.102 -0.188 0.112 -0.198 0.128 -0.198 0.138 -0.188 0.138 -0.172 0.128 -0.162 0.112 -0.162 0.102 -0.172|-|-|-
slab path gum-3 O@gravel-water-bound|-.026 -.019 0.482 -0.668 0.492 -0.678 0.508 -0.678 0.518 -0.668 0.518 -0.652 0.508 -0.642 0.492 -0.642 0.482 -0.652|-|-|-
slab path gum-4 O@gravel-water-bound|-.026 -.019 -1.068 0.292 -1.058 0.282 -1.042 0.282 -1.032 0.292 -1.032 0.308 -1.042 0.318 -1.058 0.318 -1.068 0.308|-|-|-
slab ground footing-a-edge-bed D@concrete-c20|-.5 -.42 -.93 -1.6 -.91 -1.62 -.65 -1.62 -.63 -1.6 -.63 -1.34 -.65 -1.32 -.91 -1.32 -.93 -1.34|-.5 -.4 -.93 -1.59 -.9 -1.62 -.66 -1.62 -.63 -1.59 -.63 -1.35 -.66 -1.32 -.9 -1.32 -.93 -1.35|-.5 -.38 -.93 -1.58 -.89 -1.62 -.67 -1.62 -.63 -1.58 -.63 -1.36 -.67 -1.32 -.89 -1.32 -.93 -1.36|-
slab ground footing-a-edge-west D@concrete-c20|-.42 0 -.93 -1.6 -.91 -1.62 -.78 -1.62 -.78 -1.52 -.83 -1.52 -.83 -1.42 -.78 -1.42 -.78 -1.32 -.91 -1.32 -.93 -1.34|-.4 0 -.93 -1.59 -.9 -1.62 -.78 -1.62 -.78 -1.515 -.825 -1.515 -.825 -1.425 -.78 -1.425 -.78 -1.32 -.9 -1.32 -.93 -1.35|-.38 0 -.93 -1.58 -.89 -1.62 -.78 -1.62 -.78 -1.53 -.84 -1.53 -.84 -1.41 -.78 -1.41 -.78 -1.32 -.89 -1.32 -.93 -1.36|-
slab ground sleeve-a-edge-west O@steel-galvanised-weathered|-.42 .01 -.83 -1.508 -.818 -1.52 -.78 -1.52 -.78 -1.506 -.816 -1.506 -.816 -1.434 -.78 -1.434 -.78 -1.42 -.818 -1.42 -.83 -1.432|-|-|-
slab ground footing-a-edge-east H@concrete-c20|-.42 0 -.63 -1.6 -.65 -1.62 -.78 -1.62 -.78 -1.52 -.73 -1.52 -.73 -1.42 -.78 -1.42 -.78 -1.32 -.65 -1.32 -.63 -1.34|-.4 0 -.63 -1.59 -.66 -1.62 -.78 -1.62 -.78 -1.515 -.735 -1.515 -.735 -1.425 -.78 -1.425 -.78 -1.32 -.66 -1.32 -.63 -1.35|-.38 0 -.63 -1.58 -.67 -1.62 -.78 -1.62 -.78 -1.53 -.72 -1.53 -.72 -1.41 -.78 -1.41 -.78 -1.32 -.67 -1.32 -.63 -1.36|-
slab ground sleeve-a-edge-east O@steel-galvanised-weathered|-.42 .01 -.73 -1.508 -.742 -1.52 -.78 -1.52 -.78 -1.506 -.744 -1.506 -.744 -1.434 -.78 -1.434 -.78 -1.42 -.742 -1.42 -.73 -1.432|-|-|-
slab ground footing-a-edge-block H@concrete-c20|-|-|-|-.5 0 -.93 -1.57 -.88 -1.62 -.68 -1.62 -.63 -1.57 -.63 -1.37 -.68 -1.32 -.88 -1.32 -.93 -1.37
slab ground footing-a-free-bed D@concrete-c20|-.5 -.42 -.93 -.16 -.91 -.18 -.65 -.18 -.63 -.16 -.63 .1 -.65 .12 -.91 .12 -.93 .1|-.5 -.4 -.93 -.15 -.9 -.18 -.66 -.18 -.63 -.15 -.63 .09 -.66 .12 -.9 .12 -.93 .09|-.5 -.38 -.93 -.14 -.89 -.18 -.67 -.18 -.63 -.14 -.63 .08 -.67 .12 -.89 .12 -.93 .08|-
slab ground footing-a-free-west D@concrete-c20|-.42 0 -.93 -.16 -.91 -.18 -.78 -.18 -.78 -.08 -.83 -.08 -.83 .02 -.78 .02 -.78 .12 -.91 .12 -.93 .1|-.4 0 -.93 -.15 -.9 -.18 -.78 -.18 -.78 -.075 -.825 -.075 -.825 .015 -.78 .015 -.78 .12 -.9 .12 -.93 .09|-.38 0 -.93 -.14 -.89 -.18 -.78 -.18 -.78 -.09 -.84 -.09 -.84 .03 -.78 .03 -.78 .12 -.89 .12 -.93 .08|-
slab ground sleeve-a-free-west O@steel-galvanised-weathered|-.42 .01 -.83 -.068 -.818 -.08 -.78 -.08 -.78 -.066 -.816 -.066 -.816 .006 -.78 .006 -.78 .02 -.818 .02 -.83 .008|-|-|-
slab ground footing-a-free-east H@concrete-c20|-.42 0 -.63 -.16 -.65 -.18 -.78 -.18 -.78 -.08 -.73 -.08 -.73 .02 -.78 .02 -.78 .12 -.65 .12 -.63 .1|-.4 0 -.63 -.15 -.66 -.18 -.78 -.18 -.78 -.075 -.735 -.075 -.735 .015 -.78 .015 -.78 .12 -.66 .12 -.63 .09|-.38 0 -.63 -.14 -.67 -.18 -.78 -.18 -.78 -.09 -.72 -.09 -.72 .03 -.78 .03 -.78 .12 -.67 .12 -.63 .08|-
slab ground sleeve-a-free-east O@steel-galvanised-weathered|-.42 .01 -.73 -.068 -.742 -.08 -.78 -.08 -.78 -.066 -.744 -.066 -.744 .006 -.78 .006 -.78 .02 -.742 .02 -.73 .008|-|-|-
slab ground footing-a-free-block H@concrete-c20|-|-|-|-.5 0 -.93 -.13 -.88 -.18 -.68 -.18 -.63 -.13 -.63 .07 -.68 .12 -.88 .12 -.93 .07
slab ground footing-b-free-bed D@concrete-c20|-.5 -.42 .63 -.1 .65 -.12 .91 -.12 .93 -.1 .93 .16 .91 .18 .65 .18 .63 .16|-.5 -.4 .63 -.09 .66 -.12 .9 -.12 .93 -.09 .93 .15 .9 .18 .66 .18 .63 .15|-.5 -.38 .63 -.08 .67 -.12 .89 -.12 .93 -.08 .93 .14 .89 .18 .67 .18 .63 .14|-
slab ground footing-b-free-west D@concrete-c20|-.42 0 .63 -.1 .65 -.12 .78 -.12 .78 -.02 .73 -.02 .73 .08 .78 .08 .78 .18 .65 .18 .63 .16|-.4 0 .63 -.09 .66 -.12 .78 -.12 .78 -.015 .735 -.015 .735 .075 .78 .075 .78 .18 .66 .18 .63 .15|-.38 0 .63 -.08 .67 -.12 .78 -.12 .78 -.03 .72 -.03 .72 .09 .78 .09 .78 .18 .67 .18 .63 .14|-
slab ground sleeve-b-free-west O@steel-galvanised-weathered|-.42 .01 .73 -.008 .742 -.02 .78 -.02 .78 -.006 .744 -.006 .744 .066 .78 .066 .78 .08 .742 .08 .73 .068|-|-|-
slab ground footing-b-free-east H@concrete-c20|-.42 0 .93 -.1 .91 -.12 .78 -.12 .78 -.02 .83 -.02 .83 .08 .78 .08 .78 .18 .91 .18 .93 .16|-.4 0 .93 -.09 .9 -.12 .78 -.12 .78 -.015 .825 -.015 .825 .075 .78 .075 .78 .18 .9 .18 .93 .15|-.38 0 .93 -.08 .89 -.12 .78 -.12 .78 -.03 .84 -.03 .84 .09 .78 .09 .78 .18 .89 .18 .93 .14|-
slab ground sleeve-b-free-east O@steel-galvanised-weathered|-.42 .01 .83 -.008 .818 -.02 .78 -.02 .78 -.006 .816 -.006 .816 .066 .78 .066 .78 .08 .818 .08 .83 .068|-|-|-
slab ground footing-b-free-block H@concrete-c20|-|-|-|-.5 0 .63 -.07 .68 -.12 .88 -.12 .93 -.07 .93 .13 .88 .18 .68 .18 .63 .13
slab ground footing-b-edge-bed D@concrete-c20|-.5 -.42 .63 1.34 .65 1.32 .91 1.32 .93 1.34 .93 1.6 .91 1.62 .65 1.62 .63 1.6|-.5 -.4 .63 1.35 .66 1.32 .9 1.32 .93 1.35 .93 1.59 .9 1.62 .66 1.62 .63 1.59|-.5 -.38 .63 1.36 .67 1.32 .89 1.32 .93 1.36 .93 1.58 .89 1.62 .67 1.62 .63 1.58|-
slab ground footing-b-edge-west D@concrete-c20|-.42 0 .63 1.34 .65 1.32 .78 1.32 .78 1.42 .73 1.42 .73 1.52 .78 1.52 .78 1.62 .65 1.62 .63 1.6|-.4 0 .63 1.35 .66 1.32 .78 1.32 .78 1.425 .735 1.425 .735 1.515 .78 1.515 .78 1.62 .66 1.62 .63 1.59|-.38 0 .63 1.36 .67 1.32 .78 1.32 .78 1.41 .72 1.41 .72 1.53 .78 1.53 .78 1.62 .67 1.62 .63 1.58|-
slab ground sleeve-b-edge-west O@steel-galvanised-weathered|-.42 .01 .73 1.432 .742 1.42 .78 1.42 .78 1.434 .744 1.434 .744 1.506 .78 1.506 .78 1.52 .742 1.52 .73 1.508|-|-|-
slab ground footing-b-edge-east H@concrete-c20|-.42 0 .93 1.34 .91 1.32 .78 1.32 .78 1.42 .83 1.42 .83 1.52 .78 1.52 .78 1.62 .91 1.62 .93 1.6|-.4 0 .93 1.35 .9 1.32 .78 1.32 .78 1.425 .825 1.425 .825 1.515 .78 1.515 .78 1.62 .9 1.62 .93 1.59|-.38 0 .93 1.36 .89 1.32 .78 1.32 .78 1.41 .84 1.41 .84 1.53 .78 1.53 .78 1.62 .89 1.62 .93 1.58|-
slab ground sleeve-b-edge-east O@steel-galvanised-weathered|-.42 .01 .83 1.432 .818 1.42 .78 1.42 .78 1.434 .816 1.434 .816 1.506 .78 1.506 .78 1.52 .818 1.52 .83 1.508|-|-|-
slab ground footing-b-edge-block H@concrete-c20|-|-|-|-.5 0 .63 1.37 .68 1.32 .88 1.32 .93 1.37 .93 1.57 .88 1.62 .68 1.62 .63 1.57
turn bow-a-post-outer spigot-a-edge O@steel-galvanised-weathered|1 0 .027 .4 .027|1 0 .03 .4 .03|1 .02 .03 .4 .03|-
turn bow-a-post-outer rust-foot-a-edge M@steel-rusted|1 .4 .034 .48 .034|1 .4 .036 .5 .036|1 .4 .038 .52 .038|-
turn bow-a-post-outer post-a-edge-low O@steel-white-coated|1 .48 .03 .72 .03|1 .5 .03 .82 .03|1 .52 .03 .86 .03|-
turn bow-a-post-outer post-a-edge-band D@steel-red-banded|1 .72 .03 .98 .03|1 .82 .03 1.22 .03|1 .86 .03 1.22 .03|-
turn bow-a-post-outer post-a-edge-top O@steel-white-coated|1 .98 .03 1.22 .03|-|-|-
turn bow-a-post-inner spigot-a-free O@steel-galvanised-weathered|1 0 .027 .4 .027|1 0 .03 .4 .03|1 .02 .03 .4 .03|-
turn bow-a-post-inner rust-foot-a-free M@steel-rusted|1 .4 .034 .48 .034|1 .4 .036 .5 .036|1 .4 .038 .52 .038|-
turn bow-a-post-inner post-a-free-scuff C@steel-scuffed-zinc|1 .48 .03 .72 .03|1 .5 .03 .78 .03|1 .52 .03 .86 .03|-
turn bow-a-post-inner post-a-free-band D@steel-red-banded|1 .72 .03 .98 .03|1 .78 .03 1.22 .03|1 .86 .03 1.22 .03|-
turn bow-a-post-inner post-a-free-top O@steel-white-coated|1 .98 .03 1.22 .03|-|-|-
facet bow-a-rail bend-a-edge D@steel-red-banded|-.03 .03 -.03 -.15 -.03 -.075 .075 .03 .15 .03 .15 -.03 .105 -.03 .03 -.105 .03 -.15|-|-|-
facet bow-a-rail bend-a-edge-pale O@steel-white-coated|-|-.03 .03 -.03 -.15 -.03 -.06 .09 .03 .15 .03 .15 -.03 .097 -.03 .03 -.097 .03 -.15|-|-
facet bow-a-rail bend-a-free C@steel-scuffed-zinc|-.03 .03 1.47 -.15 1.47 -.075 1.365 .03 1.29 .03 1.29 -.03 1.335 -.03 1.41 -.105 1.41 -.15|-.03 .03 1.47 -.15 1.47 -.06 1.35 .03 1.29 .03 1.29 -.03 1.343 -.03 1.41 -.097 1.41 -.15|-.03 .03 1.47 -.15 1.47 -.05 1.39 .03 1.29 .03 1.29 -.03 1.35 -.03 1.41 -.09 1.41 -.15|-.09 .03 1.27 -.09 1.27 .03 1.37 .03 1.47 -.07 1.47 -.09
turn bow-a-rail rail-a-1 O@steel-white-coated|1 .15 .03 .378 .03|-|-|-
turn bow-a-rail rail-a-2 D@steel-red-banded|1 .378 .03 .606 .03|1 .15 .03 .53 .03|-|-
turn bow-a-rail rail-a-3 O@steel-white-coated|1 .606 .03 .834 .03|1 .53 .03 .91 .03|-|-
turn bow-a-rail rail-a-4 D@steel-red-banded|1 .834 .03 1.062 .03|1 .91 .03 1.29 .03|-|-
turn bow-a-rail rail-a-5 O@steel-white-coated|1 1.062 .03 1.29 .03|-|-|-
facet bow-a-rail rail-a-span O@steel-white-coated|-|-|-.03 .03 -.03 -.15 -.03 -.05 .05 .03 .45 .03 .45 -.03 .09 -.03 .03 -.09 .03 -.15|-
turn bow-a-rail rail-a-mid D@steel-red-banded|-|-|1 .45 .03 .87 .03|-
turn bow-a-rail rail-a-end O@steel-white-coated|-|-|1 .87 .03 1.29 .03|-
facet bow-a-rail rail-a-far O@steel-white-coated|-|-|-|-.09 .03 -.03 -.09 -.03 -.07 .07 .03 .45 .03 .45 -.09
facet bow-a-rail rail-a-far-band D@steel-red-banded|-|-|-|-.09 .03 .45 -.09 .45 .03 .87 .03 .87 -.09
facet bow-a-rail rail-a-far-end O@steel-white-coated|-|-|-|-.09 .03 .87 -.09 .87 .03 1.27 .03 1.27 -.09
slab bow-a-knee knee-a-bent O@steel-white-coated|-.021 .021 .03 -.021 .72 -.046 1.41 -.021 1.41 .021 .72 -.004 .03 .021|-.021 .021 .03 -.021 .72 -.061 1.41 -.021 1.41 .021 .72 -.019 .03 .021|-|-
turn bow-a-knee knee-a O@steel-white-coated|-|-|1 .03 .025 1.41 .025|-
facet bow-a-knee knee-a-far O@steel-white-coated|-|-|-|-.09 .03 .09 -.06 .09 .06 1.35 .06 1.35 -.06
slab bow-a-post-outer lock-a C@steel-scuffed-zinc|-.025 .025 .43 -.025 .49 -.025 .49 -.056 .476 -.07 .444 -.07 .43 -.056|-|-|-
turn bow-b-post-outer spigot-b-edge O@steel-galvanised-weathered|1 0 .027 .4 .027|1 0 .03 .4 .03|1 .02 .03 .4 .03|-
turn bow-b-post-outer rust-foot-b-edge M@steel-rusted|1 .4 .034 .48 .034|1 .4 .036 .5 .036|1 .4 .038 .52 .038|-
turn bow-b-post-outer post-b-edge-low O@steel-white-coated|1 .48 .03 .72 .03|1 .5 .03 .82 .03|1 .52 .03 .86 .03|-
turn bow-b-post-outer post-b-edge-band D@steel-red-banded|1 .72 .03 .98 .03|1 .82 .03 1.22 .03|1 .86 .03 1.22 .03|-
turn bow-b-post-outer post-b-edge-top O@steel-white-coated|1 .98 .03 1.22 .03|-|-|-
turn bow-b-post-inner spigot-b-free O@steel-galvanised-weathered|1 0 .027 .4 .027|1 0 .03 .4 .03|1 .02 .03 .4 .03|-
turn bow-b-post-inner rust-foot-b-free M@steel-rusted|1 .4 .034 .48 .034|1 .4 .036 .5 .036|1 .4 .038 .52 .038|-
turn bow-b-post-inner post-b-free-scuff C@steel-scuffed-zinc|1 .48 .03 .72 .03|1 .5 .03 .78 .03|1 .52 .03 .86 .03|-
turn bow-b-post-inner post-b-free-band D@steel-red-banded|1 .72 .03 .98 .03|1 .78 .03 1.22 .03|1 .86 .03 1.22 .03|-
turn bow-b-post-inner post-b-free-top O@steel-white-coated|1 .98 .03 1.22 .03|-|-|-
slab bow-b-post-inner scratch-front-1 D@steel-red-banded|-.036 -.018 .53 -.022 .54 -.022 .562 .022 .552 .022|-|-|-
slab bow-b-post-inner scratch-front-2 D@steel-red-banded|-.036 -.018 .6 -.022 .61 -.022 .626 .016 .616 .016|-|-|-
slab bow-b-post-inner scratch-front-3 D@steel-red-banded|-.036 -.018 .66 -.014 .67 -.014 .69 .022 .68 .022|-|-|-
facet bow-b-post-inner scratch-side-1 D@steel-red-banded|-.036 -.018 .56 -.016 .57 -.016 .592 .02 .582 .02|-|-|-
facet bow-b-post-inner scratch-side-2 D@steel-red-banded|-.036 -.018 .64 -.02 .65 -.02 .668 .014 .658 .014|-|-|-
slab bow-b-post-inner rust-run-front M@steel-rusted|-.034 -.02 .478 -.022 .478 .02 .488 .02 .496 .008 .526 .008 .526 -.004 .492 -.004 .488 -.022|-|-|-
facet bow-b-post-inner rust-run-side M@steel-rusted|-.034 -.02 .478 -.02 .478 .02 .5 .02 .53 .012 .53 0 .496 -.004 .488 -.02|-|-|-
facet bow-b-rail bend-b-edge D@steel-red-banded|-.03 .03 1.47 -.15 1.47 -.075 1.365 .03 1.29 .03 1.29 -.03 1.335 -.03 1.41 -.105 1.41 -.15|-|-|-
facet bow-b-rail bend-b-edge-pale O@steel-white-coated|-|-.03 .03 1.47 -.15 1.47 -.06 1.35 .03 1.29 .03 1.29 -.03 1.343 -.03 1.41 -.097 1.41 -.15|-|-
facet bow-b-rail bend-b-free C@steel-scuffed-zinc|-.03 .03 -.03 -.15 -.03 -.075 .075 .03 .15 .03 .15 -.03 .105 -.03 .03 -.105 .03 -.15|-.03 .03 -.03 -.15 -.03 -.06 .09 .03 .15 .03 .15 -.03 .097 -.03 .03 -.097 .03 -.15|-.03 .03 -.03 -.15 -.03 -.05 .05 .03 .15 .03 .15 -.03 .09 -.03 .03 -.09 .03 -.15|-.06 .06 .17 -.09 .17 .03 .07 .03 -.03 -.07 -.03 -.09
turn bow-b-rail rail-b-1 O@steel-white-coated|1 .15 .03 .378 .03|-|-|-
turn bow-b-rail rail-b-2 D@steel-red-banded|1 .378 .03 .606 .03|1 .15 .03 .53 .03|-|-
turn bow-b-rail rail-b-3 O@steel-white-coated|1 .606 .03 .834 .03|1 .53 .03 .91 .03|-|-
turn bow-b-rail rail-b-4 D@steel-red-banded|1 .834 .03 1.062 .03|1 .91 .03 1.29 .03|-|-
turn bow-b-rail rail-b-5 O@steel-white-coated|1 1.062 .03 1.29 .03|-|-|-
slab bow-b-rail sticker-top L@steel-white-coated|.024 .035 .64 -.022 .748 -.022 .736 -.006 .752 .008 .74 .022 .652 .022 .64 .01|-|-|-
facet bow-b-rail sticker-face L@steel-white-coated|-.035 -.024 .64 .022 .748 .022 .728 .004 .742 -.008 .7 -.022 .672 -.01 .65 -.022 .64 -.022|-|-|-
slab bow-b-rail bar-scratch-1 D@steel-red-banded|.018 .036 .088 -.022 .098 -.022 .112 .022 .102 .022|-|-|-
slab bow-b-rail bar-scratch-2 D@steel-red-banded|.018 .036 .122 -.022 .132 -.022 .142 .016 .132 .016|-|-|-
facet bow-b-rail rail-b-span O@steel-white-coated|-|-|-.03 .03 1.47 -.15 1.47 -.05 1.39 .03 .99 .03 .99 -.03 1.35 -.03 1.41 -.09 1.41 -.15|-
turn bow-b-rail rail-b-mid D@steel-red-banded|-|-|1 .57 .03 .99 .03|-
turn bow-b-rail rail-b-end O@steel-white-coated|-|-|1 .15 .03 .57 .03|-
facet bow-b-rail rail-b-far O@steel-white-coated|-|-|-|-.06 .06 1.47 -.09 1.47 -.07 1.37 .03 .99 .03 .99 -.09
facet bow-b-rail rail-b-far-band D@steel-red-banded|-|-|-|-.06 .06 .57 -.09 .57 .03 .99 .03 .99 -.09
facet bow-b-rail rail-b-far-end O@steel-white-coated|-|-|-|-.06 .06 .17 -.09 .17 .03 .57 .03 .57 -.09
turn bow-b-knee knee-b O@steel-white-coated|1 .03 .0212 1.41 .0212|1 .03 .0212 1.41 .0212|1 .03 .025 1.41 .025|-
turn bow-b-knee knee-b-far O@steel-white-coated|-|-|-|1 .09 .06 1.35 .06
slab bow-b-post-outer lock-b C@steel-scuffed-zinc|-.025 .025 .43 .025 .49 .025 .49 .056 .476 .07 .444 .07 .43 .056|-|-|-
slab bow-b-post-outer shackle-b D@steel-galvanised-weathered|-.036 -.025 .472 .036 .472 .045 .422 .045 .415 .049 .415 .057 .422 .061 .472 .061 .472 .07 .418 .07 .405 .061 .405 .045 .418 .036|-|-|-
""")
for sheet in s.sheets:
    plan = sheet.geometry["plan"]
    plan[:] = [shape for shape in plan if shape["id"] != "worn-exit"]
    next(shape for shape in plan if shape["id"] == "worn-line")["points"] = [[-1.6, .424], [-1.224, .8], [-.376, .8], [.624, -.2], [.976, -.2], [1.6, .424], [1.6, -.424], [1.224, -.8], [.376, -.8], [-.624, .2], [-.976, .2], [-1.6, -.424]]
glyph = s.sheets[3]
glyph.tube("bow-a-post-outer", "rust-foot-a-edge-far", "magenta", [(.4, .06), (.56, .06)], role="body", mat="steel-rusted", at=(-.03, .03))
glyph.tube("bow-a-post-inner", "rust-foot-a-free-far", "magenta", [(.4, .06), (.56, .06)], role="body", mat="steel-rusted", at=(-.03, -.03))
glyph.tube("bow-b-post-inner", "rust-foot-b-free-far", "magenta", [(.4, .06), (.56, .06)], role="body", mat="steel-rusted", at=(0, .03))
glyph.tube("bow-b-post-outer", "rust-foot-b-edge-far", "magenta", [(.4, .06), (.56, .06)], role="body", mat="steel-rusted", at=(0, -.03))
glyph.tube("bow-a-post-outer", "post-a-edge-far", "holo", [(.56, .06), (1.28, .06)], role="body", mat="steel-white-coated", at=(-.03, .03))
glyph.tube("bow-a-post-inner", "post-a-free-far", "cyan", [(.56, .06), (1.28, .06)], role="body", mat="steel-scuffed-zinc", at=(-.03, -.03))
glyph.tube("bow-b-post-inner", "post-b-free-far", "cyan", [(.56, .06), (1.28, .06)], role="body", mat="steel-scuffed-zinc", at=(0, .03))
glyph.tube("bow-b-post-outer", "post-b-edge-far", "holo", [(.56, .06), (1.28, .06)], role="body", mat="steel-white-coated", at=(0, -.03))

s.finish(
    ["Two identical tube hoops stand offset across a gravel path, each closing one half of it, so that the way through is an S; the free ends, rubbed to the bare zinc by handlebars and pedals, are the cyan lights.",
     "Zwei gleiche Rohrbügel stehen versetzt quer über einem Kiesweg, jeder sperrt eine Hälfte, der Durchgang wird zum S; die freien Enden, von Lenkern und Pedalen bis auf das blanke Zink gescheuert, sind die zyanblauen Lichter.",
     "Hoops 1.50 m long and 1.00 m high of octagonal 60 mm tube, 1.56 m apart along the path; the bends are single 45° facets instead of the 150 mm radius, the knee rail at 0.50 m is thinner, the square footings carry open sleeves.",
     "Bügel von 1,50 m Länge und 1,00 m Höhe aus achteckigem 60-mm-Rohr, 1,56 m voneinander entlang des Weges; die Bögen sind einzelne 45°-Facetten statt des Radius von 150 mm, der Knieholm auf 0,50 m ist dünner, die quadratischen Fundamente tragen offene Hülsen."],
    [["Red-white coat as pale holo and deep navy bands, three on a post and five on the rail; scuffed zinc as cyan on the free bend and the lower free post; rust feet as magenta rings 80 mm high with two runs; pedal and handlebar scratches as deep cuts 8 mm wide in the cyan of bow B, torn sticker residue on its rail, a shackle on its cyan lock lug, four gum spots of 36 mm; the knee rail of bow A a plate kinked 25 mm; footings as two chamfered halves round a zinc sleeve 14 mm thick over a bed; the worn S a deep navy strip 0.6 m wide with 45° turns, 15 mm below the paler verges.",
      "Rot-weisser Anstrich als helle Holo- und tiefe Marinebänder, drei am Pfosten und fünf am Holm; gescheuertes Zink als Zyan am freien Bogen und am unteren freien Pfosten; Rostfüsse als Magenta-Ringe von 80 mm mit zwei Läufern; Pedal- und Lenkerkratzer als tiefe Schnitte von 8 mm im Zyan von Bügel B, gerissene Kleberreste auf seinem Holm, ein Schlossbügel an seiner zyanblauen Schlosslasche, vier Kaugummiflecken von 36 mm; der Knieholm von Bügel A eine um 25 mm geknickte Platte; Fundamente als zwei gefaste Hälften um eine 14 mm starke Zinkhülse über einer Sohle; das ausgetretene S ein tiefblauer Streifen von 0,6 m mit 45°-Wendungen, 15 mm unter den helleren Rändern.",
      "Weld seams, the tube bore, the bands of the knee rails.",
      "Schweissnähte, die Rohrbohrung, die Bänder der Knieholme."],
     ["Posts in two bands, rail in three, the edge bend pale; rust rings 100 mm high and 72 mm wide; the kink of the knee rail doubled to 40 mm; sleeves merged into the footings, whose hole stays open at 90 mm; the worn S 20 mm below the verges.",
      "Pfosten in zwei Bändern, Holm in drei, der Randbogen hell; Rostringe 100 mm hoch und 72 mm breit; der Knick des Knieholms auf 40 mm verdoppelt; Hülsen in die Fundamente aufgenommen, deren Loch mit 90 mm offen bleibt; das ausgetretene S 20 mm unter den Rändern.",
      "Lock lugs, shackle, scratches, rust runs, sticker residue, gum, sleeves as parts of their own, the third post band, two rail bands.",
      "Schlosslaschen, Schlossbügel, Kratzer, Rostläufer, Kleberreste, Kaugummi, Hülsen als eigene Teile, das dritte Pfostenband, zwei Holmbänder."],
     ["Rust rings 120 mm high; posts pale or cyan below and deep above; rail in three bands, the pale edge band one plate with its bend, the free bend a cyan plate; knee rails straight and 50 mm thick; footings with a hole of 120 mm over a thicker bed; the worn S 30 mm below verges of a path 120 mm thick; pen 0.05 mm so that the bands stay open.",
      "Rostringe 120 mm hoch; Pfosten unten hell oder zyan und oben tief; Holm in drei Bändern, das helle Randband eine Platte mit seinem Bogen, der freie Bogen eine Zyanplatte; Knieholme gerade und 50 mm stark; Fundamente mit einem Loch von 120 mm über einer stärkeren Sohle; das ausgetretene S 30 mm unter den Rändern eines 120 mm starken Weges; Strich 0,05 mm, damit die Bänder offen bleiben.",
      "The kink of the knee rail, the third post band, all small marks.",
      "Der Knick des Knieholms, das dritte Pfostenband, alle kleinen Spuren."],
     ["Each hoop of 120 mm tube inside the true outline: rust feet as magenta blocks 160 mm high, a pale edge post, the rail pale, deep, pale, the free bend with the free post as the cyan light, a pale knee rail; footings solid blocks; the tube of bow A is widened towards its upper side, so that it lies on the verge and not in it; the worn S a full-width band 40 mm below the verges of a path 150 mm thick; pen 0.04 mm so that the bands stay open.",
      "Jeder Bügel aus 120-mm-Rohr innerhalb des wahren Umrisses: Rostfüsse als Magenta-Blöcke von 160 mm Höhe, ein heller Randpfosten, der Holm hell, tief, hell, der freie Bogen mit dem freien Pfosten als Zyanlicht, ein heller Knieholm; Fundamente als volle Blöcke; das Rohr von Bügel A ist zu seiner Oberseite hin verbreitert, damit es auf dem Bankett liegt und nicht darin; das ausgetretene S ein Band in voller Breite 40 mm unter den Rändern eines 150 mm starken Weges; Strich 0,04 mm, damit die Bänder offen bleiben.",
      "Spigots, sleeve holes, post bands.",
      "Zapfen, Hülsenlöcher, Pfostenbänder."]])
fine_lines(s, {50: 0.08, 100: 0.08, 200: 0.06, 500: 0.04}, {50: 0.1, 100: 0.08, 200: 0.05, 500: 0.04})
paint_order(s)
