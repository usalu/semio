"""🍂 Three compost bays of weathered larch: a comb of slatted walls between posts, the fresh slat and board as cyan lights, the hot heap with a magenta crown.

See ../styles-brief.md and ../style-notes-futuristic.md.
"""
import sys
from pathlib import Path
K = next(p for p in Path(__file__).resolve().parents if (p / "slot.py").is_file())
sys.path.insert(0, str(K.parents[2] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️futuristic"))
from plant_studio import Plant
from fine_lines import fine_lines
from paint_order import paint_order

s = Plant("used-compost-bins", "larch-weathered", "galv-rusted", "🪑️objects")
s.cut("""
sail post-r1 post-r1 H@larch-weathered|-1.98 -1.89 -.69 0 -.6 0 -.6 1.1 -.66 1.1 -.69 1.07|-1.98 -1.89 -.69 0 -.6 0 -.6 1.1 -.66 1.1 -.69 1.07|-|-
sail post-f1 post-f1 H@larch-weathered|-1.98 -1.89 .6 0 .69 0 .69 1.07 .66 1.1 .6 1.1|-1.98 -1.89 .6 0 .69 0 .69 1.07 .66 1.1 .6 1.1|-|-
sail post-r1 sleeve-r1 O@galv-rusted|-1.983 -1.887 -.693 0 -.597 0 -.597 .15 -.693 .15|-1.983 -1.887 -.693 0 -.597 0 -.597 .15 -.693 .15|-|-
sail post-f1 sleeve-f1 O@galv-rusted|-1.983 -1.887 .597 0 .693 0 .693 .15 .597 .15|-1.983 -1.887 .597 0 .693 0 .693 .15 .597 .15|-|-
sail post-f1 channel-f1-l D@larch-weathered|-1.89 -1.86 .603 0 .687 0 .687 1 .603 1|-|-|-
sail post-r2 post-r2 H@larch-weathered|-.69 -.6 -.69 0 -.6 0 -.6 1.1 -.66 1.1 -.69 1.07|-.69 -.6 -.69 0 -.6 0 -.6 1.1 -.66 1.1 -.69 1.07|-|-
sail post-f2 post-f2 H@larch-weathered|-.69 -.6 .6 0 .69 0 .69 1.07 .66 1.1 .6 1.1|-.69 -.6 .6 0 .69 0 .69 1.07 .66 1.1 .6 1.1|-|-
sail post-r2 sleeve-r2 O@galv-rusted|-.693 -.597 -.693 0 -.597 0 -.597 .15 -.693 .15|-.693 -.597 -.693 0 -.597 0 -.597 .15 -.693 .15|-|-
sail post-f2 sleeve-f2 O@galv-rusted|-.693 -.597 .597 0 .693 0 .693 .15 .597 .15|-.693 -.597 .597 0 .693 0 .693 .15 .597 .15|-|-
sail post-f2 channel-f2-r D@larch-weathered|-.72 -.69 .603 0 .687 0 .687 1 .603 1|-|-|-
sail post-f2 channel-f2-l D@larch-weathered|-.6 -.57 .603 0 .687 0 .687 1 .603 1|-|-|-
sail post-r3 post-r3 H@larch-weathered|.6 .69 -.69 0 -.6 0 -.6 1.1 -.66 1.1 -.69 1.07|.6 .69 -.69 0 -.6 0 -.6 1.1 -.66 1.1 -.69 1.07|-|-
sail post-f3 post-f3 H@larch-weathered|.6 .69 .6 0 .69 0 .69 1.07 .66 1.1 .6 1.1|.6 .69 .6 0 .69 0 .69 1.07 .66 1.1 .6 1.1|-|-
sail post-r3 sleeve-r3 O@galv-rusted|.597 .693 -.693 0 -.597 0 -.597 .15 -.693 .15|.597 .693 -.693 0 -.597 0 -.597 .15 -.693 .15|-|-
sail post-f3 sleeve-f3 O@galv-rusted|.597 .693 .597 0 .693 0 .693 .15 .597 .15|.597 .693 .597 0 .693 0 .693 .15 .597 .15|-|-
sail post-f3 channel-f3-r D@larch-weathered|.57 .6 .603 0 .687 0 .687 1 .603 1|-|-|-
sail post-f3 channel-f3-l D@larch-weathered|.69 .72 .603 0 .687 0 .687 1 .603 1|-|-|-
sail post-r4 post-r4 H@larch-weathered|1.89 1.98 -.69 0 -.6 0 -.6 1.1 -.66 1.1 -.69 1.07|1.89 1.98 -.69 0 -.6 0 -.6 1.1 -.66 1.1 -.69 1.07|-|-
sail post-f4 post-f4 H@larch-weathered|1.89 1.98 .6 0 .69 0 .69 1.07 .66 1.1 .6 1.1|1.89 1.98 .6 0 .69 0 .69 1.07 .66 1.1 .6 1.1|-|-
sail post-r4 sleeve-r4 O@galv-rusted|1.887 1.983 -.693 0 -.597 0 -.597 .15 -.693 .15|1.887 1.983 -.693 0 -.597 0 -.597 .15 -.693 .15|-|-
sail post-f4 sleeve-f4 O@galv-rusted|1.887 1.983 .597 0 .693 0 .693 .15 .597 .15|1.887 1.983 .597 0 .693 0 .693 .15 .597 .15|-|-
sail post-f4 channel-f4-r D@larch-weathered|1.86 1.89 .603 0 .687 0 .687 1 .603 1|-|-|-
sail wall-1 wall-1-slat-1 D@larch-rotten|-2.004 -1.98 -.69 .085 .69 .085 .69 .19 -.69 .19|-|-|-
sail wall-1 wall-1-slat-2 H@larch-weathered|-2.004 -1.98 -.69 .25 .69 .25 .69 .37 -.69 .37|-|-|-
sail wall-1 wall-1-slat-3 L@larch-weathered|-2.004 -1.98 -.69 .415 .69 .415 .69 .535 -.69 .535|-|-|-
sail wall-1 wall-1-stump-rear H@larch-weathered|-2.004 -1.98 -.69 .58 -.6 .58 -.57 .61 -.6 .64 -.56 .7 -.69 .7|-|-|-
sail wall-1 wall-1-stump-front H@larch-weathered|-2.004 -1.98 .6 .58 .69 .58 .69 .7 .57 .7 .6 .66 .56 .62|-|-|-
sail wall-1 wall-1-slat-5 C@larch-new|-2.004 -1.98 -.69 .745 .69 .745 .69 .865 -.69 .865|-|-|-
sail wall-1 wall-1-slat-6 H@larch-weathered|-2.004 -1.98 -.69 .91 .69 .91 .69 1.03 -.69 1.03|-|-|-
sail wall-1 wall-1-row-1 D@larch-rotten|-|-2.004 -1.98 -.69 .085 .69 .085 .69 .25 -.69 .25|-2.004 -1.89 -.69 0 .69 0 .69 .2 -.69 .2|-
sail wall-1 wall-1-row-2 H@larch-weathered|-|-2.004 -1.98 -.69 .31 .69 .31 .69 .53 -.69 .53|-|-
sail wall-1 wall-1-row-4 C@larch-new|-|-2.004 -1.98 -.69 .87 .69 .87 .69 1.03 -.69 1.03|-2.004 -1.89 -.6 .87 .6 .87 .6 1.03 -.6 1.03|-2.004 -1.89 -.6 .85 .6 .85 .6 1 -.6 1
sail wall-1 wall-1-comb H@larch-weathered|-|-|-2.004 -1.89 -.69 .2 .69 .2 .69 1.1 .6 1.1 .6 .87 -.6 .87 -.6 1.1 -.69 1.1|-2.004 -1.89 -.69 0 .69 0 .69 1.1 .6 1.1 .6 .85 -.6 .85 -.6 1.1 -.69 1.1
sail wall-2 wall-2-slat-1 D@larch-rotten|-.714 -.69 -.69 .085 .602 .085 .602 .19 -.69 .19|-|-|-
sail wall-2 wall-2-slat-2 H@larch-weathered|-.714 -.69 -.69 .25 .602 .25 .602 .37 -.69 .37|-|-|-
sail wall-2 wall-2-slat-3 L@larch-weathered|-.714 -.69 -.69 .415 .602 .415 .602 .535 -.69 .535|-|-|-
sail wall-2 wall-2-slat-4 H@larch-weathered|-.714 -.69 -.69 .58 .602 .58 .602 .7 -.69 .7|-|-|-
sail wall-2 wall-2-slat-5 L@larch-weathered|-.714 -.69 -.69 .745 .602 .745 .602 .865 -.69 .865|-|-|-
sail wall-2 wall-2-slat-6 H@larch-weathered|-.714 -.69 -.69 .91 .602 .91 .602 1.03 -.69 1.03|-|-|-
sail wall-2 wall-2-row-1 D@larch-rotten|-|-.714 -.69 -.69 .085 .602 .085 .602 .25 -.69 .25|-.714 -.6 -.69 0 .69 0 .69 .2 -.69 .2|-
sail wall-2 wall-2-row-2 H@larch-weathered|-|-.714 -.69 -.69 .31 .602 .31 .602 .53 -.69 .53|-|-
sail wall-2 wall-2-row-3 L@larch-weathered|-|-.714 -.69 -.69 .59 .602 .59 .602 .81 -.69 .81|-|-
sail wall-2 wall-2-row-4 H@larch-weathered|-|-.714 -.69 -.69 .87 .602 .87 .602 1.03 -.69 1.03|-|-
sail wall-2 wall-2-comb H@larch-weathered|-|-|-.714 -.6 -.69 .2 .69 .2 .69 1.1 .6 1.1 .6 1.03 -.6 1.03 -.6 1.1 -.69 1.1|-.714 -.6 -.69 0 .69 0 .69 1.1 .6 1.1 .6 1 -.6 1 -.6 1.1 -.69 1.1
sail wall-3 wall-3-slat-1 D@larch-rotten|.69 .714 -.69 .085 .602 .085 .602 .19 -.69 .19|-|-|-
sail wall-3 wall-3-slat-2 H@larch-weathered|.69 .714 -.69 .25 .602 .25 .602 .37 -.69 .37|-|-|-
sail wall-3 wall-3-slat-3 L@larch-weathered|.69 .714 -.69 .415 .602 .415 .602 .535 -.69 .535|-|-|-
sail wall-3 wall-3-slat-4 H@larch-weathered|.69 .714 -.69 .58 .602 .58 .602 .7 -.69 .7|-|-|-
sail wall-3 wall-3-slat-5 L@larch-weathered|.69 .714 -.69 .745 .602 .745 .602 .865 -.69 .865|-|-|-
sail wall-3 wall-3-slat-6 H@larch-weathered|.69 .714 -.69 .91 .602 .91 .602 1.03 -.69 1.03|-|-|-
sail wall-3 wall-3-row-1 D@larch-rotten|-|.69 .714 -.69 .085 .602 .085 .602 .25 -.69 .25|.6 .714 -.69 0 .69 0 .69 .2 -.69 .2|-
sail wall-3 wall-3-row-2 H@larch-weathered|-|.69 .714 -.69 .31 .602 .31 .602 .53 -.69 .53|-|-
sail wall-3 wall-3-row-3 L@larch-weathered|-|.69 .714 -.69 .59 .602 .59 .602 .81 -.69 .81|-|-
sail wall-3 wall-3-row-4 H@larch-weathered|-|.69 .714 -.69 .87 .602 .87 .602 1.03 -.69 1.03|-|-
sail wall-3 wall-3-comb H@larch-weathered|-|-|.6 .714 -.69 .2 .69 .2 .69 1.1 .6 1.1 .6 1.03 -.6 1.03 -.6 1.1 -.69 1.1|.6 .714 -.69 0 .69 0 .69 1.1 .6 1.1 .6 1 -.6 1 -.6 1.1 -.69 1.1
sail wall-4 wall-4-slat-1 D@larch-rotten|1.98 2.004 -.69 .085 .69 .085 .69 .19 -.69 .19|-|-|-
sail wall-4 wall-4-slat-2 H@larch-weathered|1.98 2.004 -.69 .25 .69 .25 .69 .37 -.69 .37|-|-|-
sail wall-4 wall-4-slat-3 L@larch-weathered|1.98 2.004 -.69 .415 .69 .415 .69 .535 -.69 .535|-|-|-
sail wall-4 wall-4-slat-4 H@larch-weathered|1.98 2.004 -.69 .58 .69 .58 .69 .7 -.69 .7|-|-|-
sail wall-4 wall-4-slat-5 L@larch-weathered|1.98 2.004 -.69 .745 .69 .745 .69 .865 -.69 .865|-|-|-
sail wall-4 wall-4-slat-6 H@larch-weathered|1.98 2.004 -.69 .91 .69 .91 .69 1.03 -.69 1.03|-|-|-
sail wall-4 wall-4-row-1 D@larch-rotten|-|1.98 2.004 -.69 .085 .69 .085 .69 .25 -.69 .25|1.89 2.004 -.69 0 .69 0 .69 .2 -.69 .2|-
sail wall-4 wall-4-row-2 H@larch-weathered|-|1.98 2.004 -.69 .31 .69 .31 .69 .53 -.69 .53|-|-
sail wall-4 wall-4-row-3 L@larch-weathered|-|1.98 2.004 -.69 .59 .69 .59 .69 .81 -.69 .81|-|-
sail wall-4 wall-4-row-4 H@larch-weathered|-|1.98 2.004 -.69 .87 .69 .87 .69 1.03 -.69 1.03|-|-
sail wall-4 wall-4-comb H@larch-weathered|-|-|1.89 2.004 -.69 .2 .69 .2 .69 1.1 .6 1.1 .6 1.03 -.6 1.03 -.6 1.1 -.69 1.1|1.89 2.004 -.69 0 .69 0 .69 1.1 .6 1.1 .6 1 -.6 1 -.6 1.1 -.69 1.1
sail wall-rear rear-slat-1 D@larch-rotten|-2.004 2.004 -.714 .085 -.69 .085 -.69 .19 -.714 .19|-|-|-
sail wall-rear rear-slat-2 H@larch-weathered|-2.004 2.004 -.714 .25 -.69 .25 -.69 .37 -.714 .37|-|-|-
sail wall-rear rear-slat-3 L@larch-weathered|-2.004 2.004 -.714 .415 -.69 .415 -.69 .535 -.714 .535|-|-|-
sail wall-rear rear-slat-4 H@larch-weathered|-2.004 2.004 -.714 .58 -.69 .58 -.69 .7 -.714 .7|-|-|-
sail wall-rear rear-slat-5 L@larch-weathered|-2.004 2.004 -.714 .745 -.69 .745 -.69 .865 -.714 .865|-|-|-
sail wall-rear rear-slat-6 H@larch-weathered|-2.004 2.004 -.714 .91 -.69 .91 -.69 1.03 -.714 1.03|-|-|-
sail wall-rear rear-row-1 D@larch-rotten|-|-2.004 2.004 -.714 .085 -.69 .085 -.69 .25 -.714 .25|-2.004 2.004 -.714 0 -.66 0 -.66 .2 -.714 .2|-
sail wall-rear rear-row-2 H@larch-weathered|-|-2.004 2.004 -.714 .31 -.69 .31 -.69 .53 -.714 .53|-|-
sail wall-rear rear-row-3 L@larch-weathered|-|-2.004 2.004 -.714 .59 -.69 .59 -.69 .81 -.714 .81|-|-
sail wall-rear rear-row-4 H@larch-weathered|-|-2.004 2.004 -.714 .87 -.69 .87 -.69 1.03 -.714 1.03|-|-
sail wall-rear rear-field H@larch-weathered|-|-|-2.004 2.004 -.714 .2 -.66 .2 -.66 1.03 -.714 1.03|-
sail wall-rear rear-plate D@larch-weathered|-|-|-|-2.004 2.004 -.714 0 -.639 0 -.639 1 -.714 1
cross boards-1 board-1a D@larch-rotten|-.012 .012 0 -.595 .16 -.595 .16 .595 0 .595 0 .3 .03 .27 0 .24 0 -.1 .04 -.14 0 -.18|-.012 .012 0 -.595 .16 -.595 .16 .595 0 .595 0 .3 .03 .27 0 .24 0 -.1 .04 -.14 0 -.18|-|-
cross boards-1 board-1b H@larch-weathered|-.012 .012 .16 -.595 .32 -.595 .32 .595 .16 .595|-|-|-
cross boards-1 board-1c L@larch-weathered|-.012 .012 .32 -.595 .48 -.595 .48 .595 .32 .595|-|-|-
cross boards-1 board-1d C@larch-new|-.012 .012 .48 -.595 .64 -.595 .64 .595 .48 .595|-.012 .012 .48 -.595 .64 -.595 .64 .595 .48 .595|-.025 .045 .48 -.595 .64 -.595 .64 .595 .48 .595|-
cross boards-1 board-1e L@larch-weathered|-.012 .012 .64 -.595 .8 -.595 .8 .595 .64 .595|-|-|-
cross boards-1 board-1f H@larch-weathered|-.012 .012 .8 -.595 .96 -.595 .96 .595 .8 .595|-|-|-
cross boards-1 panel-1-low H@larch-weathered|-|-.012 .012 .16 -.595 .48 -.595 .48 .595 .16 .595|-|-
cross boards-1 panel-1-top L@larch-weathered|-|-.012 .012 .64 -.595 .96 -.595 .96 .595 .64 .595|-|-
cross boards-1 panel-1 H@larch-weathered|-|-|-.025 .025 0 -.595 .96 -.595 .96 .595 0 .595|-.0375 .0375 0 -.595 .96 -.595 .96 .595 0 .595
cross boards-2 board-2a D@larch-rotten|-.012 .012 0 -.595 .16 -.595 .16 .595 0 .595 0 .45 .04 .41 0 .37 0 .05 .03 .02 0 -.01 0 -.36 .03 -.39 0 -.42|-.012 .012 0 -.595 .16 -.595 .16 .595 0 .595 0 .45 .04 .41 0 .37 0 .05 .03 .02 0 -.01 0 -.36 .03 -.39 0 -.42|-|-
cross boards-2 board-2b H@larch-weathered|-.012 .012 .16 -.595 .32 -.595 .32 .595 .16 .595|-.012 .012 .16 -.595 .32 -.595 .32 .595 .16 .595|-|-
cross boards-2 panel-2 H@larch-weathered|-|-|-.038 .012 0 -.595 .32 -.595 .32 .595 0 .595|-.063 .012 0 -.595 .32 -.595 .32 .595 0 .595
cross boards-3 board-3a D@larch-rotten|-.012 .012 0 -.595 .16 -.595 .16 .595 0 .595 0 .1 .04 .06 0 .02 0 -.3 .03 -.33 0 -.36|-.012 .012 0 -.595 .16 -.595 .16 .595 0 .595 0 .1 .04 .06 0 .02 0 -.3 .03 -.33 0 -.36|-|-
cross boards-3 board-3b H@larch-weathered|-.012 .012 .16 -.595 .32 -.595 .32 .595 .16 .595|-|-|-
cross boards-3 board-3c L@larch-weathered|-.012 .012 .32 -.595 .48 -.595 .48 .595 .32 .595|-|-|-
cross boards-3 panel-3-low H@larch-weathered|-|-.012 .012 .16 -.595 .48 -.595 .48 .595 .16 .595|-|-
cross boards-3 panel-3 H@larch-weathered|-|-|-.025 .025 0 -.595 .48 -.595 .48 .595 0 .595|-.0375 .0375 0 -.595 .48 -.595 .48 .595 0 .595
sail board-2c board-2c L@larch-weathered|-.595 .595 .633 .32 .657 .32 .657 .48 .633 .48|-.595 .595 .633 .32 .657 .32 .657 .48 .633 .48|-.595 .595 .627 .32 .657 .32 .657 .48 .627 .48|-
sail board-2c board-2c-glyph D@larch-weathered|-|-|-|-.595 .595 .582 .32 .657 .32 .657 .48 .582 .48
sail board-2d board-2d H@larch-weathered|-.595 .595 .633 .48 .657 .48 .657 .64 .633 .64|-.595 .595 .633 .48 .657 .48 .657 .64 .633 .64|-.595 .595 .627 .48 .657 .48 .657 .64 .627 .64|-
sail board-2d board-2d-glyph H@larch-weathered|-|-|-|-.595 .595 .582 .48 .657 .48 .657 .64 .582 .64
sail board-2e board-2e L@larch-weathered|-.595 .595 .633 .64 .657 .64 .657 .8 .633 .8|-.595 .595 .633 .64 .657 .64 .657 .8 .633 .8|-.595 .595 .627 .64 .657 .64 .657 .8 .627 .8|-
sail board-2e board-2e-glyph D@larch-weathered|-|-|-|-.595 .595 .582 .64 .657 .64 .657 .8 .582 .8
sail board-2f board-2f H@larch-weathered|-.595 .595 .633 .8 .657 .8 .657 .96 .633 .96|-.595 .595 .633 .8 .657 .8 .657 .96 .633 .96|-.595 .595 .627 .8 .657 .8 .657 .96 .627 .96|-
sail board-2f board-2f-glyph H@larch-weathered|-|-|-|-.595 .595 .582 .8 .657 .8 .657 .96 .582 .96
sail heap-1 heap-1-base V@green-waste|-1.98 -.714 -.69 0 .633 0 .633 .8 -.69 .8|-1.98 -.714 -.69 0 .633 0 .633 .8 -.69 .8|-|-
crystal heap-1 heap-1-crown O@green-waste|-.5 .45 .8 1.1 -1.85 -.85 .12 .2|-|-|-
sail heap-1 heap-1-top O@green-waste|-|-1.8 -.9 -.5 .8 .45 .8 .3 1 0 1.1 -.3 1.05|-|-
sail heap-1 heap-1-mass O@green-waste|-|-|-1.98 -.714 -.69 0 .633 0 .633 .8 .2 1.1 -.3 1.1 -.69 .8|-1.9 -.7 -.6 0 .6 0 .6 .8 .2 1.1 -.2 1.1 -.6 .8
sail heap-2 heap-2-base V@compost-hot|-.69 .69 -.69 0 .633 0 .633 .74 -.69 .74|-.69 .69 -.69 0 .633 0 .633 .74 -.69 .74|-.69 .69 -.69 0 .633 0 .633 .74 -.69 .74|-.6 .6 -.6 0 .582 0 .582 .75 .3 .9 -.3 .9 -.6 .75
crystal heap-2 heap-2-crown M@compost-hot|-.5 .45 .74 .94 -.55 .55 .08 .2|-|-|-
sail heap-2 heap-2-glow M@compost-hot|-|-.5 .5 -.5 .74 .45 .74 .25 .9 -.2 .94|-.45 .45 -.45 .74 .4 .74 .2 .94 -.2 .94|-
sail heap-3 heap-3-wedge D@compost-mature|.714 1.98 -.69 0 .633 0 .633 .26 .25 .36 -.2 .4 -.2 .6 -.69 .62|.714 1.98 -.69 0 .633 0 .633 .26 .25 .36 -.2 .4 -.2 .6 -.69 .62|.714 1.98 -.69 0 .633 0 .633 .26 -.2 .42 -.2 .62 -.69 .62|.7 1.9 -.6 0 .6 0 .6 .26 -.2 .45 -.6 .45
sail stack stack-board-1 D@larch-rotten|.695 1.885 .78 0 .94 0 .94 .024 .78 .024|-|-|-
sail stack stack-board-2 H@larch-weathered|.725 1.915 .8 .024 .96 .024 .96 .048 .8 .048|-|-|-
sail stack stack-board-3 L@larch-weathered|.675 1.865 .765 .048 .925 .048 .925 .072 .765 .072|-|-|-
sail stack stack-block L@larch-weathered|-|.695 1.885 .78 0 .95 0 .95 .072 .78 .072|-|-
sail stack stack-slab H@larch-weathered|-|-|.695 1.885 .78 0 .95 0 .95 .075 .78 .075|.695 1.885 .77 0 .95 0 .95 .075 .77 .075
""")
s.finish(
    ["Three used compost bays of weathered larch stand as a navy comb of slatted walls between posts; the replaced slat and board glow cyan, the hot heap wears a magenta crown.",
     "Drei gebrauchte Kompostkammern aus verwitterter Lärche stehen als marineblauer Kamm aus Lattenwänden zwischen Pfosten; die ersetzte Latte und das ersetzte Brett leuchten zyan, der heisse Haufen trägt eine Magentakrone.",
     "Three bays with fronts of different height (full, full with four loose boards, half), posts standing above the slats, the fresh heap rising over the top, the low wedge of mature compost with its spade cut and three boards laid on the ground in front of it.",
     "Drei Kammern mit verschieden hohen Fronten (voll, voll mit vier losen Brettern, halb), Pfosten über den Latten, der frische Haufen über die Oberkante, der niedrige Keil aus reifem Kompost mit Spatenstich und davor drei Bretter am Boden."],
    [["Every slat and board a plate in three navy steps, the rotten foot row in hull-deep, the bottom boards with a notched fringe; the broken slat as a gap with two splintered stumps, the fresh slat above it and the fresh board in bay 1 in cyan; posts with a 45° top and holo sleeve collars, channel battens merged into one cheek per side; heaps as prisms, the fresh and the hot one with a faceted crown crystal.",
      "Jede Latte und jedes Brett eine Platte in drei Marinestufen, die morsche Fussreihe in Rumpf-Tief, die untersten Bretter mit gekerbtem Saum; die herausgebrochene Latte als Lücke mit zwei gesplitterten Stümpfen, die frische Latte darüber und das frische Brett in Kammer 1 in Zyan; Pfosten mit 45°-Kopf und Holo-Hülsen, Führungsleisten zu einer Wange je Seite verschmolzen; Haufen als Prismen, der frische und der heisse mit facettiertem Kronenkristall.",
      "Screw heads, drying checks, chalk marks, rust streaks, twigs, fork marks, steam.",
      "Schraubenköpfe, Trockenrisse, Kreidezeichen, Rostläufe, Zweige, Gabelspuren, Dampf."],
     ["Four slat rows per wall instead of six, three on the right outer wall around the gap; fronts as bottom board and panels, the fresh board kept; heap crowns as faceted prisms; the stack as one block.",
      "Vier Lattenreihen je Wand statt sechs, drei an der rechten Aussenwand um die Lücke; Fronten als Fussbrett und Tafeln, das frische Brett bleibt; Haufenkronen als facettierte Prismen; der Stapel als ein Block.",
      "Channel battens, stumps of the broken slat, single boards of the fixed fronts.",
      "Führungsleisten, Stümpfe der gebrochenen Latte, einzelne Bretter der festen Fronten."],
     ["Each wall one comb plate 114 mm thick with its two posts as horns, over a rotten foot band; the fresh slat as cyan band of 160 mm, the fresh board standing 20 mm proud of the panel of bay 1; loose boards 30 mm; fresh heap one faceted mass, hot heap with its magenta crown.",
      "Jede Wand eine Kammplatte von 114 mm mit ihren zwei Pfosten als Hörnern über einem morschen Fussband; die frische Latte als Zyanband von 160 mm, das frische Brett 20 mm vor der Tafel von Kammer 1; lose Bretter 30 mm; frischer Haufen eine facettierte Masse, heisser Haufen mit Magentakrone.",
      "Sleeves, slat gaps, broken slat, bottom boards of the fronts.",
      "Hülsen, Lattenfugen, gebrochene Latte, Fussbretter der Fronten."],
     ["Four wall combs with post horns and a rear plate; the fresh slat as the full-length cyan band of 150 mm on the right outer wall; fronts as three panels of 75 mm, the four loose boards alternating deep and hull; three faceted heaps in holo, visor and hull-deep; the stack as one slab.",
      "Vier Wandkämme mit Pfostenhörnern und eine Rückplatte; die frische Latte als durchgehendes Zyanband von 150 mm an der rechten Aussenwand; Fronten als drei Tafeln von 75 mm, die vier losen Bretter abwechselnd tief und Rumpf; drei facettierte Haufen in Holo, Visier und Rumpf-Tief; der Stapel als eine Platte.",
      "Rotten foot rows, fresh board, magenta crown, posts as own parts.",
      "Morsche Fussreihen, frisches Brett, Magentakrone, Pfosten als eigene Teile."]])
fine_lines(s, {200: 0.1, 500: 0.05})
paint_order(s)
