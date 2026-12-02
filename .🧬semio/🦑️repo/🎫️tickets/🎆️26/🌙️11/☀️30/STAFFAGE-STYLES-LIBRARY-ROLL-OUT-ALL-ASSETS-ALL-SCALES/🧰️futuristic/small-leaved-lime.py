"""🌿 A dense domed lime crown narrows to a luminous tip above a low trunk sprout."""
from plant_studio import Plant
s=Plant("small-leaved-lime","lime-bark","lime-leaf-shade")
s.cut("""
turn root-plate flare D |.89 0 .99 .33 .59 .64 .35|.91 0 1.05 .38 .63 .70 .39|.94 0 1.13 .45 .69 .78 .44|.98 0 1.23 .54 .77 .89 .51
turn trunk stock H |1 -.18 .37 .78 .28 2.37 .21|1 -.21 .40 .84 .31 2.45 .24|1 -.25 .44 .92 .35 2.56 .27|1 -.30 .49 1.02 .4 2.70 .32
turn ld1 low-leader L |1 -.13 .23 3.40 .13|1 -.18 .26 3.52 .15|1 -.24 .30 3.68 .18|1 -.32 .35 3.89 .22
crystal fol-epi-w coppice V@lime-leaf-epicormic |-.58 .22 .24 1.61 -.40 .51 .23 .16|-.63 .27 .21 1.66 -.45 .56 .26 .18|-.69 .33 .17 1.73 -.51 .62 .30 .21|-.77 .41 .12 1.82 -.59 .70 .35 .24
crystal ld1 low-west O |-4.42 -.38 2.74 6.62 -2.42 2.45 1.03 .16|-4.44 -.31 2.68 6.70 -2.49 2.52 1.11 .18|-4.46 -.22 2.60 6.81 -2.58 2.61 1.21 .21|-4.48 -.10 2.49 6.96 -2.70 2.73 1.34 .24
crystal ld1 low-east V |.32 4.42 2.98 6.93 -2.43 2.34 1.08 .16|.25 4.43 2.92 7.01 -2.50 2.41 1.16 .18|.16 4.43 2.84 7.12 -2.59 2.50 1.26 .21|.04 4.42 2.73 7.27 -2.71 2.62 1.39 .24
crystal ld2 fore-bank O |-2.49 2.71 3.40 8.53 1.10 4.37 1.12 .16|-2.56 2.78 3.34 8.61 1.03 4.37 1.20 .18|-2.65 2.87 3.26 8.72 .94 4.37 1.30 .21|-2.77 2.99 3.15 8.87 .82 4.35 1.43 .24
crystal ld2 rear-bank V |-2.51 2.37 3.56 8.78 -4.42 -.88 1.14 .16|-2.58 2.44 3.50 8.86 -4.42 -.81 1.22 .18|-2.67 2.53 3.42 8.97 -4.42 -.72 1.32 .21|-2.79 2.65 3.31 9.12 -4.42 -.60 1.45 .24
crystal ld3 upper-west V |-4.52 .48 6.74 11.59 -2.70 2.61 1.35 .15|-4.52 .55 6.68 11.67 -2.77 2.68 1.44 .17|-4.52 .64 6.60 11.78 -2.86 2.77 1.55 .20|-4.52 .76 6.49 11.93 -2.98 2.89 1.69 .23
crystal ld3 upper-east O |-.51 4.43 7.01 11.98 -2.88 2.70 1.38 .15|-.58 4.43 6.95 12.06 -2.95 2.77 1.47 .17|-.67 4.43 6.87 12.17 -3.04 2.86 1.58 .20|-.79 4.42 6.76 12.32 -3.16 2.98 1.72 .23
crystal ld4 summit O@lime-leaf-sun |-2.84 2.88 10.77 13.79 -2.69 2.72 .92 .16|-2.91 2.95 10.71 13.85 -2.76 2.79 1.00 .18|-3 3.04 10.63 13.94 -2.85 2.88 1.10 .21|-3.12 3.16 10.52 14.06 -2.97 3 1.23 .24
crystal fol-top crest C@lime-leaf-sun |-1.11 1.02 12.58 14.40 -1.14 1.30 .58 .16|-1.17 1.08 12.53 14.40 -1.20 1.36 .64 .18|-1.25 1.16 12.46 14.40 -1.28 1.44 .72 .21|-1.36 1.27 12.37 14.37 -1.39 1.55 .82 .24
""")
s.finish(["A dense domed lime crown narrows to a luminous tip above a low trunk sprout.","Eine dichte gewölbte Lindenkrone verjüngt sich über einem tiefen Stammtrieb zu einer Lichtspitze.","The nine-metre crown spans either side of a short lower trunk and reaches fourteen metres high.","Die neun Meter breite Krone greift beidseits eines kurzen Unterstamms aus und erreicht vierzehn Meter Höhe."],[["Low coppice and overlapping banks of leaves.","Tiefer Stocktrieb und überlappende Laubgruppen.","Individual heart-shaped leaves.","Einzelne herzförmige Blätter."],["Shaded lower lobes support the tapering summit.","Beschattete untere Lappen tragen die schmalere Spitze.","Twig buds.","Zweigknospen."],["A sprout marks the base of the stepped canopy.","Ein Trieb markiert den Fuß der gestuften Krone.","Fine branch collars.","Feine Astkragen."],["Wide lower crown and bright terminal cap.","Breite Unterkrone und helle Endkappe.","Leaf serrations.","Blattsägezähne."]])
