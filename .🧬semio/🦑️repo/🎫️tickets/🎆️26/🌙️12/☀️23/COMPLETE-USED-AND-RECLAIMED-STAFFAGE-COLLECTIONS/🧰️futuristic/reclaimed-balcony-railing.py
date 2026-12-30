"""⚜️ A wrought-iron balcony railing leans on its timber A-rest: a frieze of twenty true rings over balusters and faceted back-to-back scrolls, a row of cyan collars where the backs meet and cyan flame-cut lugs at the four corners.

See ../styles-brief.md and ../style-notes-futuristic.md.
"""
import sys
from pathlib import Path
K = next(p for p in Path(__file__).resolve().parents if (p / "slot.py").is_file())
sys.path.insert(0, str(K.parents[2] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️futuristic"))
from plant_studio import Plant
from fine_lines import fine_lines
from paint_order import paint_order

s = Plant("reclaimed-balcony-railing", "wrought-iron-painted", "wrought-iron-cut", "🧱️components")
s.cut("""
cross rest a-frame-a L@softwood-rest|.36 .44 .1 -.22 1.135 -.008 1.135 .008 .1 .22 .1 .159 .846 0 .1 -.159|.36 .44 .1 -.22 1.135 -.008 1.135 .008 .1 .22 .1 .159 .846 0 .1 -.159|.36 .44 .1 -.22 1.135 -.008 1.135 .008 .1 .22 .1 .159 .846 0 .1 -.159|.34 .46 .1 -.22 1.135 -.02 1.135 .02 .1 .22 .1 .095 .62 0 .1 -.095
cross rest a-frame-b L@softwood-rest|1.96 2.04 .1 -.22 1.135 -.008 1.135 .008 .1 .22 .1 .159 .846 0 .1 -.159|1.96 2.04 .1 -.22 1.135 -.008 1.135 .008 .1 .22 .1 .159 .846 0 .1 -.159|1.96 2.04 .1 -.22 1.135 -.008 1.135 .008 .1 .22 .1 .159 .846 0 .1 -.159|1.94 2.06 .1 -.22 1.135 -.02 1.135 .02 .1 .22 .1 .095 .62 0 .1 -.095
cross rest tie-a H@softwood-rest|.336 .36 .44 -.15 .56 -.123 .56 .123 .44 .15|-|-|-
cross rest tie-b H@softwood-rest|2.04 2.064 .44 -.15 .56 -.123 .56 .123 .44 .15|-|-|-
cross rest back-rail-upper H@softwood-rest|.3 2.1 .88 .055 .98 .033 .986 .058 .886 .08|.3 2.1 .88 .055 .98 .033 .986 .058 .886 .08|.3 2.1 .86 .06 .98 .033 .992 .08 .872 .107|-
cross rest back-rail-lower H@softwood-rest|.3 2.1 .1 .22 .2 .198 .206 .223 .106 .245|.3 2.1 .1 .22 .2 .198 .206 .223 .106 .245|-|-
facet bearer-a bearer-a D@softwood-bearer|-.45 .45 -.05 0 .05 0 .05 .08 .03 .1 -.03 .1 -.05 .08|-.45 .45 -.05 0 .05 0 .05 .08 .03 .1 -.03 .1 -.05 .08|-.45 .45 -.05 0 .05 0 .05 .06 .01 .1 -.01 .1 -.05 .06|-.45 .45 -.0625 0 .0625 0 .0625 .1 -.0625 .1
facet bearer-b bearer-b D@softwood-bearer|-.45 .45 -.05 0 .05 0 .05 .08 .03 .1 -.03 .1 -.05 .08|-.45 .45 -.05 0 .05 0 .05 .08 .03 .1 -.03 .1 -.05 .08|-.45 .45 -.05 0 .05 0 .05 .06 .01 .1 -.01 .1 -.05 .06|-.45 .45 -.0625 0 .0625 0 .0625 .1 -.0625 .1
facet panel bottom-rail D|-.02 .02 .016 0 2.384 0 2.384 .0125 .016 .0125|-.02 .02 .03 0 2.37 0 2.37 .025 .03 .025|-.025 .025 0 0 2.4 0 2.4 .05 0 .05|-.0375 .0375 0 0 2.4 0 2.4 .075 0 .075
facet infill stile-l D|-.01 .01 .03 .0125 .05 .0125 .05 .9675 .03 .9675|-.0125 .0125 .025 .025 .05 .025 .05 .955 .025 .955|-.025 .025 .01 .05 .06 .05 .06 .93 .01 .93|-
facet infill stile-r D|-.01 .01 2.35 .0125 2.37 .0125 2.37 .9675 2.35 .9675|-.0125 .0125 2.35 .025 2.375 .025 2.375 .955 2.35 .955|-.025 .025 2.34 .05 2.39 .05 2.39 .93 2.34 .93|-
facet infill baluster-1 L|-.008 .008 .267 .0125 .281 .0125 .281 .847 .267 .847|-.0125 .0125 .2615 .025 .2865 .025 .2865 .8375 .2615 .8375|-|-
facet infill baluster-2 L|-.008 .008 .498 .0125 .512 .0125 .512 .847 .498 .847|-.0125 .0125 .4925 .025 .5175 .025 .5175 .8375 .4925 .8375|-.025 .025 .48 .05 .53 .05 .53 .93 .48 .93|-
facet infill baluster-3 L|-.008 .008 .729 .0125 .743 .0125 .743 .847 .729 .847|-.0125 .0125 .7235 .025 .7485 .025 .7485 .8375 .7235 .8375|-|-
facet infill baluster-4 L|-.008 .008 .96 .0125 .974 .0125 .974 .847 .96 .847|-.0125 .0125 .9545 .025 .9795 .025 .9795 .8375 .9545 .8375|-.025 .025 .942 .05 .992 .05 .992 .93 .942 .93|-
facet infill baluster-5 L|-.008 .008 1.191 .0125 1.205 .0125 1.205 .847 1.191 .847|-.0125 .0125 1.1855 .025 1.2105 .025 1.2105 .8375 1.1855 .8375|-|-
facet infill baluster-6 L|-.008 .008 1.422 .0125 1.436 .0125 1.436 .847 1.422 .847|-.0125 .0125 1.4165 .025 1.4415 .025 1.4415 .8375 1.4165 .8375|-.025 .025 1.404 .05 1.454 .05 1.454 .93 1.404 .93|-
facet infill baluster-7 L|-.008 .008 1.653 .0125 1.667 .0125 1.667 .847 1.653 .847|-.0125 .0125 1.6475 .025 1.6725 .025 1.6725 .8375 1.6475 .8375|-|-
facet infill baluster-8 L|-.008 .008 1.884 .0125 1.898 .0125 1.898 .847 1.884 .847|-.0125 .0125 1.8785 .025 1.9035 .025 1.9035 .8375 1.8785 .8375|-.025 .025 1.866 .05 1.916 .05 1.916 .93 1.866 .93|-
facet infill baluster-9 L|-.008 .008 2.115 .0125 2.129 .0125 2.129 .847 2.115 .847|-.0125 .0125 2.1095 .025 2.1345 .025 2.1345 .8375 2.1095 .8375|-|-
facet infill scroll-01 H|-.006 .006 .047 .725 .061 .725 .159 .51 .257 .725 .271 .725 .178 .52 .178 .34 .271 .135 .257 .135 .159 .35 .061 .135 .047 .135 .14 .34 .14 .52|-.01 .01 .051 .725 .076 .725 .159 .54 .242 .725 .267 .725 .189 .53 .189 .33 .267 .135 .242 .135 .159 .32 .076 .135 .051 .135 .129 .33 .129 .53|-|-
facet infill collar-01 C|-.014 .014 .137 .41 .181 .41 .181 .45 .137 .45|-.02 .02 .129 .4 .189 .4 .189 .46 .129 .46|-|-
facet infill scroll-02 H|-.006 .006 .278 .725 .292 .725 .39 .51 .488 .725 .502 .725 .409 .52 .409 .34 .502 .135 .488 .135 .39 .35 .292 .135 .278 .135 .371 .34 .371 .52|-.01 .01 .282 .725 .307 .725 .39 .54 .473 .725 .498 .725 .42 .53 .42 .33 .498 .135 .473 .135 .39 .32 .307 .135 .282 .135 .36 .33 .36 .53|-|-
facet infill collar-02 C|-.014 .014 .368 .41 .412 .41 .412 .45 .368 .45|-.02 .02 .36 .4 .42 .4 .42 .46 .36 .46|-|-
facet infill scroll-03 H|-.006 .006 .509 .725 .523 .725 .621 .51 .719 .725 .733 .725 .64 .52 .64 .34 .733 .135 .719 .135 .621 .35 .523 .135 .509 .135 .602 .34 .602 .52|-.01 .01 .513 .725 .538 .725 .621 .54 .704 .725 .729 .725 .651 .53 .651 .33 .729 .135 .704 .135 .621 .32 .538 .135 .513 .135 .591 .33 .591 .53|-|-
facet infill collar-03 C|-.014 .014 .599 .41 .643 .41 .643 .45 .599 .45|-.02 .02 .591 .4 .651 .4 .651 .46 .591 .46|-|-
facet infill scroll-04 H|-.006 .006 .74 .725 .754 .725 .852 .51 .95 .725 .964 .725 .871 .52 .871 .34 .964 .135 .95 .135 .852 .35 .754 .135 .74 .135 .833 .34 .833 .52|-.01 .01 .744 .725 .769 .725 .852 .54 .935 .725 .96 .725 .882 .53 .882 .33 .96 .135 .935 .135 .852 .32 .769 .135 .744 .135 .822 .33 .822 .53|-|-
facet infill collar-04 C|-.014 .014 .83 .41 .874 .41 .874 .45 .83 .45|-.02 .02 .822 .4 .882 .4 .882 .46 .822 .46|-|-
facet infill scroll-05 H|-.006 .006 .971 .725 .985 .725 1.083 .51 1.181 .725 1.195 .725 1.102 .52 1.102 .34 1.195 .135 1.181 .135 1.083 .35 .985 .135 .971 .135 1.064 .34 1.064 .52|-.01 .01 .975 .725 1 .725 1.083 .54 1.166 .725 1.191 .725 1.113 .53 1.113 .33 1.191 .135 1.166 .135 1.083 .32 1 .135 .975 .135 1.053 .33 1.053 .53|-|-
facet infill collar-05 C|-.014 .014 1.061 .41 1.105 .41 1.105 .45 1.061 .45|-.02 .02 1.053 .4 1.113 .4 1.113 .46 1.053 .46|-|-
facet infill scroll-06 H|-.006 .006 1.202 .725 1.216 .725 1.314 .51 1.412 .725 1.426 .725 1.333 .52 1.333 .34 1.426 .135 1.412 .135 1.314 .35 1.216 .135 1.202 .135 1.295 .34 1.295 .52|-.01 .01 1.206 .725 1.231 .725 1.314 .54 1.397 .725 1.422 .725 1.344 .53 1.344 .33 1.422 .135 1.397 .135 1.314 .32 1.231 .135 1.206 .135 1.284 .33 1.284 .53|-|-
facet infill collar-06 C|-.014 .014 1.292 .41 1.336 .41 1.336 .45 1.292 .45|-.02 .02 1.284 .4 1.344 .4 1.344 .46 1.284 .46|-|-
facet infill scroll-07 H|-.006 .006 1.433 .725 1.447 .725 1.545 .51 1.643 .725 1.657 .725 1.564 .52 1.564 .34 1.657 .135 1.643 .135 1.545 .35 1.447 .135 1.433 .135 1.526 .34 1.526 .52|-.01 .01 1.437 .725 1.462 .725 1.545 .54 1.628 .725 1.653 .725 1.575 .53 1.575 .33 1.653 .135 1.628 .135 1.545 .32 1.462 .135 1.437 .135 1.515 .33 1.515 .53|-|-
facet infill collar-07 C|-.014 .014 1.523 .41 1.567 .41 1.567 .45 1.523 .45|-.02 .02 1.515 .4 1.575 .4 1.575 .46 1.515 .46|-|-
facet infill scroll-08 H|-.006 .006 1.664 .725 1.678 .725 1.776 .51 1.874 .725 1.888 .725 1.795 .52 1.795 .34 1.888 .135 1.874 .135 1.776 .35 1.678 .135 1.664 .135 1.757 .34 1.757 .52|-.01 .01 1.668 .725 1.693 .725 1.776 .54 1.859 .725 1.884 .725 1.806 .53 1.806 .33 1.884 .135 1.859 .135 1.776 .32 1.693 .135 1.668 .135 1.746 .33 1.746 .53|-|-
facet infill collar-08 C|-.014 .014 1.754 .41 1.798 .41 1.798 .45 1.754 .45|-.02 .02 1.746 .4 1.806 .4 1.806 .46 1.746 .46|-|-
facet infill scroll-09 H|-.006 .006 1.895 .725 1.909 .725 2.007 .51 2.105 .725 2.119 .725 2.026 .52 2.026 .34 2.119 .135 2.105 .135 2.007 .35 1.909 .135 1.895 .135 1.988 .34 1.988 .52|-.01 .01 1.899 .725 1.924 .725 2.007 .54 2.09 .725 2.115 .725 2.037 .53 2.037 .33 2.115 .135 2.09 .135 2.007 .32 1.924 .135 1.899 .135 1.977 .33 1.977 .53|-|-
facet infill collar-09 C|-.014 .014 1.985 .41 2.029 .41 2.029 .45 1.985 .45|-.02 .02 1.977 .4 2.037 .4 2.037 .46 1.977 .46|-|-
facet infill scroll-10 H|-.006 .006 2.126 .725 2.14 .725 2.238 .51 2.336 .725 2.35 .725 2.257 .52 2.257 .34 2.35 .135 2.336 .135 2.238 .35 2.14 .135 2.126 .135 2.219 .34 2.219 .52|-.01 .01 2.13 .725 2.155 .725 2.238 .54 2.321 .725 2.346 .725 2.268 .53 2.268 .33 2.346 .135 2.321 .135 2.238 .32 2.155 .135 2.13 .135 2.208 .33 2.208 .53|-|-
facet infill collar-10 C|-.014 .014 2.216 .41 2.26 .41 2.26 .45 2.216 .45|-.02 .02 2.208 .4 2.268 .4 2.268 .46 2.208 .46|-|-
facet infill wide-scroll-1 H|-|-|-.02 .02 .06 .74 .12 .74 .27 .56 .42 .74 .48 .74 .33 .55 .33 .33 .48 .14 .42 .14 .27 .32 .12 .14 .06 .14 .21 .33 .21 .55|-
facet infill wide-collar-1 C|-|-|-.035 .035 .21 .41 .33 .41 .33 .47 .21 .47|-
facet infill wide-scroll-2 H|-|-|-.02 .02 .526 .74 .586 .74 .736 .56 .886 .74 .946 .74 .796 .55 .796 .33 .946 .14 .886 .14 .736 .32 .586 .14 .526 .14 .676 .33 .676 .55|-
facet infill wide-collar-2 C|-|-|-.035 .035 .676 .41 .796 .41 .796 .47 .676 .47|-
facet infill wide-scroll-3 H|-|-|-.02 .02 .988 .74 1.048 .74 1.198 .56 1.348 .74 1.408 .74 1.258 .55 1.258 .33 1.408 .14 1.348 .14 1.198 .32 1.048 .14 .988 .14 1.138 .33 1.138 .55|-
facet infill wide-collar-3 C|-|-|-.035 .035 1.138 .41 1.258 .41 1.258 .47 1.138 .47|-
facet infill wide-scroll-4 H|-|-|-.02 .02 1.45 .74 1.51 .74 1.66 .56 1.81 .74 1.87 .74 1.72 .55 1.72 .33 1.87 .14 1.81 .14 1.66 .32 1.51 .14 1.45 .14 1.6 .33 1.6 .55|-
facet infill wide-collar-4 C|-|-|-.035 .035 1.6 .41 1.72 .41 1.72 .47 1.6 .47|-
facet infill wide-scroll-5 H|-|-|-.02 .02 1.92 .74 1.98 .74 2.13 .56 2.28 .74 2.34 .74 2.19 .55 2.19 .33 2.34 .14 2.28 .14 2.13 .32 1.98 .14 1.92 .14 2.07 .33 2.07 .55|-
facet infill wide-collar-5 C|-|-|-.035 .035 2.07 .41 2.19 .41 2.19 .47 2.07 .47|-
facet infill panel-comb H|-|-|-|-.0375 .0375 0 .075 0 1 2.4 1 2.4 .075 2.275 .075 2.275 .8 1.831 .8 1.831 .075 1.706 .075 1.706 .8 1.2625 .8 1.2625 .075 1.1375 .075 1.1375 .8 .694 .8 .694 .075 .569 .075 .569 .8 .125 .8 .125 .075
facet infill collar-belt C|-|-|-|-.05 .05 0 .39 2.4 .39 2.4 .465 0 .465
facet frieze frieze-rail H|-.02 .02 .05 .847 2.35 .847 2.35 .8595 .05 .8595|-.02 .02 .05 .8375 2.35 .8375 2.35 .8625 .05 .8625|-|-
facet frieze bead-chain L|-|-.0125 .0125 .0495 .925 .107 .955 .1645 .925 .222 .955 .2795 .925 .337 .955 .3945 .925 .452 .955 .5095 .925 .567 .955 .6245 .925 .682 .955 .7395 .925 .797 .955 .8545 .925 .912 .955 .9695 .925 1.027 .955 1.0845 .925 1.142 .955 1.1995 .925 1.257 .955 1.3145 .925 1.372 .955 1.4295 .925 1.487 .955 1.5445 .925 1.602 .955 1.6595 .925 1.717 .955 1.7745 .925 1.832 .955 1.8895 .925 1.947 .955 2.0045 .925 2.062 .955 2.1195 .925 2.177 .955 2.2345 .925 2.292 .955 2.3495 .925 2.3495 .893 2.292 .8625 2.2345 .893 2.177 .8625 2.1195 .893 2.062 .8625 2.0045 .893 1.947 .8625 1.8895 .893 1.832 .8625 1.7745 .893 1.717 .8625 1.6595 .893 1.602 .8625 1.5445 .893 1.487 .8625 1.4295 .893 1.372 .8625 1.3145 .893 1.257 .8625 1.1995 .893 1.142 .8625 1.0845 .893 1.027 .8625 .9695 .893 .912 .8625 .8545 .893 .797 .8625 .7395 .893 .682 .8625 .6245 .893 .567 .8625 .5095 .893 .452 .8625 .3945 .893 .337 .8625 .2795 .893 .222 .8625 .1645 .893 .107 .8625 .0495 .893|-|-
facet frieze pendants H|-|-|-.02 .02 .05 .95 2.35 .95 2.35 .93 2.235 .85 2.12 .93 2.005 .85 1.89 .93 1.775 .85 1.66 .93 1.545 .85 1.43 .93 1.315 .85 1.2 .93 1.085 .85 .97 .93 .855 .85 .74 .93 .625 .85 .51 .93 .395 .85 .28 .93 .165 .85 .05 .93|-
facet frieze top-rail H|-.02 .02 .016 .9675 2.384 .9675 2.384 .98 .016 .98|-|-|-
cross frieze handrail L@handrail-iron|.012 2.388 .98 -.022 .99 -.025 .998 -.015 .998 .015 .99 .025 .98 .022|.012 2.388 .955 -.02 .98 -.025 1 -.0125 1 .0125 .98 .025 .955 .02|0 2.4 .93 -.02 .96 -.03 1 -.02 1 .02 .96 .03 .93 .02|-
cross frieze worn-crown O@handrail-iron|.1 2.3 .998 -.012 1 -.008 1 .008 .998 .012|-|-|-
facet panel lug-top-l C@wrought-iron-cut|-.022 .022 0 .966 .016 .966 .016 .982 .006 .982|-|-|-
facet panel lug-top-r C@wrought-iron-cut|-.022 .022 2.4 .966 2.394 .982 2.384 .982 2.384 .966|-|-|-
facet panel lug-bottom-l C@wrought-iron-cut|-.022 .022 0 0 .016 0 .016 .014 .007 .014|-.024 .024 0 0 .03 0 .03 .025 .012 .025|-|-
facet panel lug-bottom-r C@wrought-iron-cut|-.022 .022 2.4 0 2.393 .014 2.384 .014 2.384 0|-.024 .024 2.4 0 2.388 .025 2.37 .025 2.37 0|-|-
facet panel lead-l M@wrought-iron-cut|-.026 .026 .016 0 .034 0 .034 .012 .028 .018 .016 .018|-|-|-
facet panel lead-r M@wrought-iron-cut|-.026 .026 2.366 0 2.384 0 2.384 .018 2.372 .018 2.366 .012|-|-|-
""")
for number, centre in enumerate((.107, .222, .337, .452, .567, .682, .797, .912, 1.027, 1.142, 1.257, 1.372, 1.487, 1.602, 1.717, 1.832, 1.947, 2.062, 2.177, 2.292), 1):
    s.sheets[0].ring("frieze", f"ring-{number:02d}", "hull-lift", (centre, .914), .0575, .045, -.006, .006, mat="wrought-iron-painted", role="body")
s.finish(
    ["A reclaimed wrought-iron balcony railing leans on a timber A-rest: a frieze of true rings over balusters and faceted back-to-back scrolls, cyan collars where the backs meet, cyan flame-cut lugs at the corners.",
     "Ein gebrauchtes schmiedeeisernes Balkongeländer lehnt an einem hölzernen A-Bock: ein Fries aus echten Ringen über Stäben und facettierten, Rücken an Rücken stehenden Voluten, zyanblaue Bunde, wo sich die Rücken treffen, zyanblaue Brennschnitt-Laschen an den Ecken.",
     "A panel of 2.4 by 1.0 m, 40 mm deep, leaning 12 degrees on two A-frames of 1.135 m that stand on two bearers of 0.9 m; ten bays of 231 mm under twenty rings of 115 mm and a moulded handrail.",
     "Ein Feld von 2,4 auf 1,0 m, 40 mm tief, mit 12 Grad an zwei A-Böcke von 1,135 m gelehnt, die auf zwei Lagerhölzern von 0,9 m stehen; zehn Felder von 231 mm unter zwanzig Ringen von 115 mm und einem profilierten Handlauf."],
    [["Each pair of C-scrolls is one faceted hourglass plate between two balusters with a cyan collar on its waist; the rings are true circles in the paler navy, the handrail a faceted moulding with a holo strip for its worn crown; the four cut lugs are cyan wedges, the two lead lumps the magenta mark; each A-frame is one plate with a flattened apex.",
      "Jedes C-Voluten-Paar ist eine facettierte Sanduhrplatte zwischen zwei Stäben mit einem zyanblauen Bund an der Taille; die Ringe sind echte Kreise im helleren Marineblau, der Handlauf ein facettiertes Profil mit einem Holo-Streifen für den blank gegriffenen Scheitel; die vier abgetrennten Laschen sind zyanblaue Keile, die zwei Bleiklumpen die Magentamarke; jeder A-Bock ist eine Platte mit abgeflachtem First.",
      "Rivets, volute spirals, collars on the balusters, rust runs, flaking paint.",
      "Nieten, Volutenspiralen, Bunde an den Stäben, Rostläufer, abblätternde Farbe."],
     ["Bars widened to 25 mm; the ring frieze becomes one chain of twenty diamond beads between frieze rail and handrail, top rail and handrail one moulding; collars 60 mm, only the two lower lugs stay as 30 mm wedges.",
      "Stäbe auf 25 mm verbreitert; der Ringfries wird eine Kette aus zwanzig Rautenperlen zwischen Friesstab und Handlauf, Obergurt und Handlauf ein Profil; Bunde 60 mm, nur die zwei unteren Laschen bleiben als 30-mm-Keile.",
      "Upper lugs, lead lumps, worn crown, tie boards of the rest.",
      "Obere Laschen, Bleiklumpen, blanker Scheitel, Zangenbretter des Bocks."],
     ["Typified to five bays of 462 mm: four balusters and five wide hourglass plates of 50 mm bars with cyan collar nodes of 120 by 60 mm; the frieze is a row of ten pendant teeth under a 70 mm handrail; rest with one back rail.",
      "Typisiert auf fünf Felder von 462 mm: vier Stäbe und fünf breite Sanduhrplatten aus 50-mm-Stäben mit zyanblauen Bundknoten von 120 auf 60 mm; der Fries ist eine Reihe von zehn hängenden Zähnen unter einem Handlauf von 70 mm; Bock mit einem Rückenriegel.",
      "Lugs, frieze rail, every second baluster, lower back rail.",
      "Laschen, Friesstab, jeder zweite Stab, unterer Rückenriegel."],
     ["The panel is one comb: a crown band of 200 mm on five posts of 125 mm over a bottom rail of 75 mm, crossed by the collar line as one cyan belt of 75 mm; two A-frames with 125 mm legs on two bearers.",
      "Das Feld ist ein Kamm: ein Kronenband von 200 mm auf fünf Pfosten von 125 mm über einem Untergurt von 75 mm, gekreuzt von der Bundlinie als einem zyanblauen Gürtel von 75 mm; zwei A-Böcke mit Beinen von 125 mm auf zwei Lagerhölzern.",
      "Scrolls, frieze figures, handrail as a part of its own, back rails.",
      "Voluten, Friesfiguren, Handlauf als eigenes Teil, Rückenriegel."]])
fine_lines(s, {50: 0.08, 100: 0.05, 200: 0.05, 500: 0.03}, {50: 0.13, 100: 0.11, 200: 0.09, 500: 0.08})
paint_order(s)
