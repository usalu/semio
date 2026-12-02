"""🌿 Faceted rose heads sit at the ends of arching canes around one taller central bloom."""
from plant_studio import Plant
s=Plant("shrub-rose","rose-cane","rose-leaf")
s.cut("""
turn cane-c-1 stock H |1 .003 .046 .38 .036 1.12 .016|1 .004 .051 .40 .040 1.15 .020|1 .005 .058 .43 .046 1.19 .026|1 .006 .067 .47 .054 1.24 .033
crystal cane-6-2 left-leaves V |-.80 -.12 .36 1.01 -.36 -.02 .17 .15|-.81 -.10 .34 1.03 -.38 0 .19 .17|-.82 -.08 .31 1.06 -.41 .03 .21 .20|-.82 -.05 .27 1.10 -.45 .07 .24 .23
crystal cane-10-2 right-leaves O |.11 .78 .35 1.00 -.36 -.02 .17 .15|.09 .79 .33 1.02 -.38 0 .19 .17|.07 .80 .30 1.05 -.41 .03 .21 .20|.04 .81 .26 1.09 -.45 .07 .24 .23
crystal cane-3-2 front-leaves O |-.25 .30 .26 .98 .13 .80 .17 .14|-.27 .32 .24 1 .11 .81 .19 .17|-.30 .35 .21 1.03 .08 .82 .21 .20|-.34 .39 .17 1.07 .04 .82 .24 .23
crystal cane-8-2 back-leaves V |-.30 .22 .28 1.03 -.82 -.13 .18 .14|-.32 .24 .26 1.05 -.83 -.11 .20 .17|-.35 .27 .23 1.08 -.84 -.08 .22 .20|-.39 .31 .19 1.12 -.84 -.04 .25 .23
crystal cane-c-3 crown-rose M@rose-petal |-.05 .32 1.12 1.50 -.18 .18 .11 .17|-.065 .335 1.10 1.50 -.195 .195 .12 .19|-.085 .355 1.07 1.50 -.215 .215 .14 .22|-.11 .38 1.03 1.50 -.24 .24 .16 .25
crystal cane-6-3 west-rose M@rose-petal |-.84 -.48 .87 1.16 -.36 -.07 .099 .17|-.842 -.46 .85 1.18 -.38 -.05 .11 .19|-.842 -.44 .82 1.21 -.41 -.02 .13 .22|-.837 -.41 .78 1.25 -.45 .02 .15 .25
crystal cane-10-3 east-rose M@rose-petal |.46 .819 .85 1.13 -.34 -.05 .096 .17|.44 .818 .83 1.15 -.36 -.03 .11 .19|.42 .817 .80 1.18 -.39 0 .13 .22|.39 .822 .76 1.22 -.43 .04 .15 .25
crystal cane-3-3 front-bud O@rose-petal |-.13 .13 .85 1.14 .53 .835 .082 .16|-.145 .145 .83 1.16 .51 .835 .094 .18|-.165 .165 .80 1.19 .48 .835 .11 .21|-.19 .19 .76 1.23 .44 .835 .13 .24
crystal cane-8-3 back-bud M@rose-petal |-.13 .13 .89 1.17 -.851 -.55 .082 .16|-.145 .145 .87 1.19 -.851 -.53 .094 .18|-.165 .165 .84 1.22 -.851 -.50 .11 .21|-.19 .19 .80 1.26 -.852 -.46 .13 .24
sail cane-c-2 inner-leaf O |-.12 .14 -.21 .55 .08 .42 .28 .77 .09 1.20 -.14 1.07|-.14 .16 -.23 .53 .09 .40 .30 .77 .10 1.22 -.16 1.09|-.17 .19 -.26 .50 .10 .37 .33 .77 .11 1.25 -.19 1.12|-.21 .23 -.30 .46 .12 .33 .37 .77 .13 1.29 -.23 1.16
""")
s.finish(["Faceted rose heads sit at the ends of arching canes around one taller central bloom.","Kantige Rosenköpfe sitzen an den Enden gebogener Triebe um eine höhere Mittelblüte.","The central bloom reaches one and a half metres, with side flowers spreading roughly the same width.","Die Mittelblüte erreicht anderthalb Meter, die Seitenblüten spannen etwa dieselbe Breite."],[["Four side buds cluster round the central flower.","Vier Seitenknospen stehen um die Mittelblüte.","Individual stamens.","Einzelne Staubblätter."],["Angular flower heads separate from cooler leaves.","Kantige Blütenköpfe heben sich vom kühleren Laub ab.","Prickles.","Stacheln."],["Five flower masses span the leaf cushion.","Fünf Blütenmassen überspannen das Laubpolster.","Leaf serrations.","Blattsägezähne."],["A high central flower crowns a low broad ring.","Eine hohe Mittelblüte krönt einen niedrigen breiten Ring.","Fine petal edges.","Feine Blütenblattränder."]])
