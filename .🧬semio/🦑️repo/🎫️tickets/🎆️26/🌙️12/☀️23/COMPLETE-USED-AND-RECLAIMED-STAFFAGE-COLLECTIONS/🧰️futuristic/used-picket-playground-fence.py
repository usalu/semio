"""🚧 A greyed picket fence with a self-closing gate stands on four sunk footings: one replacement picket glows cyan in the comb, the latch is magenta.

See ../styles-brief.md and ../style-notes-futuristic.md.
"""
import sys
from pathlib import Path
K = next(p for p in Path(__file__).resolve().parents if (p / "slot.py").is_file())
sys.path.insert(0, str(K.parents[2] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️futuristic"))
from plant_studio import Plant
from fine_lines import fine_lines
from paint_order import paint_order

s = Plant("used-picket-playground-fence", "pine-weathered", "pine-fresh", "🧱️components")
s.cut("""
sail footing-1 footing-1 D@concrete-weathered|-.15 .15 -3.285 0 -2.985 0 -2.985 -.77 -3.015 -.8 -3.255 -.8 -3.285 -.77|-.15 .15 -3.285 0 -2.985 0 -2.985 -.76 -3.025 -.8 -3.245 -.8 -3.285 -.76|-.15 .15 -3.285 0 -2.985 0 -2.985 -.74 -3.045 -.8 -3.225 -.8 -3.285 -.74|-.15 .15 -3.285 0 -2.985 0 -2.985 -.7 -3.085 -.8 -3.185 -.8 -3.285 -.7
sail footing-2 footing-2 D@concrete-weathered|-.15 .15 -.695 0 -.395 0 -.395 -.77 -.425 -.8 -.665 -.8 -.695 -.77|-.15 .15 -.695 0 -.395 0 -.395 -.76 -.435 -.8 -.655 -.8 -.695 -.76|-.15 .15 -.695 0 -.395 0 -.395 -.74 -.455 -.8 -.635 -.8 -.695 -.74|-.15 .15 -.695 0 -.395 0 -.395 -.7 -.495 -.8 -.595 -.8 -.695 -.7
sail footing-3 footing-3 D@concrete-weathered|-.15 .15 .395 0 .695 0 .695 -.77 .665 -.8 .425 -.8 .395 -.77|-.15 .15 .395 0 .695 0 .695 -.76 .655 -.8 .435 -.8 .395 -.76|-.15 .15 .395 0 .695 0 .695 -.74 .635 -.8 .455 -.8 .395 -.74|-.15 .15 .395 0 .695 0 .695 -.7 .595 -.8 .495 -.8 .395 -.7
sail footing-4 footing-4 D@concrete-weathered|-.15 .15 2.985 0 3.285 0 3.285 -.77 3.255 -.8 3.015 -.8 2.985 -.77|-.15 .15 2.985 0 3.285 0 3.285 -.76 3.245 -.8 3.025 -.8 2.985 -.76|-.15 .15 2.985 0 3.285 0 3.285 -.74 3.225 -.8 3.045 -.8 2.985 -.74|-.15 .15 2.985 0 3.285 0 3.285 -.7 3.185 -.8 3.085 -.8 2.985 -.7
sail footing-1 shoe-1 O@zinc-weathered|-.052 .052 -3.165 0 -3.105 0 -3.105 .23 -3.115 .24 -3.155 .24 -3.165 .23|-|-|-
sail footing-2 shoe-2 O@zinc-weathered|-.052 .052 -.575 0 -.515 0 -.515 .23 -.525 .24 -.565 .24 -.575 .23|-|-|-
sail footing-3 shoe-3 O@zinc-weathered|-.052 .052 .515 0 .575 0 .575 .23 .565 .24 .525 .24 .515 .23|-|-|-
sail footing-4 shoe-4 O@zinc-weathered|-.052 .052 3.105 0 3.165 0 3.165 .23 3.155 .24 3.115 .24 3.105 .23|-|-|-
sail post-1 post-1 H|-.045 .045 -3.18 .05 -3.09 .05 -3.09 1.02 -3.12 1.05 -3.15 1.05 -3.18 1.02|-.045 .045 -3.18 0 -3.09 0 -3.09 1.02 -3.12 1.05 -3.15 1.05 -3.18 1.02|-.05 .05 -3.185 0 -3.085 0 -3.085 1.05 -3.185 1.05|-
sail post-2 post-2 H|-.045 .045 -.59 .05 -.5 .05 -.5 1.02 -.53 1.05 -.56 1.05 -.59 1.02|-.045 .045 -.59 0 -.5 0 -.5 1.02 -.53 1.05 -.56 1.05 -.59 1.02|-.05 .05 -.595 0 -.495 0 -.495 1.05 -.595 1.05|-
sail post-3 post-3 H|-.045 .045 .5 .05 .59 .05 .59 1.02 .56 1.05 .53 1.05 .5 1.02|-.045 .045 .5 0 .59 0 .59 1.02 .56 1.05 .53 1.05 .5 1.02|-.05 .05 .495 0 .595 0 .595 1.05 .495 1.05|-
sail post-4 post-4 H|-.045 .045 3.09 .05 3.18 .05 3.18 1.02 3.15 1.05 3.12 1.05 3.09 1.02|-.045 .045 3.09 0 3.18 0 3.18 1.02 3.15 1.05 3.12 1.05 3.09 1.02|-.05 .05 3.085 0 3.185 0 3.185 1.05 3.085 1.05|-
sail field-a rail-a-lower D|-.015 .025 -3.09 .265 -.59 .265 -.59 .335 -3.09 .335|-.015 .025 -3.09 .265 -.59 .265 -.59 .335 -3.09 .335|-|-
sail field-a rail-a-upper D|-.015 .025 -3.09 .765 -.59 .765 -.59 .835 -3.09 .835|-.015 .025 -3.09 .765 -.59 .765 -.59 .835 -3.09 .835|-.01 .03 -3.09 .76 -.59 .76 -.59 .84 -3.09 .84|-
sail field-b rail-b-lower D|-.015 .025 .59 .265 3.09 .265 3.09 .335 .59 .335|-.015 .025 .59 .265 3.09 .265 3.09 .335 .59 .335|-|-
sail field-b rail-b-upper D|-.015 .025 .59 .765 3.09 .765 3.09 .835 .59 .835|-.015 .025 .59 .765 3.09 .765 3.09 .835 .59 .835|-.01 .03 .59 .76 3.09 .76 3.09 .84 .59 .84|-
sail pickets-a picket-a01 L|-.035 -.015 -3.0615 .05 -2.9815 .05 -2.9815 .97 -3.0115 1 -3.0315 1 -3.0615 .97|-|-|-
sail pickets-a picket-a02 L|-.035 -.015 -2.9225 .05 -2.8425 .05 -2.8425 .97 -2.8725 1 -2.8925 1 -2.9225 .97|-|-|-
sail pickets-a picket-a03 L|-.035 -.015 -2.7835 .05 -2.7035 .05 -2.7035 .97 -2.7335 1 -2.7535 1 -2.7835 .97|-|-|-
sail pickets-a picket-a04 L|-.035 -.015 -2.6445 .05 -2.5645 .05 -2.5645 .97 -2.5945 1 -2.6145 1 -2.6445 .97|-|-|-
sail pickets-a picket-a05 L|-.035 -.015 -2.5055 .05 -2.4255 .05 -2.4255 .97 -2.4555 1 -2.4755 1 -2.5055 .97|-|-|-
sail pickets-a picket-a06 L|-.035 -.015 -2.3665 .05 -2.2865 .05 -2.2865 .97 -2.3165 1 -2.3365 1 -2.3665 .97|-|-|-
sail pickets-a picket-a07 L|-.035 -.015 -2.2275 .05 -2.1475 .05 -2.1475 .97 -2.1775 1 -2.1975 1 -2.2275 .97|-|-|-
sail pickets-a picket-a08 L|-.035 -.015 -2.0885 .05 -2.0085 .05 -2.0085 .97 -2.0385 1 -2.0585 1 -2.0885 .97|-|-|-
sail pickets-a picket-a09 L|-.035 -.015 -1.9495 .05 -1.8695 .05 -1.8695 .97 -1.8995 1 -1.9195 1 -1.9495 .97|-|-|-
sail pickets-a picket-a10 L|-.035 -.015 -1.8105 .05 -1.7305 .05 -1.7305 .97 -1.7605 1 -1.7805 1 -1.8105 .97|-|-|-
sail pickets-a picket-fresh C|-.035 -.015 -1.6715 .05 -1.5915 .05 -1.5915 .97 -1.6215 1 -1.6415 1 -1.6715 .97|-|-|-
sail pickets-a picket-a12 L|-.035 -.015 -1.5325 .05 -1.4525 .05 -1.4525 .97 -1.4825 1 -1.5025 1 -1.5325 .97|-|-|-
sail pickets-a picket-a13 L|-.035 -.015 -1.3935 .05 -1.3135 .05 -1.3135 .97 -1.3435 1 -1.3635 1 -1.3935 .97|-|-|-
sail pickets-a picket-a14 L|-.035 -.015 -1.2545 .05 -1.1745 .05 -1.1745 .97 -1.2045 1 -1.2245 1 -1.2545 .97|-|-|-
sail pickets-a picket-a15 L|-.035 -.015 -1.1155 .05 -1.0355 .05 -1.0355 .97 -1.0655 1 -1.0855 1 -1.1155 .97|-|-|-
sail pickets-a picket-a16 L|-.035 -.015 -.9765 .05 -.8965 .05 -.8965 .97 -.9265 1 -.9465 1 -.9765 .97|-|-|-
sail pickets-a picket-a17 L|-.035 -.015 -.8375 .05 -.7575 .05 -.7575 .97 -.7875 1 -.8075 1 -.8375 .97|-|-|-
sail pickets-a picket-a18 L|-.035 -.015 -.6985 .05 -.6185 .05 -.6185 .97 -.6485 1 -.6685 1 -.6985 .97|-|-|-
sail pickets-b picket-b01 L|-.035 -.015 .6185 .05 .6985 .05 .6985 .97 .6685 1 .6485 1 .6185 .97|-|-|-
sail pickets-b picket-b02 L|-.035 -.015 .7575 .05 .8375 .05 .8375 .97 .8075 1 .7875 1 .7575 .97|-|-|-
sail pickets-b picket-b03 L|-.035 -.015 .8965 .05 .9765 .05 .9765 .97 .9465 1 .9265 1 .8965 .97|-|-|-
sail pickets-b picket-b04 L|-.035 -.015 1.0355 .05 1.1155 .05 1.1155 .97 1.0855 1 1.0655 1 1.0355 .97|-|-|-
sail pickets-b picket-b05 L|-.035 -.015 1.1745 .05 1.2545 .05 1.2545 .97 1.2245 1 1.2045 1 1.1745 .97|-|-|-
sail pickets-b picket-b06 L|-.035 -.015 1.3135 .05 1.3935 .05 1.3935 .97 1.3635 1 1.3435 1 1.3135 .97|-|-|-
sail pickets-b picket-chipped L|-.035 -.015 1.4525 .05 1.5325 .05 1.5325 .89 1.4725 .95 1.4525 .95|-|-|-
sail pickets-b picket-b08 L|-.035 -.015 1.5915 .05 1.6715 .05 1.6715 .97 1.6415 1 1.6215 1 1.5915 .97|-|-|-
sail pickets-b picket-b09 L|-.035 -.015 1.7305 .05 1.8105 .05 1.8105 .97 1.7805 1 1.7605 1 1.7305 .97|-|-|-
sail pickets-b picket-b10 L|-.035 -.015 1.8695 .05 1.9495 .05 1.9495 .97 1.9195 1 1.8995 1 1.8695 .97|-|-|-
sail pickets-b picket-b11 L|-.035 -.015 2.0085 .05 2.0885 .05 2.0885 .97 2.0585 1 2.0385 1 2.0085 .97|-|-|-
sail pickets-b picket-b12 L|-.035 -.015 2.1475 .05 2.2275 .05 2.2275 .97 2.1975 1 2.1775 1 2.1475 .97|-|-|-
sail pickets-b picket-b13 L|-.035 -.015 2.2865 .05 2.3665 .05 2.3665 .97 2.3365 1 2.3165 1 2.2865 .97|-|-|-
sail pickets-b picket-leaning L|-.035 -.015 2.4255 .05 2.5055 .05 2.5305 .97 2.5005 1 2.4805 1 2.4505 .97|-|-|-
sail pickets-b picket-b15 L|-.035 -.015 2.5645 .05 2.6445 .05 2.6445 .97 2.6145 1 2.5945 1 2.5645 .97|-|-|-
sail pickets-b picket-b16 L|-.035 -.015 2.7035 .05 2.7835 .05 2.7835 .97 2.7535 1 2.7335 1 2.7035 .97|-|-|-
sail pickets-b picket-b17 L|-.035 -.015 2.8425 .05 2.9225 .05 2.9225 .97 2.8925 1 2.8725 1 2.8425 .97|-|-|-
sail pickets-b picket-b18 L|-.035 -.015 2.9815 .05 3.0615 .05 3.0615 .97 3.0315 1 3.0115 1 2.9815 .97|-|-|-
sail pickets-a algae-1 O@pine-weathered|-.037 -.035 -3.0615 .05 -2.9815 .05 -2.9815 .12 -3.0015 .14 -3.0615 .14|-|-|-
sail pickets-a algae-2 O@pine-weathered|-.037 -.035 -2.9225 .05 -2.8425 .05 -2.8425 .1 -2.8625 .12 -2.9225 .12|-|-|-
sail pickets-a algae-3 O@pine-weathered|-.037 -.035 -2.7835 .05 -2.7035 .05 -2.7035 .08 -2.7235 .1 -2.7835 .1|-|-|-
sail pickets-a pale-a01 L|-|-.04 -.015 -3.06 .05 -2.94 .05 -2.94 .96 -2.98 1 -3.02 1 -3.06 .96|-|-
sail pickets-a pale-a02 L|-|-.04 -.015 -2.8022 .05 -2.6822 .05 -2.6822 .96 -2.7222 1 -2.7622 1 -2.8022 .96|-|-
sail pickets-a pale-a03 L|-|-.04 -.015 -2.5444 .05 -2.4244 .05 -2.4244 .96 -2.4644 1 -2.5044 1 -2.5444 .96|-|-
sail pickets-a pale-a04 L|-|-.04 -.015 -2.2866 .05 -2.1666 .05 -2.1666 .96 -2.2066 1 -2.2466 1 -2.2866 .96|-|-
sail pickets-a pale-a05 L|-|-.04 -.015 -2.0288 .05 -1.9088 .05 -1.9088 .96 -1.9488 1 -1.9888 1 -2.0288 .96|-|-
sail pickets-a pale-fresh C|-|-.04 -.015 -1.771 .05 -1.651 .05 -1.651 .96 -1.691 1 -1.731 1 -1.771 .96|-|-
sail pickets-a pale-a07 L|-|-.04 -.015 -1.5132 .05 -1.3932 .05 -1.3932 .96 -1.4332 1 -1.4732 1 -1.5132 .96|-|-
sail pickets-a pale-a08 L|-|-.04 -.015 -1.2554 .05 -1.1354 .05 -1.1354 .96 -1.1754 1 -1.2154 1 -1.2554 .96|-|-
sail pickets-a pale-a09 L|-|-.04 -.015 -.9976 .05 -.8776 .05 -.8776 .96 -.9176 1 -.9576 1 -.9976 .96|-|-
sail pickets-a pale-a10 L|-|-.04 -.015 -.7398 .05 -.6198 .05 -.6198 .96 -.6598 1 -.6998 1 -.7398 .96|-|-
sail pickets-b pale-b01 L|-|-.04 -.015 .62 .05 .74 .05 .74 .96 .7 1 .66 1 .62 .96|-|-
sail pickets-b pale-b02 L|-|-.04 -.015 .8778 .05 .9978 .05 .9978 .96 .9578 1 .9178 1 .8778 .96|-|-
sail pickets-b pale-b03 L|-|-.04 -.015 1.1356 .05 1.2556 .05 1.2556 .96 1.2156 1 1.1756 1 1.1356 .96|-|-
sail pickets-b pale-chipped L|-|-.04 -.015 1.3934 .05 1.5134 .05 1.5134 .86 1.4234 .95 1.3934 .95|-|-
sail pickets-b pale-b05 L|-|-.04 -.015 1.6512 .05 1.7712 .05 1.7712 .96 1.7312 1 1.6912 1 1.6512 .96|-|-
sail pickets-b pale-b06 L|-|-.04 -.015 1.909 .05 2.029 .05 2.029 .96 1.989 1 1.949 1 1.909 .96|-|-
sail pickets-b pale-b07 L|-|-.04 -.015 2.1668 .05 2.2868 .05 2.2868 .96 2.2468 1 2.2068 1 2.1668 .96|-|-
sail pickets-b pale-b08 L|-|-.04 -.015 2.4246 .05 2.5446 .05 2.5446 .96 2.5046 1 2.4646 1 2.4246 .96|-|-
sail pickets-b pale-b09 L|-|-.04 -.015 2.6824 .05 2.8024 .05 2.8024 .96 2.7624 1 2.7224 1 2.6824 .96|-|-
sail pickets-b pale-b10 L|-|-.04 -.015 2.9402 .05 3.0602 .05 3.0602 .96 3.0202 1 2.9802 1 2.9402 .96|-|-
sail pickets-a comb-a L|-|-|-.04 -.01 -3.07 .34 -3.07 .96 -3.03 1 -2.95 1 -2.91 .96 -2.91 .34 -2.7414 .34 -2.7414 .96 -2.7014 1 -2.6214 1 -2.5814 .96 -2.5814 .34 -2.4128 .34 -2.4128 .96 -2.3728 1 -2.2928 1 -2.2528 .96 -2.2528 .34 -2.0842 .34 -2.0842 .96 -2.0442 1 -1.9642 1 -1.9242 .96 -1.9242 .34 -1.427 .34 -1.427 .96 -1.387 1 -1.307 1 -1.267 .96 -1.267 .34 -1.0984 .34 -1.0984 .96 -1.0584 1 -.9784 1 -.9384 .96 -.9384 .34 -.7698 .34 -.7698 .96 -.7298 1 -.6498 1 -.6098 .96 -.6098 .34 -.6098 .26 -.6098 .05 -.7698 .05 -.7698 .26 -.9384 .26 -.9384 .05 -1.0984 .05 -1.0984 .26 -1.267 .26 -1.267 .05 -1.427 .05 -1.427 .26 -1.9242 .26 -1.9242 .05 -2.0842 .05 -2.0842 .26 -2.2528 .26 -2.2528 .05 -2.4128 .05 -2.4128 .26 -2.5814 .26 -2.5814 .05 -2.7414 .05 -2.7414 .26 -2.91 .26 -2.91 .05 -3.07 .05 -3.07 .26|-
sail pickets-a comb-fresh C|-|-|-.05 -.01 -1.7556 .05 -1.5956 .05 -1.5956 .96 -1.6356 1 -1.7156 1 -1.7556 .96|-.0625 .0625 -1.9405 .05 -1.7405 .05 -1.7405 1 -1.9405 1
sail pickets-b comb-b L|-|-|-.04 -.01 .63 .34 .63 .96 .67 1 .75 1 .79 .96 .79 .34 .9586 .34 .9586 .96 .9986 1 1.0786 1 1.1186 .96 1.1186 .34 1.2872 .34 1.2872 .94 1.4472 .78 1.4472 .34 1.6158 .34 1.6158 .96 1.6558 1 1.7358 1 1.7758 .96 1.7758 .34 1.9444 .34 1.9444 .96 1.9844 1 2.0644 1 2.1044 .96 2.1044 .34 2.273 .34 2.273 .96 2.313 1 2.393 1 2.433 .96 2.433 .34 2.6016 .34 2.6016 .96 2.6416 1 2.7216 1 2.7616 .96 2.7616 .34 2.9302 .34 2.9302 .96 2.9702 1 3.0502 1 3.0902 .96 3.0902 .34 3.0902 .26 3.0902 .05 2.9302 .05 2.9302 .26 2.7616 .26 2.7616 .05 2.6016 .05 2.6016 .26 2.433 .26 2.433 .05 2.273 .05 2.273 .26 2.1044 .26 2.1044 .05 1.9444 .05 1.9444 .26 1.7758 .26 1.7758 .05 1.6158 .05 1.6158 .26 1.4472 .26 1.4472 .05 1.2872 .05 1.2872 .26 1.1186 .26 1.1186 .05 .9586 .05 .9586 .26 .79 .26 .79 .05 .63 .05 .63 .26|-
sail field-a palisade-a H|-|-|-|-.05 .05 -3.1975 .4 -3.1975 1.05 -3.0725 1.05 -3.0725 .4 -2.8285 .4 -2.8285 1 -2.6285 1 -2.6285 .4 -2.3845 .4 -2.3845 1 -2.1845 1 -2.1845 .4 -1.4965 .4 -1.4965 1 -1.2965 1 -1.2965 .4 -1.0525 .4 -1.0525 1 -.8525 1 -.8525 .4 -.6075 .4 -.6075 1.05 -.4825 1.05 -.4825 .4 -.4825 .25 -.4825 0 -.6075 0 -.6075 .25 -.8525 .25 -.8525 .05 -1.0525 .05 -1.0525 .25 -1.2965 .25 -1.2965 .05 -1.4965 .05 -1.4965 .25 -2.1845 .25 -2.1845 .05 -2.3845 .05 -2.3845 .25 -2.6285 .25 -2.6285 .05 -2.8285 .05 -2.8285 .25 -3.0725 .25 -3.0725 0 -3.1975 0 -3.1975 .25
sail field-b palisade-b H|-|-|-|-.05 .05 .4825 .4 .4825 1.05 .6075 1.05 .6075 .4 .8525 .4 .8525 1 1.0525 1 1.0525 .4 1.2965 .4 1.2965 1 1.4965 1 1.4965 .4 1.7405 .4 1.7405 1 1.9405 1 1.9405 .4 2.1845 .4 2.1845 1 2.3845 1 2.3845 .4 2.6285 .4 2.6285 1 2.8285 1 2.8285 .4 3.0725 .4 3.0725 1.05 3.1975 1.05 3.1975 .4 3.1975 .25 3.1975 0 3.0725 0 3.0725 .25 2.8285 .25 2.8285 .05 2.6285 .05 2.6285 .25 2.3845 .25 2.3845 .05 2.1845 .05 2.1845 .25 1.9405 .25 1.9405 .05 1.7405 .05 1.7405 .25 1.4965 .25 1.4965 .05 1.2965 .05 1.2965 .25 1.0525 .25 1.0525 .05 .8525 .05 .8525 .25 .6075 .25 .6075 0 .4825 0 .4825 .25
sail gate gate-rail-lower D|-.015 .025 -.485 .265 .485 .265 .485 .335 -.485 .335|-.015 .025 -.485 .265 .485 .265 .485 .335 -.485 .335|-|-
sail gate gate-rail-upper D|-.015 .025 -.485 .765 .485 .765 .485 .835 -.485 .835|-.015 .025 -.485 .765 .485 .765 .485 .835 -.485 .835|-.01 .03 -.485 .76 .485 .76 .485 .84 -.485 .84|-
sail gate gate-brace H|-.015 .025 -.485 .335 -.34 .335 .485 .765 .34 .765|-.015 .025 -.485 .335 -.34 .335 .485 .765 .34 .765|-.01 .03 -.485 .34 -.31 .34 .485 .76 .31 .76|-
sail gate-pickets gate-picket-1 L|-.035 -.015 -.457 .05 -.377 .05 -.377 .97 -.407 1 -.427 1 -.457 .97|-|-|-
sail gate-pickets gate-picket-2 L|-.035 -.015 -.3193 .05 -.2393 .05 -.2393 .97 -.2693 1 -.2893 1 -.3193 .97|-|-|-
sail gate-pickets gate-picket-3 L|-.035 -.015 -.1816 .05 -.1016 .05 -.1016 .97 -.1316 1 -.1516 1 -.1816 .97|-|-|-
sail gate-pickets gate-picket-4 L|-.035 -.015 -.0439 .05 .0361 .05 .0361 .97 .0061 1 -.0139 1 -.0439 .97|-|-|-
sail gate-pickets gate-picket-5 L|-.035 -.015 .0938 .05 .1738 .05 .1738 .97 .1438 1 .1238 1 .0938 .97|-|-|-
sail gate-pickets gate-picket-6 L|-.035 -.015 .2315 .05 .3115 .05 .3115 .97 .2815 1 .2615 1 .2315 .97|-|-|-
sail gate-pickets gate-picket-7 L|-.035 -.015 .3692 .05 .4492 .05 .4492 .97 .4192 1 .3992 1 .3692 .97|-|-|-
sail gate-pickets gate-pale-1 L|-|-.04 -.015 -.455 .05 -.335 .05 -.335 .96 -.375 1 -.415 1 -.455 .96|-|-
sail gate-pickets gate-pale-2 L|-|-.04 -.015 -.1917 .05 -.0717 .05 -.0717 .96 -.1117 1 -.1517 1 -.1917 .96|-|-
sail gate-pickets gate-pale-3 L|-|-.04 -.015 .0716 .05 .1916 .05 .1916 .96 .1516 1 .1116 1 .0716 .96|-|-
sail gate-pickets gate-pale-4 L|-|-.04 -.015 .3349 .05 .4549 .05 .4549 .96 .4149 1 .3749 1 .3349 .96|-|-
sail gate-pickets gate-comb L|-|-|-.04 -.01 -.465 .34 -.465 .96 -.425 1 -.345 1 -.305 .96 -.305 .34 -.08 .34 -.08 .96 -.04 1 .04 1 .08 .96 .08 .34 .305 .34 .305 .96 .345 1 .425 1 .465 .96 .465 .34 .465 .26 .465 .05 .305 .05 .305 .26 .08 .26 .08 .05 -.08 .05 -.08 .26 -.305 .26 -.305 .05 -.465 .05 -.465 .26|-.0375 .0375 -.4825 .4 -.4825 1 -.2825 1 -.2825 .4 -.1 .4 -.1 1 .1 1 .1 .4 .2825 .4 .2825 1 .4825 1 .4825 .4 .4825 .25 .4825 .05 .2825 .05 .2825 .25 .1 .25 .1 .05 -.1 .05 -.1 .25 -.2825 .25 -.2825 .05 -.4825 .05 -.4825 .25
sail gate strap-lower O@zinc-weathered|-.043 -.035 -.501 .24 -.477 .24 -.477 .28 -.22 .28 -.2 .3 -.22 .32 -.477 .32 -.477 .36 -.501 .36|-.06 -.04 -.505 .24 -.47 .24 -.47 .27 -.2 .27 -.17 .3 -.2 .33 -.47 .33 -.47 .36 -.505 .36|-|-
sail gate strap-upper O@zinc-weathered|-.043 -.035 -.501 .74 -.477 .74 -.477 .78 -.22 .78 -.2 .8 -.22 .82 -.477 .82 -.477 .86 -.501 .86|-.06 -.04 -.505 .74 -.47 .74 -.47 .77 -.2 .77 -.17 .8 -.2 .83 -.47 .83 -.47 .86 -.505 .86|-|-
sail gate latch M@zinc-weathered|-.055 -.035 .385 .76 .478 .76 .488 .77 .488 .81 .478 .82 .385 .82|-.06 -.04 .365 .75 .488 .75 .488 .83 .365 .83|-.08 -.04 .365 .74 .485 .74 .485 .86 .365 .86|-
""")
s.finish(
    ["A greyed playground picket fence with a self-closing gate; the one replacement picket is the cyan light in a comb of pale chamfered blades.",
     "Ein vergrauter Spielplatz-Lattenzaun mit selbstschliessendem Tor; die eine Ersatzlatte ist das zyanblaue Licht in einem Kamm heller gefaster Klingen.",
     "Two 2.5 m fields and a 1 m gate between four posts whose chamfered heads stand 50 mm above the comb, on footings sunk 0.8 m; the latch is magenta.",
     "Zwei Felder von 2,5 m und ein Tor von 1 m zwischen vier Pfosten, deren gefaste Köpfe 50 mm über dem Kamm stehen, auf 0,8 m tiefen Fundamenten; die Falle ist magenta."],
    [["Round picket heads cut to 45° facets, gabled post heads chamfered; the chipped head is a 45° cut, the picket hanging askew a sheared blade, algae three holo plates on the first feet; H-anchors as holo shoes, strap and barrel of each hinge one holo plate.",
      "Runde Lattenköpfe als 45°-Facetten, Giebelköpfe der Pfosten gefast; der abgesplitterte Kopf ist ein 45°-Schnitt, die schief hängende Latte eine gescherte Klinge, Algen drei Holo-Platten an den ersten Füssen; H-Anker als Holo-Schuhe, Band und Rolle jedes Scharniers eine Holo-Platte.",
      "Screws, pintle plates, latch keeper, drying checks, kick scuffs, rust runs, sticker residue.",
      "Schrauben, Kloben-Platten, Schliessblech, Trockenrisse, Trittspuren, Rostläufer, Kleberreste."],
     ["Rows typified to ten pales of 120 mm per field and four on the gate; posts stand on the footings; straps 60 mm and latch 80 mm high, 20 mm proud.",
      "Reihen typisiert auf zehn Latten von 120 mm je Feld und vier am Tor; Pfosten stehen auf den Fundamenten; Bänder 60 mm und Falle 80 mm hoch, 20 mm vorstehend.",
      "Post shoes, algae, the picket hanging askew.",
      "Pfostenschuhe, Algen, die schief hängende Latte."],
     ["Each row is one comb of eight teeth of 160 mm joined by the lower rail, the fresh pale standing free in its gap; upper rails behind, square posts of 100 mm, gate as a comb of three teeth with brace; latch as a magenta node of 120 mm.",
      "Jede Reihe ist ein Kamm aus acht Zähnen von 160 mm, verbunden durch den unteren Riegel, die frische Latte frei in ihrer Lücke; obere Riegel dahinter, quadratische Pfosten von 100 mm, Tor als Kamm aus drei Zähnen mit Strebe; Falle als Magenta-Knoten von 120 mm.",
      "Lower rails as parts of their own, strap hinges, post head chamfers.",
      "Untere Riegel als eigene Teile, Scharnierbänder, Fasen der Pfostenköpfe."],
     ["Each field is one palisade plate: its two posts widened to 125 mm and four or five pales of 200 mm on a band of 150 mm; the fresh pale is the full-height cyan band of 200 mm; the gate is a comb of three teeth.",
      "Jedes Feld ist eine Palisadenplatte: seine zwei Pfosten auf 125 mm verbreitert und vier oder fünf Latten von 200 mm auf einem Band von 150 mm; die frische Latte ist das raumhohe Zyanband von 200 mm; das Tor ist ein Kamm aus drei Zähnen.",
      "Upper rails, brace, latch, chipped head, every fitting.",
      "Obere Riegel, Strebe, Falle, abgesplitterter Kopf, alle Beschläge."]])
fine_lines(s, {200: 0.1, 500: 0.05})
paint_order(s)
