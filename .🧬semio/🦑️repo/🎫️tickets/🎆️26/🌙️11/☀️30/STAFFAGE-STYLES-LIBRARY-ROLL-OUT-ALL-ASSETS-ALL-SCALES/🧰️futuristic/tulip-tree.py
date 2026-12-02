"""🌿 A straight clear trunk carries the elongated crown of a tulip tree with a bright terminal bud."""
from plant_studio import Plant
s=Plant("tulip-tree","tulip-bark","tulip-leaf-shade")
s.cut("""
turn root-plate flare D |.91 0 1.37 .33 .81 .69 .48|.93 0 1.47 .38 .88 .76 .54|.96 0 1.60 .45 .98 .86 .62|1 0 1.77 .54 1.11 .99 .73
turn trunk stock H |1 -.13 .51 3.34 .44 6.69 .36|1 -.18 .55 3.47 .48 6.85 .40|1 -.25 .61 3.65 .54 7.07 .46|1 -.35 .69 3.89 .62 7.36 .54
turn ld1 wood-line L |1 -.21 .37 5.86 .28 12.35 .15|1 -.27 .41 5.99 .32 12.52 .18|1 -.35 .47 6.17 .37 12.75 .23|1 -.46 .55 6.41 .44 13.06 .30
turn l1-a low-east H |1 -.17 .27 4.52 .12|1 -.23 .30 4.64 .14|1 -.31 .35 4.81 .17|1 -.42 .41 5.04 .21
turn l2-a low-west H |1 -.17 .26 4.85 .11|1 -.23 .29 4.98 .13|1 -.31 .34 5.16 .16|1 -.42 .40 5.40 .20
crystal ld1 lower-east O |.78 6.35 7.16 12.94 -.64 4.00 1.44 .15|.68 6.43 7.08 13.05 -.74 4.10 1.54 .17|.54 6.54 6.97 13.20 -.88 4.24 1.67 .20|.35 6.69 6.82 13.40 -1.07 4.43 1.84 .23
crystal ld1 lower-west V |-6.59 -.77 8.67 14.29 -.46 4.19 1.56 .15|-6.59 -.67 8.59 14.40 -.56 4.29 1.66 .17|-6.59 -.53 8.48 14.55 -.70 4.43 1.79 .20|-6.60 -.34 8.33 14.75 -.89 4.62 1.96 .23
crystal ld2 far-lobe O |-1.23 4.50 10.02 16.77 -6.72 -.79 1.72 .16|-1.33 4.60 9.94 16.88 -6.72 -.69 1.83 .18|-1.47 4.74 9.83 17.03 -6.72 -.55 1.97 .21|-1.66 4.93 9.68 17.23 -6.74 -.36 2.15 .24
crystal ld2 near-lobe V |-1.71 3.89 11.61 18.33 .81 7.12 1.63 .16|-1.81 3.99 11.53 18.44 .71 7.12 1.74 .18|-1.95 4.13 11.42 18.59 .57 7.12 1.88 .21|-2.14 4.32 11.27 18.79 .38 7.14 2.06 .24
crystal ld2 broad-east O |.29 6.92 14.33 21.98 -3.27 3.17 1.87 .15|.19 6.92 14.25 22.09 -3.37 3.27 1.99 .17|.05 6.92 14.14 22.24 -3.51 3.41 2.14 .20|-.14 6.92 13.99 22.44 -3.70 3.60 2.34 .23
crystal ld2 broad-west V |-6.50 .74 13.10 21.43 -4.73 2.88 1.95 .16|-6.52 .84 13.02 21.54 -4.83 2.98 2.07 .18|-6.54 .98 12.91 21.69 -4.97 3.12 2.22 .21|-6.57 1.17 12.76 21.89 -5.16 3.31 2.42 .24
turn ld3 high-crown O |.87 .68 3.97 2.69 4.25 6.18 3.21 9.04 1.52|.89 .53 4.10 2.61 4.37 6.26 3.33 9.20 1.61|.92 .33 4.27 2.50 4.53 6.37 3.49 9.41 1.74|.96 .06 4.49 2.35 4.74 6.52 3.70 9.69 1.92
crystal fol-top terminal C@tulip-leaf-sun |-1.22 1.34 27.81 30.31 -1.23 1.26 .74 .15|-1.32 1.44 27.73 30.31 -1.33 1.36 .82 .17|-1.46 1.58 27.62 30.31 -1.47 1.50 .93 .20|-1.65 1.77 27.47 30.32 -1.66 1.69 1.08 .23
""")
s.finish(["A straight clear trunk carries the elongated crown of a tulip tree with a bright terminal bud.","Ein gerader freier Stamm trägt die langgestreckte Krone eines Tulpenbaums mit heller Endknospe.","The canopy begins above seven metres and narrows to a thirty-metre tip.","Die Krone setzt oberhalb von sieben Metern an und läuft in einer dreißig Meter hohen Spitze aus."],[["Separated low boughs and tall narrowing crown.","Getrennte Unteräste und hohe schmale Krone.","Individual four-lobed leaves.","Einzelne vierlappige Blätter."],["Large stepped leaf banks surround the shaft.","Große gestufte Laubgruppen umgeben den Schaft.","Bark fissures.","Borkenrisse."],["Two broad middle lobes support the taper.","Zwei breite Mittellappen tragen die Verjüngung.","Fine flower parts.","Feine Blütenteile."],["Long central shaft under a high crown cap.","Langer Mittelschaft unter einer hohen Kronenkappe.","Fine branching.","Feine Verzweigung."]])
