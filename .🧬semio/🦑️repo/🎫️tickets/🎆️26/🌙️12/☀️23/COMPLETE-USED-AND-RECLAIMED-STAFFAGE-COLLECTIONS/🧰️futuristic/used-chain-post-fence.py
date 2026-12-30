"""⛓ Four cast-iron chain posts edge a lawn, two leaning, one without its ball: the galvanised replacement chain glows cyan between two dark swags.

See ../styles-brief.md and ../style-notes-futuristic.md.
"""
import sys
from pathlib import Path
K = next(p for p in Path(__file__).resolve().parents if (p / "slot.py").is_file())
sys.path.insert(0, str(K.parents[2] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️futuristic"))
from plant_studio import Plant

s = Plant("used-chain-post-fence", "cast-iron", "chain-galv", "🧱️components")
s.cut("""
facet post-1 footing-1 D@concrete|-.15 .15 0 -.12 .03 -.15 .5 -.15 .5 .15 .03 .15 0 .12|-.15 .15 0 -.11 .04 -.15 .5 -.15 .5 .15 .04 .15 0 .11|-.15 .15 0 -.1 .05 -.15 .5 -.15 .5 .15 .05 .15 0 .1|-.15 .15 0 -.05 .1 -.15 .5 -.15 .5 .15 .1 .15 0 .05
turn post-1 base-1 D|1 .5 .075 .53 .075|-|-|-
turn post-1 plinth-1 D|1 .53 .066 .606 .066 .66 .044|1 .5 .075 .62 .07 .66 .044|1 .5 .075 .64 .06|-
turn post-1 shaft-1 H|1 .66 .042 1.12 .034|1 .66 .042 1.12 .034|1 .64 .045 1.28 .035|1 .5 .085 1.27 .0625
turn post-1 collar-1 L|1 1.12 .046 1.14 .046|1 1.12 .048 1.15 .04 1.29 .03|-|-
turn post-1 neck-1 H|1 1.14 .04 1.26 .04 1.29 .028|-|-|-
turn post-1 break-1 M@cast-iron|1 1.29 .032 1.306 .024|1 1.29 .036 1.31 .026|1 1.28 .045 1.306 .035|-
facet post-1 eye-1-a O@chain-old|-.006 .006 1.173 .063 1.2 .09 1.227 .063 1.2 .036|-.0125 .0125 1.165 .066 1.2 .101 1.235 .066 1.2 .031|-|-
facet post-1 eye-1-b O@chain-old|-.006 .006 1.173 -.063 1.2 -.09 1.227 -.063 1.2 -.036|-.0125 .0125 1.165 -.066 1.2 -.101 1.235 -.066 1.2 -.031|-|-
facet post-2 footing-2 D@concrete|-.15 .15 0 -.12 .03 -.15 .5 -.15 .5 .15 .03 .15 0 .12|-.15 .15 0 -.11 .04 -.15 .5 -.15 .5 .15 .04 .15 0 .11|-.15 .15 0 -.1 .05 -.15 .5 -.15 .5 .15 .05 .15 0 .1|-.15 .15 0 -.05 .1 -.15 .5 -.15 .5 .15 .1 .15 0 .05
turn post-2 base-2 D|1 .5 .075 .53 .075|-|-|-
turn post-2 plinth-2 D|1 .53 .066 .606 .066 .66 .044|1 .5 .075 .62 .07 .66 .044|1 .5 .075 .64 .06|-
turn post-2 shaft-2 H|1 .66 .042 1.12 .034|1 .66 .042 1.12 .034|1 .64 .045 1.28 .035|1 .5 .085 1.27 .0625
turn post-2 collar-2 L|1 1.12 .046 1.14 .046|1 1.12 .048 1.15 .04 1.29 .03|-|-
turn post-2 neck-2 H|1 1.14 .04 1.26 .04 1.3 .028|-|-|-
turn post-2 ball-2 L|1 1.3 .028 1.322 .05 1.36 .05 1.4 .012|1 1.29 .03 1.335 .052 1.4 .02|1 1.28 .035 1.335 .055 1.4 .025|1 1.27 .085 1.4 .045
facet post-2 eye-2-a O@chain-old|-.006 .006 1.173 .063 1.2 .09 1.227 .063 1.2 .036|-.0125 .0125 1.165 .066 1.2 .101 1.235 .066 1.2 .031|-|-
facet post-2 eye-2-b O@chain-old|-.006 .006 1.173 -.063 1.2 -.09 1.227 -.063 1.2 -.036|-.0125 .0125 1.165 -.066 1.2 -.101 1.235 -.066 1.2 -.031|-|-
facet post-3 footing-3 D@concrete|-.15 .15 0 -.12 .03 -.15 .5 -.15 .5 .15 .03 .15 0 .12|-.15 .15 0 -.11 .04 -.15 .5 -.15 .5 .15 .04 .15 0 .11|-.15 .15 0 -.1 .05 -.15 .5 -.15 .5 .15 .05 .15 0 .1|-.15 .15 0 -.05 .1 -.15 .5 -.15 .5 .15 .1 .15 0 .05
turn post-3 base-3 D|1 .5 .075 .53 .075|-|-|-
turn post-3 plinth-3 D|1 .53 .066 .606 .066 .66 .044|1 .5 .075 .62 .07 .66 .044|1 .5 .075 .64 .06|-
turn post-3 shaft-3 H|1 .66 .042 1.12 .034|1 .66 .042 1.12 .034|1 .64 .045 1.28 .035|1 .5 .085 1.27 .0625
turn post-3 collar-3 L|1 1.12 .046 1.14 .046|1 1.12 .048 1.15 .04 1.29 .03|-|-
turn post-3 neck-3 H|1 1.14 .04 1.26 .04 1.3 .028|-|-|-
turn post-3 ball-3 L|1 1.3 .028 1.322 .05 1.36 .05 1.4 .012|1 1.29 .03 1.335 .052 1.4 .02|1 1.28 .035 1.335 .055 1.4 .025|1 1.27 .085 1.4 .045
facet post-3 eye-3-a O@chain-old|-.006 .006 1.173 .063 1.2 .09 1.227 .063 1.2 .036|-.0125 .0125 1.165 .066 1.2 .101 1.235 .066 1.2 .031|-|-
facet post-3 eye-3-b O@chain-old|-.006 .006 1.173 -.063 1.2 -.09 1.227 -.063 1.2 -.036|-.0125 .0125 1.165 -.066 1.2 -.101 1.235 -.066 1.2 -.031|-|-
facet post-4 footing-4 D@concrete|-.15 .15 0 -.12 .03 -.15 .5 -.15 .5 .15 .03 .15 0 .12|-.15 .15 0 -.11 .04 -.15 .5 -.15 .5 .15 .04 .15 0 .11|-.15 .15 0 -.1 .05 -.15 .5 -.15 .5 .15 .05 .15 0 .1|-.15 .15 0 -.05 .1 -.15 .5 -.15 .5 .15 .1 .15 0 .05
turn post-4 base-4 D|1 .5 .075 .53 .075|-|-|-
turn post-4 plinth-4 D|1 .53 .066 .606 .066 .66 .044|1 .5 .075 .62 .07 .66 .044|1 .5 .075 .64 .06|-
turn post-4 shaft-4 H|1 .66 .042 1.12 .034|1 .66 .042 1.12 .034|1 .64 .045 1.28 .035|1 .5 .085 1.27 .0625
turn post-4 collar-4 L|1 1.12 .046 1.14 .046|1 1.12 .048 1.15 .04 1.29 .03|-|-
turn post-4 neck-4 H|1 1.14 .04 1.26 .04 1.3 .028|-|-|-
turn post-4 ball-4 L|1 1.3 .028 1.322 .05 1.36 .05 1.4 .012|1 1.29 .03 1.335 .052 1.4 .02|1 1.28 .035 1.335 .055 1.4 .025|1 1.27 .085 1.4 .045
facet post-4 eye-4-a O@chain-old|-.006 .006 1.173 .063 1.2 .09 1.227 .063 1.2 .036|-.0125 .0125 1.165 .066 1.2 .101 1.235 .066 1.2 .031|-|-
facet post-4 eye-4-b O@chain-old|-.006 .006 1.173 -.063 1.2 -.09 1.227 -.063 1.2 -.036|-.0125 .0125 1.165 -.066 1.2 -.101 1.235 -.066 1.2 -.031|-|-
slab chain-1-01 link-1-01 L@chain-old|-.0063 .0063 -.016 0 .004 .02 .049 .02 .069 0 .049 -.02 .004 -.02|-|-|-
facet chain-1-01 link-1-02 H@chain-old|-.0063 .0063 .049 0 .069 .02 .114 .02 .134 0 .114 -.02 .069 -.02|-|-|-
turn chain-1-01 rod-1-01-100 H@chain-old|-|1 0 .015 .124 .015|-|-
slab chain-1-02 link-1-03 L@chain-old|-.0063 .0063 -.01 0 .01 .02 .055 .02 .075 0 .055 -.02 .01 -.02|-|-|-
facet chain-1-02 link-1-04 H@chain-old|-.0063 .0063 .055 0 .075 .02 .12 .02 .14 0 .12 -.02 .075 -.02|-|-|-
turn chain-1-02 rod-1-02-100 L@chain-old|-|1 0 .015 .13 .015|-|-
slab chain-1-03 link-1-05 L@chain-old|-.0063 .0063 -.01 0 .01 .02 .055 .02 .075 0 .055 -.02 .01 -.02|-|-|-
facet chain-1-03 link-1-06 H@chain-old|-.0063 .0063 .055 0 .075 .02 .12 .02 .14 0 .12 -.02 .075 -.02|-|-|-
turn chain-1-03 rod-1-03-100 H@chain-old|-|1 0 .015 .13 .015|-|-
slab chain-1-04 link-1-07 L@chain-old|-.0063 .0063 -.01 0 .01 .02 .055 .02 .075 0 .055 -.02 .01 -.02|-|-|-
facet chain-1-04 link-1-08 H@chain-old|-.0063 .0063 .055 0 .075 .02 .12 .02 .14 0 .12 -.02 .075 -.02|-|-|-
turn chain-1-04 rod-1-04-100 L@chain-old|-|1 0 .015 .13 .015|-|-
slab chain-1-05 link-1-09 L@chain-old|-.0063 .0063 -.01 0 .01 .02 .055 .02 .075 0 .055 -.02 .01 -.02|-|-|-
facet chain-1-05 link-1-10 H@chain-old|-.0063 .0063 .055 0 .075 .02 .12 .02 .14 0 .12 -.02 .075 -.02|-|-|-
turn chain-1-05 rod-1-05-100 H@chain-old|-|1 0 .015 .13 .015|-|-
slab chain-1-06 link-1-11 L@chain-old|-.0063 .0063 -.01 0 .01 .02 .055 .02 .075 0 .055 -.02 .01 -.02|-|-|-
facet chain-1-06 link-1-12 H@chain-old|-.0063 .0063 .055 0 .075 .02 .12 .02 .14 0 .12 -.02 .075 -.02|-|-|-
turn chain-1-06 rod-1-06-100 L@chain-old|-|1 0 .015 .13 .015|-|-
slab chain-1-07 link-1-13 L@chain-old|-.0063 .0063 -.01 0 .01 .02 .055 .02 .075 0 .055 -.02 .01 -.02|-|-|-
facet chain-1-07 link-1-14 H@chain-old|-.0063 .0063 .055 0 .075 .02 .12 .02 .14 0 .12 -.02 .075 -.02|-|-|-
turn chain-1-07 rod-1-07-100 H@chain-old|-|1 0 .015 .13 .015|-|-
slab chain-1-08 link-1-15 L@chain-old|-.0063 .0063 -.01 0 .01 .02 .055 .02 .075 0 .055 -.02 .01 -.02|-|-|-
facet chain-1-08 link-1-16 H@chain-old|-.0063 .0063 .055 0 .075 .02 .12 .02 .14 0 .12 -.02 .075 -.02|-|-|-
turn chain-1-08 rod-1-08-100 L@chain-old|-|1 0 .015 .13 .015|-|-
slab chain-1-09 link-1-17 L@chain-old|-.0063 .0063 -.01 0 .01 .02 .055 .02 .075 0 .055 -.02 .01 -.02|-|-|-
facet chain-1-09 link-1-18 H@chain-old|-.0063 .0063 .055 0 .075 .02 .12 .02 .14 0 .12 -.02 .075 -.02|-|-|-
turn chain-1-09 rod-1-09-100 H@chain-old|-|1 0 .015 .13 .015|-|-
slab chain-1-10 link-1-19 L@chain-old|-.0063 .0063 -.01 0 .01 .02 .055 .02 .075 0 .055 -.02 .01 -.02|-|-|-
facet chain-1-10 link-1-20 H@chain-old|-.0063 .0063 .055 0 .075 .02 .12 .02 .14 0 .12 -.02 .075 -.02|-|-|-
turn chain-1-10 rod-1-10-100 L@chain-old|-|1 0 .015 .13 .015|-|-
slab chain-1-11 link-1-21 L@chain-old|-.0063 .0063 -.01 0 .01 .02 .055 .02 .075 0 .055 -.02 .01 -.02|-|-|-
facet chain-1-11 link-1-22 H@chain-old|-.0063 .0063 .055 0 .075 .02 .12 .02 .14 0 .12 -.02 .075 -.02|-|-|-
turn chain-1-11 rod-1-11-100 H@chain-old|-|1 0 .015 .13 .015|-|-
slab chain-1-12 link-1-23 L@chain-old|-.0063 .0063 -.01 0 .01 .02 .055 .02 .075 0 .055 -.02 .01 -.02|-|-|-
facet chain-1-12 link-1-24 H@chain-old|-.0063 .0063 .055 0 .075 .02 .12 .02 .14 0 .12 -.02 .075 -.02|-|-|-
turn chain-1-12 rod-1-12-100 L@chain-old|-|1 0 .015 .13 .015|-|-
slab chain-1-13 link-1-25 L@chain-old|-.0063 .0063 -.01 0 .01 .02 .055 .02 .075 0 .055 -.02 .01 -.02|-|-|-
turn chain-1-13 rod-1-13-100 H@chain-old|-|1 0 .015 .059 .015|-|-
slab chain-2-01 link-2-01 O@chain-galv|-.0063 .0063 -.016 0 .004 .02 .049 .02 .069 0 .049 -.02 .004 -.02|-|-|-
facet chain-2-01 link-2-02 C@chain-galv|-.0063 .0063 .049 0 .069 .02 .114 .02 .134 0 .114 -.02 .069 -.02|-|-|-
turn chain-2-01 rod-2-01-100 C@chain-galv|-|1 0 .015 .124 .015|-|-
slab chain-2-02 link-2-03 O@chain-galv|-.0063 .0063 -.01 0 .01 .02 .055 .02 .075 0 .055 -.02 .01 -.02|-|-|-
facet chain-2-02 link-2-04 C@chain-galv|-.0063 .0063 .055 0 .075 .02 .12 .02 .14 0 .12 -.02 .075 -.02|-|-|-
turn chain-2-02 rod-2-02-100 O@chain-galv|-|1 0 .015 .13 .015|-|-
slab chain-2-03 link-2-05 O@chain-galv|-.0063 .0063 -.01 0 .01 .02 .055 .02 .075 0 .055 -.02 .01 -.02|-|-|-
facet chain-2-03 link-2-06 C@chain-galv|-.0063 .0063 .055 0 .075 .02 .12 .02 .14 0 .12 -.02 .075 -.02|-|-|-
turn chain-2-03 rod-2-03-100 C@chain-galv|-|1 0 .015 .13 .015|-|-
slab chain-2-04 link-2-07 O@chain-galv|-.0063 .0063 -.01 0 .01 .02 .055 .02 .075 0 .055 -.02 .01 -.02|-|-|-
facet chain-2-04 link-2-08 C@chain-galv|-.0063 .0063 .055 0 .075 .02 .12 .02 .14 0 .12 -.02 .075 -.02|-|-|-
turn chain-2-04 rod-2-04-100 O@chain-galv|-|1 0 .015 .13 .015|-|-
slab chain-2-05 link-2-09 O@chain-galv|-.0063 .0063 -.01 0 .01 .02 .055 .02 .075 0 .055 -.02 .01 -.02|-|-|-
facet chain-2-05 link-2-10 C@chain-galv|-.0063 .0063 .055 0 .075 .02 .12 .02 .14 0 .12 -.02 .075 -.02|-|-|-
turn chain-2-05 rod-2-05-100 C@chain-galv|-|1 0 .015 .13 .015|-|-
slab chain-2-06 link-2-11 O@chain-galv|-.0063 .0063 -.01 0 .01 .02 .055 .02 .075 0 .055 -.02 .01 -.02|-|-|-
facet chain-2-06 link-2-12 C@chain-galv|-.0063 .0063 .055 0 .075 .02 .12 .02 .14 0 .12 -.02 .075 -.02|-|-|-
turn chain-2-06 rod-2-06-100 O@chain-galv|-|1 0 .015 .13 .015|-|-
slab chain-2-07 link-2-13 O@chain-galv|-.0063 .0063 -.01 0 .01 .02 .055 .02 .075 0 .055 -.02 .01 -.02|-|-|-
facet chain-2-07 link-2-14 C@chain-galv|-.0063 .0063 .055 0 .075 .02 .12 .02 .14 0 .12 -.02 .075 -.02|-|-|-
turn chain-2-07 rod-2-07-100 C@chain-galv|-|1 0 .015 .13 .015|-|-
slab chain-2-08 link-2-15 O@chain-galv|-.0063 .0063 -.01 0 .01 .02 .055 .02 .075 0 .055 -.02 .01 -.02|-|-|-
facet chain-2-08 link-2-16 C@chain-galv|-.0063 .0063 .055 0 .075 .02 .12 .02 .14 0 .12 -.02 .075 -.02|-|-|-
turn chain-2-08 rod-2-08-100 O@chain-galv|-|1 0 .015 .13 .015|-|-
slab chain-2-09 link-2-17 O@chain-galv|-.0063 .0063 -.01 0 .01 .02 .055 .02 .075 0 .055 -.02 .01 -.02|-|-|-
facet chain-2-09 link-2-18 C@chain-galv|-.0063 .0063 .055 0 .075 .02 .12 .02 .14 0 .12 -.02 .075 -.02|-|-|-
turn chain-2-09 rod-2-09-100 C@chain-galv|-|1 0 .015 .13 .015|-|-
slab chain-2-10 link-2-19 O@chain-galv|-.0063 .0063 -.01 0 .01 .02 .055 .02 .075 0 .055 -.02 .01 -.02|-|-|-
facet chain-2-10 link-2-20 C@chain-galv|-.0063 .0063 .055 0 .075 .02 .12 .02 .14 0 .12 -.02 .075 -.02|-|-|-
turn chain-2-10 rod-2-10-100 O@chain-galv|-|1 0 .015 .13 .015|-|-
slab chain-2-11 link-2-21 O@chain-galv|-.0063 .0063 -.01 0 .01 .02 .055 .02 .075 0 .055 -.02 .01 -.02|-|-|-
facet chain-2-11 link-2-22 C@chain-galv|-.0063 .0063 .055 0 .075 .02 .12 .02 .14 0 .12 -.02 .075 -.02|-|-|-
turn chain-2-11 rod-2-11-100 C@chain-galv|-|1 0 .015 .13 .015|-|-
slab chain-2-12 link-2-23 O@chain-galv|-.0063 .0063 -.01 0 .01 .02 .055 .02 .075 0 .055 -.02 .01 -.02|-|-|-
facet chain-2-12 link-2-24 C@chain-galv|-.0063 .0063 .055 0 .075 .02 .12 .02 .14 0 .12 -.02 .075 -.02|-|-|-
turn chain-2-12 rod-2-12-100 O@chain-galv|-|1 0 .015 .13 .015|-|-
slab chain-2-13 link-2-25 O@chain-galv|-.0063 .0063 -.01 0 .01 .02 .055 .02 .075 0 .055 -.02 .01 -.02|-|-|-
turn chain-2-13 rod-2-13-100 C@chain-galv|-|1 0 .015 .059 .015|-|-
slab chain-3-01 link-3-01 L@chain-old|-.0063 .0063 -.016 0 .004 .02 .049 .02 .069 0 .049 -.02 .004 -.02|-|-|-
facet chain-3-01 link-3-02 H@chain-old|-.0063 .0063 .049 0 .069 .02 .114 .02 .134 0 .114 -.02 .069 -.02|-|-|-
turn chain-3-01 rod-3-01-100 H@chain-old|-|1 0 .015 .124 .015|-|-
slab chain-3-02 link-3-03 L@chain-old|-.0063 .0063 -.01 0 .01 .02 .055 .02 .075 0 .055 -.02 .01 -.02|-|-|-
facet chain-3-02 link-3-04 H@chain-old|-.0063 .0063 .055 0 .075 .02 .12 .02 .14 0 .12 -.02 .075 -.02|-|-|-
turn chain-3-02 rod-3-02-100 L@chain-old|-|1 0 .015 .13 .015|-|-
slab chain-3-03 link-3-05 L@chain-old|-.0063 .0063 -.01 0 .01 .02 .055 .02 .075 0 .055 -.02 .01 -.02|-|-|-
facet chain-3-03 link-3-06 H@chain-old|-.0063 .0063 .055 0 .075 .02 .12 .02 .14 0 .12 -.02 .075 -.02|-|-|-
turn chain-3-03 rod-3-03-100 H@chain-old|-|1 0 .015 .13 .015|-|-
slab chain-3-04 link-3-07 L@chain-old|-.0063 .0063 -.01 0 .01 .02 .055 .02 .075 0 .055 -.02 .01 -.02|-|-|-
facet chain-3-04 link-3-08 H@chain-old|-.0063 .0063 .055 0 .075 .02 .12 .02 .14 0 .12 -.02 .075 -.02|-|-|-
turn chain-3-04 rod-3-04-100 L@chain-old|-|1 0 .015 .13 .015|-|-
slab chain-3-05 link-3-09 L@chain-old|-.0063 .0063 -.01 0 .01 .02 .055 .02 .075 0 .055 -.02 .01 -.02|-|-|-
facet chain-3-05 link-3-10 H@chain-old|-.0063 .0063 .055 0 .075 .02 .12 .02 .14 0 .12 -.02 .075 -.02|-|-|-
turn chain-3-05 rod-3-05-100 H@chain-old|-|1 0 .015 .13 .015|-|-
slab chain-3-06 link-3-11 L@chain-old|-.0063 .0063 -.01 0 .01 .02 .055 .02 .075 0 .055 -.02 .01 -.02|-|-|-
facet chain-3-06 link-3-12 H@chain-old|-.0063 .0063 .055 0 .075 .02 .12 .02 .14 0 .12 -.02 .075 -.02|-|-|-
turn chain-3-06 rod-3-06-100 L@chain-old|-|1 0 .015 .13 .015|-|-
slab chain-3-07 link-3-13 L@chain-old|-.0063 .0063 -.01 0 .01 .02 .055 .02 .075 0 .055 -.02 .01 -.02|-|-|-
facet chain-3-07 link-3-14 H@chain-old|-.0063 .0063 .055 0 .075 .02 .12 .02 .14 0 .12 -.02 .075 -.02|-|-|-
turn chain-3-07 rod-3-07-100 H@chain-old|-|1 0 .015 .13 .015|-|-
slab chain-3-08 link-3-15 L@chain-old|-.0063 .0063 -.01 0 .01 .02 .055 .02 .075 0 .055 -.02 .01 -.02|-|-|-
facet chain-3-08 link-3-16 H@chain-old|-.0063 .0063 .055 0 .075 .02 .12 .02 .14 0 .12 -.02 .075 -.02|-|-|-
turn chain-3-08 rod-3-08-100 L@chain-old|-|1 0 .015 .13 .015|-|-
slab chain-3-09 link-3-17 L@chain-old|-.0063 .0063 -.01 0 .01 .02 .055 .02 .075 0 .055 -.02 .01 -.02|-|-|-
facet chain-3-09 link-3-18 H@chain-old|-.0063 .0063 .055 0 .075 .02 .12 .02 .14 0 .12 -.02 .075 -.02|-|-|-
turn chain-3-09 rod-3-09-100 H@chain-old|-|1 0 .015 .13 .015|-|-
slab chain-3-10 link-3-19 L@chain-old|-.0063 .0063 -.01 0 .01 .02 .055 .02 .075 0 .055 -.02 .01 -.02|-|-|-
facet chain-3-10 link-3-20 H@chain-old|-.0063 .0063 .055 0 .075 .02 .12 .02 .14 0 .12 -.02 .075 -.02|-|-|-
turn chain-3-10 rod-3-10-100 L@chain-old|-|1 0 .015 .13 .015|-|-
slab chain-3-11 link-3-21 L@chain-old|-.0063 .0063 -.01 0 .01 .02 .055 .02 .075 0 .055 -.02 .01 -.02|-|-|-
facet chain-3-11 link-3-22 H@chain-old|-.0063 .0063 .055 0 .075 .02 .12 .02 .14 0 .12 -.02 .075 -.02|-|-|-
turn chain-3-11 rod-3-11-100 H@chain-old|-|1 0 .015 .13 .015|-|-
slab chain-3-12 link-3-23 L@chain-old|-.0063 .0063 -.01 0 .01 .02 .055 .02 .075 0 .055 -.02 .01 -.02|-|-|-
facet chain-3-12 link-3-24 H@chain-old|-.0063 .0063 .055 0 .075 .02 .12 .02 .14 0 .12 -.02 .075 -.02|-|-|-
turn chain-3-12 rod-3-12-100 L@chain-old|-|1 0 .015 .13 .015|-|-
slab chain-3-13 link-3-25 L@chain-old|-.0063 .0063 -.01 0 .01 .02 .055 .02 .075 0 .055 -.02 .01 -.02|-|-|-
turn chain-3-13 rod-3-13-100 H@chain-old|-|1 0 .015 .059 .015|-|-
""")
module, glyph = s.sheets[2], s.sheets[3]
for chain in (1, 2, 3):
    new = chain == 2
    for piece in range(1, 14):
        bone = f"chain-{chain}-{piece:02d}"
        length = .124 if piece == 1 else .059 if piece == 13 else .13
        start, end = (-.05 if piece == 1 else 0), length + (.05 if piece == 13 else 0)
        material = "chain-galv" if new else "chain-old"
        module.tube(bone, f"rod-{chain}-{piece:02d}", "cyan" if new else "hull" if piece % 2 else "hull-deep", [(start, .025), (end, .025)], role="body", mat=material, at=(.006, 0))
        radius = .05 if new else .0625
        glyph.tube(bone, f"rod-{chain}-{piece:02d}", "cyan" if new else "hull", [(start, radius), (end, radius)], role="body", mat=material, at=(radius - .019, 0))

s.finish(
    ["Four cast-iron chain posts with three sagging chains edge a lawn; the galvanised replacement chain is the cyan swag between two dark ones.",
     "Vier gusseiserne Kettenpfosten mit drei durchhängenden Ketten säumen einen Rasen; die verzinkte Ersatzkette ist der zyanblaue Bogen zwischen zwei dunklen.",
     "Slim octagonal posts 0.90 m high with dark plinth, tapered shaft and a faceted gem for the ball, 1.70 m apart; posts two and four lean, post one ends in a magenta break where its ball is missing.",
     "Schlanke achteckige Pfosten von 0,90 m mit dunklem Sockel, verjüngtem Schaft und facettiertem Stein statt der Kugel, im Abstand von 1,70 m; Pfosten zwei und vier neigen sich, Pfosten eins endet in einem magentafarbenen Bruch, wo die Kugel fehlt."],
    [["Turned posts as octagonal shells in five navy tiers, ball as a pointed gem, eyes as holo diamonds; every link a chamfered plate 12.5 mm thick, face-on and edge-on in turn; the broken neck is a magenta ring 16 mm high.",
      "Gedrehte Pfosten als Achteckschalen in fünf Marinestufen, Kugel als spitzer Stein, Ösen als Holo-Rauten; jedes Glied eine gefaste Platte von 12,5 mm, abwechselnd in Ansicht und Kante; der gebrochene Hals ist ein Magenta-Ring von 16 mm.",
      "Root in the concrete, rust runs, flaking paint, mower scuffs, moss on the footings, lichen on the balls.",
      "Wurzel im Beton, Rostläufer, abblätternder Anstrich, Mäherspuren, Moos auf den Fundamenten, Flechten auf den Kugeln."],
     ["Plinth, shaft and head one shell each, ball as a double cone; each chain piece of two links one octagonal rod of 30 mm, pieces alternating in tone; eyes widened to 70 mm, break ring to 20 mm.",
      "Sockel, Schaft und Kopf je eine Schale, Kugel als Doppelkegel; jedes Kettenstück aus zwei Gliedern ein Achteckstab von 30 mm, Stücke im Ton wechselnd; Ösen auf 70 mm, Bruchring auf 20 mm verbreitert.",
      "Single links, plinth step, neck as a part of its own.",
      "Einzelne Glieder, Sockelstufe, Hals als eigenes Teil."],
     ["Post as plinth, one tapered shaft and gem; chain rods widened to 50 mm, upwards only so that a chain laid on the lawn stays on it, and run into the shafts in place of the eyes, the old chains in two navy steps, the new one a single cyan line; break as a node of 90 mm.",
      "Pfosten als Sockel, ein verjüngter Schaft und Stein; Kettenstäbe auf 50 mm verbreitert, nur nach oben, damit eine auf den Rasen gelegte Kette auf ihm bleibt, und statt der Ösen bis in die Schäfte geführt, die alten Ketten in zwei Marinestufen, die neue eine einzige Zyanlinie; Bruch als Knoten von 90 mm.",
      "Eyes, collar, third navy step on the chains.",
      "Ösen, Bund, dritte Marinestufe an den Ketten."],
     ["Post one tapered pylon of 170 to 125 mm under a faceted bud; old chains as rods of 125 mm, the new chain as the cyan light of 100 mm, all widened upwards from the true underside; post one stays without bud.",
      "Pfosten ein verjüngter Pylon von 170 auf 125 mm unter einer facettierten Knospe; alte Ketten als Stäbe von 125 mm, die neue Kette als Zyanlicht von 100 mm, alle von der wahren Unterseite nach oben verbreitert; Pfosten eins bleibt ohne Knospe.",
      "Plinth, eyes, magenta break, tone change along the chains.",
      "Sockel, Ösen, Magenta-Bruch, Tonwechsel entlang der Ketten."]])
from fine_lines import fine_lines
from paint_order import paint_order
fine_lines(s, {100: 0.06, 200: 0.05, 500: 0.04}, {500: 0.08})
paint_order(s)
