"""🧊 A used air-cooled chiller on two bearers: the open service bay glows as a cyan window behind two octagonal compressor shells, a V of fin coils carries a holed deck with two two-tone cowl rings, the removed panel lies as a holo sheet on the floor and the dented fin patch is the magenta mark.

See ../styles-brief.md and ../style-notes-futuristic.md.
"""
import sys
from pathlib import Path
K = next(p for p in Path(__file__).resolve().parents if (p / "slot.py").is_file())
sys.path.insert(0, str(K.parents[2] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️futuristic"))
from plant_studio import Plant
from fine_lines import fine_lines
from paint_order import paint_order

s = Plant("used-air-cooled-chiller", "powder-coat-faded", "powder-coat-faded", "🧱️components")
s.cut("""
sail bearers bearer-rear D@bearer-softwood|-.6 .6 -.67 0 -.53 0 -.53 .13 -.54 .14 -.66 .14 -.67 .13|-.6 .6 -.67 0 -.53 0 -.53 .12 -.55 .14 -.65 .14 -.67 .12|-.6 .6 -.67 0 -.53 0 -.53 .1 -.57 .14 -.63 .14 -.67 .1|-.6 .6 -.67 0 -.53 0 -.53 .14 -.67 .14
sail bearers bearer-front D@bearer-softwood|-.6 .6 .53 0 .67 0 .67 .13 .66 .14 .54 .14 .53 .13|-.6 .6 .53 0 .67 0 .67 .12 .65 .14 .55 .14 .53 .12|-.6 .6 .53 0 .67 0 .67 .1 .63 .14 .57 .14 .53 .1|-.6 .6 .53 0 .67 0 .67 .14 .53 .14
sail isolators iso-rear-r L@painted-steel|-.52 -.42 -.93 .02 -.77 .02 -.77 .035 -.82 .05 -.82 .11 -.79 .125 -.79 .14 -.91 .14 -.91 .125 -.88 .11 -.88 .05 -.93 .035|-.52 -.4 -.93 .02 -.77 .02 -.77 .05 -.81 .07 -.81 .14 -.89 .14 -.89 .07 -.93 .05|-|-
sail isolators iso-front-r L@painted-steel|-.52 -.42 .77 .02 .93 .02 .93 .035 .88 .05 .88 .11 .91 .125 .91 .14 .79 .14 .79 .125 .82 .11 .82 .05 .77 .035|-.52 -.4 .77 .02 .93 .02 .93 .05 .89 .07 .89 .14 .81 .14 .81 .07 .77 .05|-|-
sail isolators iso-rear-l L@painted-steel|.42 .52 -.93 .02 -.77 .02 -.77 .035 -.82 .05 -.82 .11 -.79 .125 -.79 .14 -.91 .14 -.91 .125 -.88 .11 -.88 .05 -.93 .035|.4 .52 -.93 .02 -.77 .02 -.77 .05 -.81 .07 -.81 .14 -.89 .14 -.89 .07 -.93 .05|-|-
sail isolators iso-front-l L@painted-steel|.42 .52 .77 .02 .93 .02 .93 .035 .88 .05 .88 .11 .91 .125 .91 .14 .79 .14 .79 .125 .82 .11 .82 .05 .77 .035|.4 .52 .77 .02 .93 .02 .93 .05 .89 .07 .89 .14 .81 .14 .81 .07 .77 .05|-|-
sail isolators iso-bar-rear L@painted-steel|-|-|-.5 .5 -.93 .02 -.77 .02 -.79 .14 -.91 .14|-.5 .5 -.95 .02 -.75 .02 -.75 .14 -.95 .14
sail isolators iso-bar-front L@painted-steel|-|-|-.5 .5 .77 .02 .93 .02 .91 .14 .79 .14|-.5 .5 .75 .02 .95 .02 .95 .14 .75 .14
sail unit rail-r H@galvanised-steel|-.5 -.44 -1 .16 -.98 .14 .98 .14 1 .16 1 .28 -1 .28|-.5 -.44 -1 .17 -.97 .14 .97 .14 1 .17 1 .28 -1 .28|-|-
sail unit rail-l H@galvanised-steel|.44 .5 -1 .16 -.98 .14 .98 .14 1 .16 1 .28 -1 .28|.44 .5 -1 .17 -.97 .14 .97 .14 1 .17 1 .28 -1 .28|-|-
slab unit base-frame H@galvanised-steel|-|-|0 .14 0 -.46 .04 -.5 1.96 -.5 2 -.46 2 .46 1.96 .5 .04 .5 0 .46|0 .14 0 -.5 2 -.5 2 .5 0 .5
facet unit lift-rear-r O@galvanised-steel|-.505 -.5 .225 .06 .225 .08 .24 .095 .26 .095 .275 .08 .275 .06 .26 .045 .24 .045|-.52 -.5 .22 .058 .22 .082 .238 .1 .262 .1 .28 .082 .28 .058 .262 .04 .238 .04|-|-
facet unit lift-front-r O@galvanised-steel|-.505 -.5 1.725 .06 1.725 .08 1.74 .095 1.76 .095 1.775 .08 1.775 .06 1.76 .045 1.74 .045|-.52 -.5 1.72 .058 1.72 .082 1.738 .1 1.762 .1 1.78 .082 1.78 .058 1.762 .04 1.738 .04|-|-
facet unit lift-rear-l O@galvanised-steel|.5 .505 .225 .06 .225 .08 .24 .095 .26 .095 .275 .08 .275 .06 .26 .045 .24 .045|.5 .52 .22 .058 .22 .082 .238 .1 .262 .1 .28 .082 .28 .058 .262 .04 .238 .04|-|-
facet unit lift-front-l O@galvanised-steel|.5 .505 1.725 .06 1.725 .08 1.74 .095 1.76 .095 1.775 .08 1.775 .06 1.76 .045 1.74 .045|.5 .52 1.72 .058 1.72 .082 1.738 .1 1.762 .1 1.78 .082 1.78 .058 1.762 .04 1.738 .04|-|-
cross unit cross-rail-rear D@galvanised-steel|0 .06 0 -.44 .14 -.44 .14 .44 0 .44|0 .06 0 -.44 .14 -.44 .14 .44 0 .44|-|-
cross unit cross-rail-front D@galvanised-steel|1.94 2 0 -.44 .14 -.44 .14 .44 0 .44|1.94 2 0 -.44 .14 -.44 .14 .44 0 .44|-|-
sail unit rear-casing L|-.5 .5 -1 .3 -.98 .28 .4 .28 .4 .94 -.98 .94 -1 .92|-.5 .5 -1 .31 -.97 .28 .4 .28 .4 .94 -.97 .94 -1 .91|-.5 .5 -1 .32 -.96 .28 .4 .28 .4 .82 1 .82 1 .94 -.96 .94 -1 .9|-.5 .5 -1 .28 .4 .28 .4 .94 -1 .94
slab unit bay-floor O@galvanised-steel|.14 .17 1.4 -.5 2 -.5 2 .5 1.4 .5|.14 .2 1.4 -.5 2 -.5 2 .5 1.4 .5|-|-
slab unit bay-roof L|.77 .8 1.4 -.5 2 -.5 2 .5 1.4 .5|.74 .8 1.4 -.5 2 -.5 2 .5 1.4 .5|-|-
slab unit bay-wall-r H|.17 .77 1.4 -.5 2 -.5 2 -.44 1.96 -.44 1.96 -.47 1.4 -.47|.2 .74 1.4 -.5 2 -.5 2 -.42 1.94 -.42 1.94 -.44 1.4 -.44|-|-
slab unit bay-wall-l H|.17 .77 1.4 .47 1.96 .47 1.96 .44 2 .44 2 .5 1.4 .5|.2 .74 1.4 .44 1.94 .44 1.94 .42 2 .42 2 .5 1.4 .5|-|-
cross unit bay-shell H|-|-|1.4 2 .14 -.5 .68 -.5 .68 -.4 .26 -.4 .26 .4 .68 .4 .68 .5 .14 .5|1.4 2 .14 -.5 .8 -.5 .8 .5 .14 .5 .14 .375 .675 .375 .675 -.375 .14 -.375
cross unit bay-well C|1.4 1.42 .17 -.47 .77 -.47 .77 .47 .17 .47|1.4 1.44 .2 -.44 .74 -.44 .74 .44 .2 .44|1.4 1.48 .26 -.4 .68 -.4 .68 .4 .26 .4|1.4 1.5 .14 -.375 .675 -.375 .675 .375 .14 .375
slab unit comp-feet-1 D@painted-steel|.17 .2 1.6 -.42 1.84 -.42 1.84 -.18 1.6 -.18|-|-|-
slab unit comp-feet-2 D@painted-steel|.17 .2 1.6 -.14 1.84 -.14 1.84 .1 1.6 .1|-|-|-
slab unit compressor-1 H@painted-steel|.2 .64 1.6 -.35 1.6 -.25 1.67 -.18 1.77 -.18 1.84 -.25 1.84 -.35 1.77 -.42 1.67 -.42|.2 .66 1.6 -.35 1.6 -.25 1.67 -.18 1.77 -.18 1.84 -.25 1.84 -.35 1.77 -.42 1.67 -.42|.26 .68 1.6 -.32 1.6 -.22 1.67 -.15 1.77 -.15 1.84 -.22 1.84 -.32 1.77 -.39 1.67 -.39|.14 .6 1.61 -.286 1.61 -.194 1.674 -.13 1.766 -.13 1.83 -.194 1.83 -.286 1.766 -.35 1.674 -.35
slab unit compressor-2 H@painted-steel|.2 .64 1.6 -.07 1.6 .03 1.67 .1 1.77 .1 1.84 .03 1.84 -.07 1.77 -.14 1.67 -.14|.2 .66 1.6 -.07 1.6 .03 1.67 .1 1.77 .1 1.84 .03 1.84 -.07 1.77 -.14 1.67 -.14|.26 .68 1.6 -.06 1.6 .04 1.67 .11 1.77 .11 1.84 .04 1.84 -.06 1.77 -.13 1.67 -.13|.14 .6 1.61 -.036 1.61 .056 1.674 .12 1.766 .12 1.83 .056 1.83 -.036 1.766 -.1 1.674 -.1
slab unit comp-crown-1 D@painted-steel|.64 .74 1.64 -.333 1.64 -.267 1.687 -.22 1.753 -.22 1.8 -.267 1.8 -.333 1.753 -.38 1.687 -.38|.66 .74 1.64 -.333 1.64 -.267 1.687 -.22 1.753 -.22 1.8 -.267 1.8 -.333 1.753 -.38 1.687 -.38|-|-
slab unit comp-crown-2 D@painted-steel|.64 .74 1.64 -.053 1.64 .013 1.687 .06 1.753 .06 1.8 .013 1.8 -.053 1.753 -.1 1.687 -.1|.66 .74 1.64 -.053 1.64 .013 1.687 .06 1.753 .06 1.8 .013 1.8 -.053 1.753 -.1 1.687 -.1|-|-
cross unit terminal-box-1 C@painted-steel|1.83 1.9 .41 -.35 .51 -.35 .51 -.25 .41 -.25|-|-|-
cross unit terminal-box-2 C@painted-steel|1.83 1.9 .41 -.07 .51 -.07 .51 .03 .41 .03|-|-|-
cross unit suction-header C@copper-oxidised|1.84 1.87 .6 -.3 .635 -.3 .635 -.02 .6 -.02|1.84 1.89 .57 -.3 .63 -.3 .63 -.02 .57 -.02|1.84 1.9 .5 -.39 .56 -.39 .56 .11 .5 .11|1.83 1.93 .4 -.35 .475 -.35 .475 .12 .4 .12
slab unit hx-bracket O@galvanised-steel|.17 .2 1.62 .14 1.81 .14 1.81 .42 1.62 .42|-|-|-
slab unit evaporator D@elastomer-foam|.2 .76 1.62 .16 1.64 .14 1.79 .14 1.81 .16 1.81 .4 1.79 .42 1.64 .42 1.62 .4|.2 .76 1.62 .17 1.65 .14 1.78 .14 1.81 .17 1.81 .39 1.78 .42 1.65 .42 1.62 .39|.26 .66 1.6 .16 1.82 .16 1.82 .4 1.6 .4|.14 .66 1.62 .17 1.82 .17 1.82 .36 1.62 .36
cross unit coil-r H@aluminium-fins|.08 1.92 .8 -.19 .82 -.2176 1.52 -.4824 1.54 -.47 1.54 -.385 .8 -.105|.08 1.92 .8 -.18 .83 -.2214 1.51 -.4786 1.54 -.46 1.54 -.375 .8 -.095|.1 1.9 .8 -.21 1.54 -.49 1.54 -.36 .8 -.08|-
cross unit coil-l H@aluminium-fins|.08 1.92 .8 .105 1.54 .385 1.54 .47 1.52 .4824 .82 .2176 .8 .19|.08 1.92 .8 .095 1.54 .375 1.54 .46 1.51 .4786 .83 .2214 .8 .18|.1 1.9 .8 .08 1.54 .36 1.54 .49 .8 .21|-
cross unit coil-prism H@aluminium-fins|-|-|-|0 2 .8 -.21 1.455 -.49 1.455 .49 .8 .21
cross unit guard-wire-r-1 O@coated-wire|.08 1.92 .916 -.254 .935 -.261 .933 -.267 .914 -.26|-|-|-
cross unit guard-wire-r-2 O@coated-wire|.08 1.92 1.161 -.347 1.179 -.354 1.177 -.359 1.159 -.352|.08 1.92 1.156 -.345 1.184 -.355 1.18 -.367 1.152 -.356|-|-
cross unit guard-wire-r-3 O@coated-wire|.08 1.92 1.405 -.439 1.424 -.446 1.422 -.452 1.403 -.445|-|-|-
cross unit guard-wire-l-1 O@coated-wire|.08 1.92 .914 .26 .933 .267 .935 .261 .916 .254|-|-|-
cross unit guard-wire-l-2 O@coated-wire|.08 1.92 1.159 .352 1.177 .359 1.179 .354 1.161 .347|.08 1.92 1.152 .356 1.18 .367 1.184 .355 1.156 .345|-|-
cross unit guard-wire-l-3 O@coated-wire|.08 1.92 1.403 .445 1.422 .452 1.424 .446 1.405 .439|-|-|-
cross unit dented-fins M@aluminium-fins|1.25 1.55 1.059 -.308 1.244 -.378 1.241 -.386 1.056 -.316|1.25 1.55 1.059 -.308 1.244 -.378 1.238 -.393 1.053 -.323|-|-
cross unit end-panel-rear O|.02 .08 .8 -.19 .82 -.2176 1.52 -.4824 1.54 -.47 1.54 .47 1.52 .4824 .82 .2176 .8 .19|.02 .08 .8 -.18 .83 -.2214 1.51 -.4786 1.54 -.46 1.54 .46 1.51 .4786 .83 .2214 .8 .18|0 .1 .8 -.21 1.54 -.49 1.54 .49 .8 .21|-
cross unit end-panel-front O|1.92 1.98 .8 -.19 .82 -.2176 1.52 -.4824 1.54 -.47 1.54 .47 1.52 .4824 .82 .2176 .8 .19|1.92 1.98 .8 -.18 .83 -.2214 1.51 -.4786 1.54 -.46 1.54 .46 1.51 .4786 .83 .2214 .8 .18|1.9 2 .8 -.21 1.54 -.49 1.54 .49 .8 .21|-
slab unit deck-r L|1.54 1.58 0 -.5 2 -.5 2 0 1.87 0 1.87 -.153 1.653 -.37 1.347 -.37 1.13 -.153 1.13 0 .87 0 .87 -.153 .653 -.37 .347 -.37 .13 -.153 .13 0 0 0|1.52 1.58 0 -.5 2 -.5 2 0 1.84 0 1.84 -.141 1.641 -.34 1.359 -.34 1.16 -.141 1.16 0 .84 0 .84 -.141 .641 -.34 .359 -.34 .16 -.141 .16 0 0 0|1.48 1.58 0 -.5 2 -.5 2 0 1.78 0 1.78 -.116 1.616 -.28 1.384 -.28 1.22 -.116 1.22 0 .78 0 .78 -.116 .616 -.28 .384 -.28 .22 -.116 .22 0 0 0|-
slab unit deck-l L|1.54 1.58 0 0 .13 0 .13 .153 .347 .37 .653 .37 .87 .153 .87 0 1.13 0 1.13 .153 1.347 .37 1.653 .37 1.87 .153 1.87 0 2 0 2 .5 0 .5|1.52 1.58 0 0 .16 0 .16 .141 .359 .34 .641 .34 .84 .141 .84 0 1.16 0 1.16 .141 1.359 .34 1.641 .34 1.84 .141 1.84 0 2 0 2 .5 0 .5|1.48 1.58 0 0 .22 0 .22 .116 .384 .28 .616 .28 .78 .116 .78 0 1.22 0 1.22 .116 1.384 .28 1.616 .28 1.78 .116 1.78 0 2 0 2 .5 0 .5|-
slab unit deck L|-|-|-|1.455 1.58 0 -.5 2 -.5 2 .5 0 .5
slab unit cowl-rear-a H|1.58 1.7 .5 -.4 .334 -.4 .1 -.166 .1 .166 .334 .4 .5 .4 .5 .37 .347 .37 .13 .153 .13 -.153 .347 -.37 .5 -.37|1.58 1.7 .5 -.4 .334 -.4 .1 -.166 .1 .166 .334 .4 .5 .4 .5 .34 .359 .34 .16 .141 .16 -.141 .359 -.34 .5 -.34|1.58 1.7 .5 -.4 .334 -.4 .1 -.166 .1 .166 .334 .4 .5 .4 .5 .28 .384 .28 .22 .116 .22 -.116 .384 -.28 .5 -.28|-
slab unit cowl-rear-b O|1.58 1.7 .5 -.4 .666 -.4 .9 -.166 .9 .166 .666 .4 .5 .4 .5 .37 .653 .37 .87 .153 .87 -.153 .653 -.37 .5 -.37|1.58 1.7 .5 -.4 .666 -.4 .9 -.166 .9 .166 .666 .4 .5 .4 .5 .34 .641 .34 .84 .141 .84 -.141 .641 -.34 .5 -.34|1.58 1.7 .5 -.4 .666 -.4 .9 -.166 .9 .166 .666 .4 .5 .4 .5 .28 .616 .28 .78 .116 .78 -.116 .616 -.28 .5 -.28|-
slab unit cowl-front-a H|1.58 1.7 1.5 -.4 1.334 -.4 1.1 -.166 1.1 .166 1.334 .4 1.5 .4 1.5 .37 1.347 .37 1.13 .153 1.13 -.153 1.347 -.37 1.5 -.37|1.58 1.7 1.5 -.4 1.334 -.4 1.1 -.166 1.1 .166 1.334 .4 1.5 .4 1.5 .34 1.359 .34 1.16 .141 1.16 -.141 1.359 -.34 1.5 -.34|1.58 1.7 1.5 -.4 1.334 -.4 1.1 -.166 1.1 .166 1.334 .4 1.5 .4 1.5 .28 1.384 .28 1.22 .116 1.22 -.116 1.384 -.28 1.5 -.28|-
slab unit cowl-front-b O|1.58 1.7 1.5 -.4 1.666 -.4 1.9 -.166 1.9 .166 1.666 .4 1.5 .4 1.5 .37 1.653 .37 1.87 .153 1.87 -.153 1.653 -.37 1.5 -.37|1.58 1.7 1.5 -.4 1.666 -.4 1.9 -.166 1.9 .166 1.666 .4 1.5 .4 1.5 .34 1.641 .34 1.84 .141 1.84 -.141 1.641 -.34 1.5 -.34|1.58 1.7 1.5 -.4 1.666 -.4 1.9 -.166 1.9 .166 1.666 .4 1.5 .4 1.5 .28 1.616 .28 1.78 .116 1.78 -.116 1.616 -.28 1.5 -.28|-
slab unit motor-rear D@painted-steel|1.6 1.69 .41 -.037 .41 .037 .463 .09 .537 .09 .59 .037 .59 -.037 .537 -.09 .463 -.09|1.6 1.67 .41 -.037 .41 .037 .463 .09 .537 .09 .59 .037 .59 -.037 .537 -.09 .463 -.09|-|-
slab unit motor-front D@painted-steel|1.6 1.69 1.41 -.037 1.41 .037 1.463 .09 1.537 .09 1.59 .037 1.59 -.037 1.537 -.09 1.463 -.09|1.6 1.67 1.41 -.037 1.41 .037 1.463 .09 1.537 .09 1.59 .037 1.59 -.037 1.537 -.09 1.463 -.09|-|-
slab unit guard-rear-x O@coated-wire|1.69 1.7 .115 -.006 .885 -.006 .885 .006 .115 .006|1.67 1.7 .13 -.015 .485 -.015 .485 -.37 .515 -.37 .515 -.015 .87 -.015 .87 .015 .515 .015 .515 .37 .485 .37 .485 .015 .13 .015|-|-
slab unit guard-rear-z O@coated-wire|1.69 1.7 .494 -.385 .506 -.385 .506 .385 .494 .385|-|-|-
slab unit guard-front-x O@coated-wire|1.69 1.7 1.115 -.006 1.885 -.006 1.885 .006 1.115 .006|1.67 1.7 1.13 -.015 1.485 -.015 1.485 -.37 1.515 -.37 1.515 -.015 1.87 -.015 1.87 .015 1.515 .015 1.515 .37 1.485 .37 1.485 .015 1.13 .015|-|-
slab unit guard-front-z O@coated-wire|1.69 1.7 1.494 -.385 1.506 -.385 1.506 .385 1.494 .385|-|-|-
cross unit stub-supply O@steel-pipe|-.08 0 .28 .288 .28 .312 .298 .33 .322 .33 .34 .312 .34 .288 .322 .27 .298 .27|-.1 0 .274 .285 .274 .315 .295 .336 .325 .336 .346 .315 .346 .285 .325 .264 .295 .264|-.1 0 .26 .279 .26 .321 .289 .35 .331 .35 .36 .321 .36 .279 .331 .25 .289 .25|-
cross unit stub-return O@steel-pipe|-.08 0 .58 .288 .58 .312 .598 .33 .622 .33 .64 .312 .64 .288 .622 .27 .598 .27|-.1 0 .574 .285 .574 .315 .595 .336 .625 .336 .646 .315 .646 .285 .625 .264 .595 .264|-.1 0 .56 .279 .56 .321 .589 .35 .631 .35 .66 .321 .66 .279 .631 .25 .589 .25|-
cross unit stub-pair O@steel-pipe|-|-|-|-.1 0 .23 .2375 .69 .2375 .69 .3625 .23 .3625
cross unit stub-cap-supply D@pe-cap|-.1 -.08 .274 .285 .274 .315 .295 .336 .325 .336 .346 .315 .346 .285 .325 .264 .295 .264|-|-|-
cross unit stub-cap-return D@pe-cap|-.1 -.08 .574 .285 .574 .315 .595 .336 .625 .336 .646 .315 .646 .285 .625 .264 .595 .264|-|-|-
cross unit cable-stub D@rubber-cable|-.1 0 .444 -.316 .476 -.316 .476 -.284 .444 -.284|-|-|-
facet unit type-plate O@aluminium-fins|-.504 -.5 .7 .56 .86 .56 .86 .66 .7 .66|-|-|-
cross fan-rear hub-rear D@painted-steel|-.03 .02 -.029 -.07 -.07 -.029 -.07 .029 -.029 .07 .029 .07 .07 .029 .07 -.029 .029 -.07|-|-|-
cross fan-rear blade-rear-0 H@painted-steel|-.02 0 .06 -.04 .2 -.09 .35 -.07 .35 .05 .2 .07 .06 .04|-|-|-
cross fan-rear blade-rear-1 H@painted-steel|-.02 0 .057 .045 .147 .162 .175 .311 .061 .348 -.005 .212 -.02 .069|-|-|-
cross fan-rear blade-rear-2 H@painted-steel|-.02 0 -.025 .068 -.109 .19 -.242 .262 -.313 .165 -.203 .061 -.072 .003|-|-|-
cross fan-rear blade-rear-3 H@painted-steel|-.02 0 -.072 -.003 -.215 -.045 -.324 -.149 -.254 -.246 -.121 -.174 -.025 -.068|-|-|-
cross fan-rear blade-rear-4 H@painted-steel|-.02 0 -.02 -.069 -.024 -.218 .042 -.355 .156 -.317 .128 -.169 .057 -.045|-|-|-
cross fan-rear impeller-rear H@painted-steel|-|-.06 0 .069 -.04 .34 -.085 .345 .061 .059 .054 .185 .297 .049 .347 -.033 .073 -.225 .268 -.315 .153 -.08 -.008 -.325 -.131 -.243 -.252 -.017 -.078 .024 -.349 .164 -.309|-.1 0 .073 -.053 .257 -.083 .262 .065 .073 .053 .159 .218 .019 .269 -.028 .086 -.159 .218 -.25 .101 -.09 0 -.257 -.083 -.174 -.207 -.028 -.086 0 -.27 .143 -.229|0 .12 -.166 -.4 -.4 -.166 -.4 .166 -.166 .4 .166 .4 .4 .166 .4 -.166 .166 -.4
cross fan-front hub-front D@painted-steel|-.03 .02 -.029 -.07 -.07 -.029 -.07 .029 -.029 .07 .029 .07 .07 .029 .07 -.029 .029 -.07|-|-|-
cross fan-front blade-front-0 H@painted-steel|-.02 0 .06 -.04 .2 -.09 .35 -.07 .35 .05 .2 .07 .06 .04|-|-|-
cross fan-front blade-front-1 H@painted-steel|-.02 0 .057 .045 .147 .162 .175 .311 .061 .348 -.005 .212 -.02 .069|-|-|-
cross fan-front blade-front-2 H@painted-steel|-.02 0 -.025 .068 -.109 .19 -.242 .262 -.313 .165 -.203 .061 -.072 .003|-|-|-
cross fan-front blade-front-3 H@painted-steel|-.02 0 -.072 -.003 -.215 -.045 -.324 -.149 -.254 -.246 -.121 -.174 -.025 -.068|-|-|-
cross fan-front blade-front-4 H@painted-steel|-.02 0 -.02 -.069 -.024 -.218 .042 -.355 .156 -.317 .128 -.169 .057 -.045|-|-|-
cross fan-front impeller-front H@painted-steel|-|-.06 0 .069 -.04 .34 -.085 .345 .061 .059 .054 .185 .297 .049 .347 -.033 .073 -.225 .268 -.315 .153 -.08 -.008 -.325 -.131 -.243 -.252 -.017 -.078 .024 -.349 .164 -.309|-.1 0 .073 -.053 .257 -.083 .262 .065 .073 .053 .159 .218 .019 .269 -.028 .086 -.159 .218 -.25 .101 -.09 0 -.257 -.083 -.174 -.207 -.028 -.086 0 -.27 .143 -.229|0 .12 -.166 -.4 -.4 -.166 -.4 .166 -.166 .4 .166 .4 .4 .166 .4 -.166 .166 -.4
slab service-panel service-panel O|0 .025 0 -.44 .02 -.46 .6 -.46 .62 -.44 .62 .44 .6 .46 .02 .46 0 .44|0 .03 0 -.43 .03 -.46 .59 -.46 .62 -.43 .62 .43 .59 .46 .03 .46 0 .43|0 .05 0 -.42 .04 -.46 .58 -.46 .62 -.42 .62 .42 .58 .46 .04 .46 0 .42|0 .075 0 -.46 .62 -.46 .62 .46 0 .46
""")
s.finish(
    ["A used air-cooled chiller stands on two bearers: the service bay without its panel glows as a cyan window behind two octagonal compressor shells, a V of fin coils carries a holed deck with two two-tone cowl rings, and the removed panel lies as a holo sheet on the floor between the bearers.",
     "Ein gebrauchter luftgekühlter Kaltwassersatz steht auf zwei Lagerhölzern: Das Servicefach ohne sein Blech leuchtet als zyanblaues Fenster hinter zwei achteckigen Verdichtermänteln, ein V aus Lamellenregistern trägt ein gelochtes Deck mit zwei zweifarbigen Düsenringen, und das abgenommene Blech liegt als Holo-Platte am Boden zwischen den Lagerhölzern.",
     "Three storeys on a 2.0 by 1.0 m base: rails of 140 mm, a lower casing of 660 mm with the bay of 600 mm at the service end, a V of 740 mm that widens from 420 to 980 mm, a deck of 40 mm and cowls of 800 mm diameter and 120 mm height; bearers 140 by 140 by 1200 mm.",
     "Drei Geschosse auf einer Grundfläche von 2,0 mal 1,0 m: Holme von 140 mm, ein unteres Gehäuse von 660 mm mit dem 600 mm tiefen Fach am Serviceende, ein V von 740 mm, das sich von 420 auf 980 mm weitet, ein Deck von 40 mm und Düsen von 800 mm Durchmesser und 120 mm Höhe; Lagerhölzer 140 mal 140 mal 1200 mm."],
    [["Every round part is an octagon: compressor shells with a deep crown on feet, motors, stubs with caps, cowls as two half rings in hull and holo, lifting holes as holo nodes; the bay is floor, roof and two walls with posts around the cyan well, the copper suction header is a cyan bar between the shells and both terminal boxes are cyan nodes; each coil carries three holo guard wires, the dented fin patch is the one magenta plate; five swept blades and a hub turn on each shaft under a cross of two guard wires.",
      "Jedes runde Teil ist ein Achteck: Verdichtermäntel mit tiefer Krone auf Füssen, Motoren, Stutzen mit Kappen, Düsen als zwei Halbringe in Rumpf und Holo, Hebelöcher als Holo-Knoten; das Fach besteht aus Boden, Decke und zwei Wänden mit Pfosten um den zyanblauen Grund, der kupferne Saugsammler ist ein zyanblauer Balken zwischen den Mänteln und beide Klemmenkästen sind zyanblaue Knoten; jedes Register trägt drei Holo-Schutzdrähte, das eingedrückte Lamellenfeld ist die eine magentafarbene Platte; fünf gepfeilte Schaufeln und eine Nabe drehen auf jeder Welle unter einem Kreuz aus zwei Schutzdrähten.",
      "Fins, four of seven guard wires per coil, guard hoops and four of eight spokes, spring coils, isolator studs, the holes of the lifting eyes.",
      "Lamellen, vier von sieben Schutzdrähten je Register, Gitterringe und vier von acht Speichen, Federwindungen, Bolzen der Schwingungsdämpfer, die Öffnungen der Hebelöcher."],
     ["Walls and deck 60 mm, one guard wire of 30 mm per coil, the guard as one cross of 30 mm, caps merged into stubs of 72 mm, each impeller one five-pointed star of 60 mm; the dent stands 16 mm proud.",
      "Wände und Deck 60 mm, ein Schutzdraht von 30 mm je Register, das Gitter als ein Kreuz von 30 mm, Kappen mit den Stutzen zu 72 mm verschmolzen, jedes Laufrad ein fünfzackiger Stern von 60 mm; die Delle steht 16 mm vor.",
      "Compressor feet, terminal boxes, evaporator bracket, cable stub, type plate, two guard wires per coil.",
      "Verdichterfüsse, Klemmenkästen, Verdampferkonsole, Kabelstumpf, Typenschild, zwei Schutzdrähte je Register."],
     ["The rear casing and the bay roof are one angled block, floor and walls of the bay one shell of 100 to 120 mm; plain octagonal compressors under a cyan header band of 60 mm, the base one chamfered block, cowl rings 120 mm thick around openings of 560 mm, stubs 100 mm, one isolator bar per end, the panel 50 mm.",
      "Das hintere Gehäuse und die Fachdecke sind ein Winkelblock, Boden und Wände des Fachs eine Schale von 100 bis 120 mm; schlichte achteckige Verdichter unter einem zyanblauen Sammlerband von 60 mm, der Sockel ein gefaster Block, Düsenringe 120 mm stark um Öffnungen von 560 mm, Stutzen 100 mm, ein Dämpferbalken je Ende, das Blech 50 mm.",
      "Lifting nodes, separate rails and cross rails, compressor crowns, guard wires and guard crosses, motors, the dent.",
      "Hebeknoten, einzelne Holme und Querholme, Verdichterkronen, Schutzdrähte und Gitterkreuze, Motoren, die Delle."],
     ["Eighteen plates: base, rear block, bay hood of 125 mm around the cyan well with two compressors under a cyan header band of 75 mm and the evaporator, one coil prism, a closed deck of 125 mm, each fan one octagonal drum on its shaft, one stub block, two isolator bars, two bearers and the panel of 75 mm.",
      "Achtzehn Platten: Sockel, hinterer Block, Fachhaube von 125 mm um den zyanblauen Grund mit zwei Verdichtern unter einem zyanblauen Sammlerband von 75 mm und dem Verdampfer, ein Registerprisma, ein geschlossenes Deck von 125 mm, jeder Ventilator eine achteckige Trommel auf seiner Welle, ein Stutzenblock, zwei Dämpferbalken, zwei Lagerhölzer und das Blech von 75 mm.",
      "The hollow V with its end panels, fan openings and blades, bay floor, separate rails and stubs.",
      "Das hohle V mit seinen Stirnblechen, Ventilatoröffnungen und Schaufeln, Fachboden, einzelne Holme und Stutzen."]])
fine_lines(s, {100: 0.14, 200: 0.1, 500: 0.05}, {50: 0.13, 100: 0.11, 200: 0.09, 500: 0.08})
paint_order(s)
