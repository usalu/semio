"""🌀 Three open duct frames stacked as a ladder of daylight on a pallet, every panel broken into a navy bow tie, and on top a mitred bend whose guide vanes glow cyan through the sheet, the kinked one magenta.

See ../styles-brief.md and ../style-notes-futuristic.md.
"""
import sys
from pathlib import Path
K = next(p for p in Path(__file__).resolve().parents if (p / "slot.py").is_file())
sys.path.insert(0, str(K.parents[2] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️futuristic"))
from plant_studio import Plant
from fine_lines import fine_lines
from paint_order import paint_order

s = Plant("used-rectangular-duct-stack", "galvanised-steel", "galvanised-steel", "🧱️components")
s.cut("""
facet pallet runner-right D@softwood|-.4 -.3 .15 .01 .16 0 1.34 0 1.35 .01 1.35 .1 1.205 .1 1.205 .022 .8225 .022 .8225 .1 .6775 .1 .6775 .022 .295 .022 .295 .1 .15 .1|-.4 -.3 .15 .02 .17 0 1.33 0 1.35 .02 1.35 .105 1.2 .105 1.2 .025 .83 .025 .83 .105 .67 .105 .67 .025 .3 .025 .3 .105 .15 .105|-|-
facet pallet runner-centre D@softwood|-.0725 .0725 .15 .01 .16 0 1.34 0 1.35 .01 1.35 .1 1.205 .1 1.205 .022 .8225 .022 .8225 .1 .6775 .1 .6775 .022 .295 .022 .295 .1 .15 .1|-.0725 .0725 .15 .02 .17 0 1.33 0 1.35 .02 1.35 .105 1.2 .105 1.2 .025 .83 .025 .83 .105 .67 .105 .67 .025 .3 .025 .3 .105 .15 .105|-|-
facet pallet runner-left D@softwood|.3 .4 .15 .01 .16 0 1.34 0 1.35 .01 1.35 .1 1.205 .1 1.205 .022 .8225 .022 .8225 .1 .6775 .1 .6775 .022 .295 .022 .295 .1 .15 .1|.3 .4 .15 .02 .17 0 1.33 0 1.35 .02 1.35 .105 1.2 .105 1.2 .025 .83 .025 .83 .105 .67 .105 .67 .025 .3 .025 .3 .105 .15 .105|-|-
facet pallet bearer-rear H@softwood|-.4 .4 .15 .1 .295 .1 .283 .122 .162 .122|-|-|-
facet pallet bearer-middle H@softwood|-.4 .4 .6775 .1 .8225 .1 .8105 .122 .6895 .122|-|-|-
facet pallet bearer-front H@softwood|-.4 .4 1.205 .1 1.35 .1 1.338 .122 1.217 .122|-|-|-
slab pallet board-1 L@softwood|.122 .144 .162 -.4 1.28 -.4 1.35 -.35 1.35 -.267 1.338 -.255 .162 -.255 .15 -.267 .15 -.388|-|-|-
slab pallet board-2 H@softwood|.122 .144 .16 -.2138 1.34 -.2138 1.35 -.2038 1.35 -.1238 1.34 -.1138 .16 -.1138 .15 -.1238 .15 -.2038|-|-|-
slab pallet board-3 L@softwood|.122 .144 .162 -.0725 1.338 -.0725 1.35 -.0605 1.35 .0605 1.338 .0725 .162 .0725 .15 .0605 .15 -.0605|-|-|-
slab pallet board-4 H@softwood|.122 .144 .16 .1138 1.34 .1138 1.35 .1238 1.35 .2038 1.34 .2138 .16 .2138 .15 .2038 .15 .1238|-|-|-
slab pallet board-5 L@softwood|.122 .144 .162 .255 1.338 .255 1.35 .267 1.35 .388 1.338 .4 .162 .4 .15 .388 .15 .267|-|-|-
facet pallet deck L@softwood|-|-.4 .4 .15 .105 1.35 .105 1.35 .124 1.33 .144 .17 .144 .15 .124|-|-
facet pallet feet D@softwood|-|-|-.4 .4 .15 0 .31 0 .31 .09 .67 .09 .67 0 .83 0 .83 .09 1.19 .09 1.19 0 1.35 0 1.35 .1 .15 .1|-
slab pallet deck-slab L@softwood|-|-|.1 .144 .19 -.4 1.31 -.4 1.35 -.36 1.35 .36 1.31 .4 .19 .4 .15 .36 .15 -.36|-
facet pallet plinth D@softwood|-|-|-|-.385 .385 .2 0 1.3 0 1.35 .05 1.35 .144 .15 .144 .15 .05
facet trapeze-a rail-a L@zinc-plated-steel|-.4 .4 -.0205 0 -.0125 0 -.0125 .011 .0125 .011 .0125 0 .0205 0 .0205 .014 .0135 .021 -.0135 .021 -.0205 .014|-.4 .4 -.015 0 .015 0 .015 .021 -.015 .021|-.4 .4 -.0225 -.009 .0225 -.009 .0225 .021 -.0225 .021|-.4 .4 -.0375 -.054 .0375 -.054 .0375 .021 -.0375 .021
facet trapeze-a rod-a-right O@zinc-plated-steel|-.368 -.352 -.008 .021 .008 .021 .008 .453 -.008 .471|-.3725 -.3475 -.015 .021 .015 .021 .015 .446 -.015 .471|-.4 -.35 -.0225 .021 .0225 .021 .0225 .426 -.0225 .471|-.4 -.335 -.0375 .021 .0375 .021 .0375 .406 -.0375 .471
facet trapeze-a rod-a-left O@zinc-plated-steel|.352 .368 -.008 .021 .008 .021 .008 .471 -.008 .453|.3475 .3725 -.015 .021 .015 .021 .015 .471 -.015 .446|.35 .4 -.0225 .021 .0225 .021 .0225 .471 -.0225 .426|.335 .4 -.0375 .021 .0375 .021 .0375 .471 -.0375 .406
slab trapeze-a nut-a-right D@zinc-plated-steel|.021 .035 .014 -.3658 .014 -.3542 .0058 -.346 -.0058 -.346 -.014 -.3542 -.014 -.3658 -.0058 -.374 .0058 -.374|-|-|-
slab trapeze-a nut-a-left D@zinc-plated-steel|.021 .035 .014 .3542 .014 .3658 .0058 .374 -.0058 .374 -.014 .3658 -.014 .3542 -.0058 .346 .0058 .346|-|-|-
facet trapeze-b rail-b L@zinc-plated-steel|-.4 .4 -.0205 0 -.0125 0 -.0125 .011 .0125 .011 .0125 0 .0205 0 .0205 .014 .0135 .021 -.0135 .021 -.0205 .014|-.4 .4 -.015 0 .015 0 .015 .021 -.015 .021|-.4 .4 -.0225 -.009 .0225 -.009 .0225 .021 -.0225 .021|-.4 .4 -.0375 -.054 .0375 -.054 .0375 .021 -.0375 .021
facet trapeze-b rod-b-right O@zinc-plated-steel|-.368 -.352 -.008 .021 .008 .021 .008 .471 -.008 .453|-.3725 -.3475 -.015 .021 .015 .021 .015 .471 -.015 .446|-.4 -.35 -.0225 .021 .0225 .021 .0225 .471 -.0225 .426|-.4 -.335 -.0375 .021 .0375 .021 .0375 .471 -.0375 .406
facet trapeze-b rod-b-left O@zinc-plated-steel|.352 .368 -.008 .021 .008 .021 .008 .453 -.008 .471|.3475 .3725 -.015 .021 .015 .021 .015 .446 -.015 .471|.35 .4 -.0225 .021 .0225 .021 .0225 .426 -.0225 .471|.335 .4 -.0375 .021 .0375 .021 .0375 .406 -.0375 .471
slab trapeze-b nut-b-right D@zinc-plated-steel|.021 .035 .014 -.3658 .014 -.3542 .0058 -.346 -.0058 -.346 -.014 -.3542 -.014 -.3658 -.0058 -.374 .0058 -.374|-|-|-
slab trapeze-b nut-b-left D@zinc-plated-steel|.021 .035 .014 .3542 .014 .3658 .0058 .374 -.0058 .374 -.014 .3658 -.014 .3542 -.0058 .346 .0058 .346|-|-|-
cross duct-1 lit-1 H|0 1.5 0 -.3 .3 -.3 .3 .3 .288 .3 .288 -.288 0 -.288|0 1.5 0 -.3 .3 -.3 .3 .3 .28 .3 .28 -.28 0 -.28|-|0 1.5 0 -.33 .33 -.33 .33 .33 .225 .33 .225 -.255 0 -.255
cross duct-1 shade-1 D|0 1.5 0 -.288 0 .3 .288 .3 .288 .288 .012 .288 .012 -.288|0 1.5 0 -.28 0 .3 .28 .3 .28 .28 .02 .28 .02 -.28|-|0 1.5 0 -.255 0 .33 .225 .33 .225 .255 .045 .255 .045 -.255
cross duct-1 tube-1 H|-|-|.05 1.45 0 .297 0 -.3 .3 -.3 .3 .3 .003 .3 .033 .27 .27 .27 .27 -.27 .03 -.27 .03 .267|-
cross duct-1 frame-rear-1 O|0 .012 .33 -.315 .33 .315 .315 .33 -.015 .33 -.03 .315 -.03 -.315 -.015 -.33 .315 -.33 .297 -.3 0 -.3 0 .3 .3 .3 .3 -.297|0 .025 .33 -.31 .33 .31 .31 .33 -.01 .33 -.03 .31 -.03 -.31 -.01 -.33 .31 -.33 .296 -.3 0 -.3 0 .3 .3 .3 .3 -.296|0 .05 .33 -.29 .33 .29 .29 .33 .01 .33 -.03 .29 -.03 -.29 .01 -.33 .29 -.33 .279 -.285 .015 -.285 .015 .285 .285 .285 .285 -.279|-
cross duct-1 frame-front-1 O|1.488 1.5 .33 -.315 .33 .315 .315 .33 -.015 .33 -.03 .315 -.03 -.315 -.015 -.33 .315 -.33 .297 -.3 0 -.3 0 .3 .3 .3 .3 -.297|1.475 1.5 .33 -.31 .33 .31 .31 .33 -.01 .33 -.03 .31 -.03 -.31 -.01 -.33 .31 -.33 .296 -.3 0 -.3 0 .3 .3 .3 .3 -.296|1.45 1.5 .33 -.29 .33 .29 .29 .33 .01 .33 -.03 .29 -.03 -.29 .01 -.33 .29 -.33 .279 -.285 .015 -.285 .015 .285 .285 .285 .285 -.279|-
facet duct-1 break-right-1 L|-.304 -.3 .03 .012 .75 .144 1.47 .012 1.47 .288 .75 .156 .03 .288|-.31 -.3 .05 .02 .75 .14 1.45 .02 1.45 .28 .75 .16 .05 .28|-|-
facet duct-1 break-left-1 H|.3 .304 .03 .012 .75 .144 1.47 .012 1.47 .288 .75 .156 .03 .288|-|-|-
cross duct-1 sealant-1 D@sealant|1.5 1.502 .309 -.25 .321 -.25 .321 .02 .309 .02|-|-|-
facet duct-1 label-ghost O|-.308 -.3 .2 .17 .33 .17 .34 .18 .34 .26 .21 .26 .2 .25|-|-|-
facet duct-1 dust-rear V|-.307 -.3 .1 .006 .44 .006 .44 .05 .37 .085 .3 .055 .21 .09 .15 .06 .1 .07|-|-|-
facet duct-1 dust-front V|-.307 -.3 .62 .006 1.34 .006 1.34 .075 1.26 .05 1.17 .09 1.08 .055 .92 .05 .84 .085 .74 .05 .62 .065|-|-|-
cross duct-2 lit-2 L|0 1.5 0 -.3 .3 -.3 .3 .3 .288 .3 .288 -.288 0 -.288|0 1.5 0 -.3 .3 -.3 .3 .3 .28 .3 .28 -.28 0 -.28|-|0 1.5 -.03 -.33 .33 -.33 .33 .33 .225 .33 .225 -.255 -.03 -.255
cross duct-2 shade-2 D|0 1.5 0 -.288 0 .3 .288 .3 .288 .288 .012 .288 .012 -.288|0 1.5 0 -.28 0 .3 .28 .3 .28 .28 .02 .28 .02 -.28|-|0 1.5 -.03 -.255 -.03 .33 .225 .33 .225 .255 .045 .255 .045 -.255
cross duct-2 tube-2 L|-|-|.05 1.45 0 .297 0 -.3 .3 -.3 .3 .3 .003 .3 .033 .27 .27 .27 .27 -.27 .03 -.27 .03 .267|-
cross duct-2 frame-rear-2 O|0 .012 .33 -.315 .33 .315 .315 .33 -.015 .33 -.03 .315 -.03 -.315 -.015 -.33 .315 -.33 .297 -.3 0 -.3 0 .3 .3 .3 .3 -.297|0 .025 .33 -.31 .33 .31 .31 .33 -.01 .33 -.03 .31 -.03 -.31 -.01 -.33 .31 -.33 .296 -.3 0 -.3 0 .3 .3 .3 .3 -.296|0 .05 .33 -.29 .33 .29 .29 .33 .01 .33 -.03 .29 -.03 -.29 .01 -.33 .29 -.33 .279 -.285 .015 -.285 .015 .285 .285 .285 .285 -.279|-
cross duct-2 frame-front-2 O|1.488 1.5 .33 -.315 .33 .315 .315 .33 -.015 .33 -.03 .315 -.03 -.315 -.015 -.33 .315 -.33 .297 -.3 0 -.3 0 .3 .3 .3 .3 -.297|1.475 1.5 .33 -.31 .33 .31 .31 .33 -.01 .33 -.03 .31 -.03 -.31 -.01 -.33 .31 -.33 .296 -.3 0 -.3 0 .3 .3 .3 .3 -.296|1.45 1.5 .33 -.29 .33 .29 .29 .33 .01 .33 -.03 .29 -.03 -.29 .01 -.33 .29 -.33 .279 -.285 .015 -.285 .015 .285 .285 .285 .285 -.279|-
facet duct-2 break-right-2 H|-.304 -.3 .03 .012 .75 .144 1.47 .012 1.47 .288 .75 .156 .03 .288|-.31 -.3 .05 .02 .75 .14 1.45 .02 1.45 .28 .75 .16 .05 .28|-|-
facet duct-2 break-left-2 H|.3 .304 .03 .012 .75 .144 1.47 .012 1.47 .288 .75 .156 .03 .288|-|-|-
facet duct-2 patch C|-.314 -.304 .865 .05 1.135 .05 1.15 .065 1.15 .235 1.135 .25 .865 .25 .85 .235 .85 .065|-.325 -.31 .87 .05 1.13 .05 1.15 .07 1.15 .23 1.13 .25 .87 .25 .85 .23 .85 .07|-.33 -.3 .89 .05 1.11 .05 1.15 .09 1.15 .21 1.11 .25 .89 .25 .85 .21 .85 .09|-
cross duct-2 sealant-2 D@sealant|1.5 1.502 -.021 -.31 -.009 -.31 -.009 -.12 -.021 -.12|-|-|-
cross duct-3 lit-3 H|0 1.5 0 -.3 .3 -.3 .3 .3 .288 .3 .288 -.288 0 -.288|0 1.5 0 -.3 .3 -.3 .3 .3 .28 .3 .28 -.28 0 -.28|-|0 1.5 -.03 -.33 .3 -.33 .3 .33 .225 .33 .225 -.255 -.03 -.255
cross duct-3 shade-3 D|0 1.5 0 -.288 0 .3 .288 .3 .288 .288 .012 .288 .012 -.288|0 1.5 0 -.28 0 .3 .28 .3 .28 .28 .02 .28 .02 -.28|-|0 1.5 -.03 -.255 -.03 .33 .225 .33 .225 .255 .045 .255 .045 -.255
cross duct-3 tube-3 H|-|-|.05 1.45 0 .297 0 -.3 .3 -.3 .3 .3 .003 .3 .033 .27 .27 .27 .27 -.27 .03 -.27 .03 .267|-
cross duct-3 frame-rear-3 O|0 .012 .33 -.315 .33 .315 .315 .33 -.015 .33 -.03 .315 -.03 -.315 -.015 -.33 .315 -.33 .297 -.3 0 -.3 0 .3 .3 .3 .3 -.297|0 .025 .33 -.31 .33 .31 .31 .33 -.01 .33 -.03 .31 -.03 -.31 -.01 -.33 .31 -.33 .296 -.3 0 -.3 0 .3 .3 .3 .3 -.296|0 .05 .33 -.29 .33 .29 .29 .33 .01 .33 -.03 .29 -.03 -.29 .01 -.33 .29 -.33 .279 -.285 .015 -.285 .015 .285 .285 .285 .285 -.279|-
cross duct-3 frame-front-3 O|1.488 1.5 .33 -.315 .33 .315 .315 .33 -.015 .33 -.03 .315 -.03 -.315 -.015 -.33 .315 -.33 .297 -.3 0 -.3 0 .3 .3 .3 .3 -.297|1.475 1.5 .33 -.31 .33 .31 .31 .33 -.01 .33 -.03 .31 -.03 -.31 -.01 -.33 .31 -.33 .296 -.3 0 -.3 0 .3 .3 .3 .3 -.296|1.45 1.5 .33 -.29 .33 .29 .29 .33 .01 .33 -.03 .29 -.03 -.29 .01 -.33 .29 -.33 .279 -.285 .015 -.285 .015 .285 .285 .285 .285 -.279|-
facet duct-3 break-right-3 L|-.304 -.3 .03 .012 .75 .144 1.47 .012 1.47 .288 .75 .156 .03 .288|-.31 -.3 .05 .02 .75 .14 1.45 .02 1.45 .28 .75 .16 .05 .28|-|-
facet duct-3 break-left-3 H|.3 .304 .03 .012 .75 .144 1.47 .012 1.47 .288 .75 .156 .03 .288|-|-|-
cross duct-3 sealant-3 D@sealant|1.5 1.502 .309 -.05 .321 -.05 .321 .28 .309 .28|-|-|-
slab reducer reducer-floor D|.03 .042 0 -.3 .5 -.2 .5 .2 0 .3|.03 .05 0 -.3 .5 -.2 .5 .2 0 .3|.005 .06 0 -.33 .5 -.23 .5 .23 0 .33|-
slab reducer reducer-roof L|.318 .33 0 -.3 .5 -.2 .5 .2 0 .3|.31 .33 0 -.3 .5 -.2 .5 .2 0 .3|.32 .36 0 -.33 .5 -.23 .5 .23 0 .33|-
slab reducer reducer-break H|.33 .334 .02 -.27 .25 -.01 .48 -.18 .48 .18 .25 .01 .02 .27|-|-|-
slab reducer reducer-wall-right H|.042 .318 0 -.3 .5 -.2 .5 -.188 0 -.288|.05 .31 0 -.3 .5 -.2 .5 -.18 0 -.28|.06 .32 0 -.33 .5 -.23 .5 -.185 0 -.285|-
slab reducer reducer-wall-left D|.042 .318 0 .288 .5 .188 .5 .2 0 .3|.05 .31 0 .28 .5 .18 .5 .2 0 .3|.06 .32 0 .285 .5 .185 .5 .23 0 .33|-
cross reducer reducer-frame-large O|0 .012 .36 -.315 .36 .315 .345 .33 .015 .33 0 .315 0 -.315 .015 -.33 .345 -.33 .327 -.3 .03 -.3 .03 .3 .33 .3 .33 -.297|0 .025 .36 -.31 .36 .31 .34 .33 .02 .33 0 .31 0 -.31 .02 -.33 .34 -.33 .326 -.3 .03 -.3 .03 .3 .33 .3 .33 -.296|-|-
cross reducer reducer-frame-small O|.488 .5 .36 -.215 .36 .215 .345 .23 .015 .23 0 .215 0 -.215 .015 -.23 .345 -.23 .327 -.2 .03 -.2 .03 .2 .33 .2 .33 -.197|.475 .5 .36 -.21 .36 .21 .34 .23 .02 .23 0 .21 0 -.21 .02 -.23 .34 -.23 .326 -.2 .03 -.2 .03 .2 .33 .2 .33 -.196|-|-
slab reducer reducer-wedge L|-|-|-|0 .36 0 -.33 .5 -.23 .5 .23 0 .33
slab bend bend-floor D|.03 .042 .78 .45 .44 .45 .03 .04 .03 -.3 .63 -.3 .63 -.2086 .6886 -.15 .78 -.15|.03 .05 .78 .45 .44 .45 .03 .04 .03 -.3 .63 -.3 .63 -.2086 .6886 -.15 .78 -.15|.005 .06 .78 .48 .4276 .48 0 .0524 0 -.3 .66 -.3 .66 -.221 .701 -.18 .78 -.18|-
slab bend bend-roof L|.318 .33 .78 .45 .44 .45 .03 .04 .03 -.3 .63 -.3 .63 -.2086 .6886 -.15 .78 -.15|.31 .33 .78 .45 .44 .45 .03 .04 .03 -.3 .63 -.3 .63 -.2086 .6886 -.15 .78 -.15|.29 .33 .78 .48 .4276 .48 0 .0524 0 -.3 .66 -.3 .66 -.221 .701 -.18 .78 -.18|-
slab bend bend-back H|.042 .318 .78 .45 .44 .45 .03 .04 .03 -.3 .042 -.3 .042 .035 .445 .438 .78 .438|.05 .31 .78 .45 .44 .45 .03 .04 .03 -.3 .05 -.3 .05 .0317 .4483 .43 .78 .43|.06 .29 .78 .48 .4276 .48 0 .0524 0 -.3 .045 -.3 .045 .0337 .4463 .435 .78 .435|-
slab bend bend-throat H|.042 .318 .78 -.15 .6886 -.15 .63 -.2086 .63 -.3 .618 -.3 .618 -.2036 .6836 -.138 .78 -.138|.05 .31 .78 -.15 .6886 -.15 .63 -.2086 .63 -.3 .61 -.3 .61 -.2003 .6803 -.13 .78 -.13|.06 .29 .78 -.18 .701 -.18 .66 -.221 .66 -.3 .615 -.3 .615 -.2024 .6824 -.135 .78 -.135|-
slab bend vane-inner C|.042 .345 .73 -.03 .6389 -.03 .51 -.1589 .51 -.25 .522 -.25 .522 -.1638 .6438 -.042 .73 -.042|.05 .35 .73 -.03 .6389 -.03 .51 -.1589 .51 -.25 .535 -.25 .535 -.1692 .6492 -.055 .73 -.055|-|-
slab bend vane-kinked M|.042 .345 .73 .16 .66 .11 .5809 .11 .37 -.1009 .37 -.25 .382 -.25 .382 -.1059 .5859 .098 .664 .098 .73 .146|.05 .35 .73 .16 .66 .11 .5809 .11 .37 -.1009 .37 -.25 .395 -.25 .395 -.1112 .5912 .085 .668 .085 .73 .13|.06 .36 .73 .1 .66 .05 .6057 .05 .43 -.1257 .43 -.25 .48 -.25 .48 -.1464 .6264 0 .675 0 .73 .04|-
slab bend vane-outer C|.042 .345 .73 .27 .5146 .27 .21 -.0346 .21 -.25 .222 -.25 .222 -.0396 .5196 .258 .73 .258|.05 .35 .73 .27 .5146 .27 .21 -.0346 .21 -.25 .235 -.25 .235 -.045 .525 .245 .73 .245|.06 .36 .73 .25 .5229 .25 .23 -.0429 .23 -.25 .28 -.25 .28 -.0636 .5436 .2 .73 .2|0 .36 .81 .25 .5229 .25 .23 -.0429 .23 -.33 .37 -.33 .37 -.1009 .5809 .11 .81 .11
slab bend bend-shell-outer H|-|-|-|0 .31 .78 .48 .4276 .48 0 .0524 0 -.3 .23 -.3 .23 -.0429 .5229 .25 .78 .25
slab bend bend-shell-inner L|-|-|-|0 .31 .78 .11 .5809 .11 .37 -.1009 .37 -.3 .66 -.3 .66 -.221 .701 -.18 .78 -.18
cross bend bend-frame-front O|.768 .78 .36 -.165 .36 .465 .345 .48 .015 .48 0 .465 0 -.165 .015 -.18 .345 -.18 .327 -.15 .03 -.15 .03 .45 .33 .45 .33 -.147|.755 .78 .36 -.16 .36 .46 .34 .48 .02 .48 0 .46 0 -.16 .02 -.18 .34 -.18 .326 -.15 .03 -.15 .03 .45 .33 .45 .33 -.146|-|-
facet bend bend-frame-side O|-.3 -.288 .645 .36 .015 .36 0 .345 0 .015 .015 0 .645 0 .66 .015 .66 .345 .63 .327 .63 .03 .03 .03 .03 .33 .627 .33|-.3 -.275 .64 .36 .02 .36 0 .34 0 .02 .02 0 .64 0 .66 .02 .66 .34 .63 .326 .63 .03 .03 .03 .03 .33 .626 .33|-|-
slab bend dust-cheek V|.33 .337 .5 .31 .72 .31 .72 .4 .64 .42 .57 .385 .5 .4|-|-|-
cross bend bend-sealant D@sealant|.78 .782 .339 .02 .351 .02 .351 .33 .339 .33|-|-|-
""")
s.finish(
    ["A used duct stack as a ladder of light: three open holo flange frames above one another on a pallet, navy bow ties of cross-broken sheet along the side, and a mitred bend on top with cyan guide vanes in its throat, the kinked one magenta.",
     "Ein gebrauchter Kanalstapel als Lichtleiter: drei offene Holo-Flanschrahmen übereinander auf einer Palette, marineblaue Schleifen aus kreuzgesicktem Blech an der Seite und obenauf ein Segmentbogen mit zyanblauen Leitblechen im Schlund, das verbogene in Magenta.",
     "Three sections of 1.50 m, 0.60 m wide and 0.30 m high with 30 mm flanges, stacked at 0.36 m; the bend with radii of 0.10 and 0.70 m overhangs the stack 0.15 m to the left, the reducer narrows from 0.60 to 0.40 m over 0.50 m; pallet 1.20 by 0.80 m.",
     "Drei Stücke von 1,50 m, 0,60 m breit und 0,30 m hoch mit 30-mm-Flanschen, im Abstand von 0,36 m gestapelt; der Bogen mit Radien von 0,10 und 0,70 m kragt links 0,15 m über den Stapel aus, der Übergang verjüngt sich auf 0,50 m von 0,60 auf 0,40 m; Palette 1,20 mal 0,80 m."],
    [["Each section is a lit and a shaded angle of sheet inside two mitred frames, so daylight falls through the whole run; the cross-breaking is a raised bow tie on each side panel; the bend is an octagonal quarter ring; its vanes stand 15 mm through the upper cheek and draw three arcs in plan; the riveted repair patch is a cyan plate, the old sealant dark strips on the front flanges; the label ghost is a pale holo plate on the lowest side panel, the dust lies as faceted visor flakes along its lower edge and on the upper cheek of the bend; the rods end in slanted saw cuts and one deck board has lost its corner.",
      "Jedes Stück besteht aus einem hellen und einem dunklen Blechwinkel in zwei Gehrungsrahmen, so fällt Tageslicht durch den ganzen Kanal; die Kreuzsicken sind eine erhabene Schleife auf jedem Seitenblech; der Bogen ist ein achteckiger Viertelring; seine Leitbleche stehen 15 mm durch die obere Wange und zeichnen im Grundriss drei Bögen; der genietete Reparaturflicken ist eine zyanblaue Platte, das alte Dichtmittel dunkle Streifen auf den vorderen Flanschen; der Etikettenrest ist eine blasse Holo-Platte auf dem untersten Seitenblech, der Staub liegt als facettierte Visierflocken an dessen Unterkante und auf der oberen Wange des Bogens; die Stangen enden in schrägen Sägeschnitten, und einem Deckbrett fehlt die Ecke.",
      "Rivets, corner pieces with their bolts, lock seams, dust on the upper sections and on the reducer, cross-breaking on the upper panels of the sections.",
      "Nieten, Eckstücke mit Schrauben, Falznähte, Staub auf den oberen Stücken und auf dem Übergang, Kreuzsicken auf den Oberblechen der Stücke."],
     ["Sheet 20 mm, frames 25 mm deep, vanes 25 mm; each trapeze is a rail of 30 mm that passes under the section, and two rods; the pallet has three combs under one bevelled deck.",
      "Blech 20 mm, Rahmen 25 mm tief, Leitbleche 25 mm; jede Trapezabhängung ist eine Schiene von 30 mm, die unter dem Stück durchläuft, und zwei Stangen; die Palette hat drei Kämme unter einem gefasten Deck.",
      "Sealant, nuts, single deck boards, label ghost, dust, bow ties on the left side and on the reducer.",
      "Dichtmittel, Muttern, einzelne Deckbretter, Etikettenrest, Staub, Schleifen auf der linken Seite und auf dem Übergang."],
     ["Each section one folded tube of 30 mm between two frames 50 mm deep with 40 mm corner cuts; bend and reducer as open shells of 45 mm at their flange outline; two vanes of 50 mm, the inner one kinked and magenta; pallet as a deck on a comb of feet.",
      "Jedes Stück ein gefaltetes Rohr von 30 mm zwischen zwei 50 mm tiefen Rahmen mit 40 mm Eckschnitten; Bogen und Übergang als offene Schalen von 45 mm auf dem Flanschumriss; zwei Leitbleche von 50 mm, das innere verbogen und magenta; Palette als Deck auf einem Fusskamm.",
      "Bow ties, the third vane, the flange frames of bend and reducer.",
      "Schleifen, das dritte Leitblech, die Flanschrahmen von Bogen und Übergang."],
     ["Three open tubes with walls of 75 mm lie directly on one another; the bend is a navy quarter ring split by one cyan vane of 140 mm that shows from ahead, from the side and from above; the reducer is one wedge, each trapeze is a rail under the tube and two rods of 75 mm, the pallet is one plinth.",
      "Drei offene Rohre mit 75 mm Wand liegen direkt aufeinander; der Bogen ist ein marineblauer Viertelring, geteilt von einem zyanblauen Leitblech von 140 mm, das von vorne, von der Seite und von oben sichtbar ist; der Übergang ist ein Keil, jede Trapezabhängung ist eine Schiene unter dem Rohr und zwei Stangen von 75 mm, die Palette ist ein Sockel.",
      "Flange frames, patch, the magenta kink, the hollow inside of bend and reducer.",
      "Flanschrahmen, Flicken, der Knick in Magenta, der hohle Innenraum von Bogen und Übergang."]])
fine_lines(s, {50: 0.12, 100: 0.1, 200: 0.07, 500: 0.04}, {50: 0.13, 100: 0.11, 200: 0.09, 500: 0.08})
paint_order(s)
