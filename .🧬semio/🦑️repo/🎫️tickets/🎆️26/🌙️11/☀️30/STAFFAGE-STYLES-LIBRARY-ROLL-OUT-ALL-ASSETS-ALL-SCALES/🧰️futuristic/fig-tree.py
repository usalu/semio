"""🌿 A squat orchard fig spreads four radial scaffold limbs under scalloped leaf panels."""
from plant_studio import Plant
s=Plant("fig-tree","fig-tree-bark","fig-tree-leaf-sun")
s.cut("""
turn root-plate flange D |1 0 .41 .30 .19|1 0 .44 .32 .20|1 0 .47 .36 .22|1 0 .51 .41 .25
turn trunk stock H |1 -.18 .195 .68 .15|1 -.19 .21 .70 .16|1 -.20 .23 .72 .18|1 -.21 .25 .76 .20
turn leader-1 heart H |1 -.07 .15 1.47 .105|1 -.09 .17 1.5 .115|1 -.12 .19 1.55 .13|1 -.17 .21 1.62 .15
turn leader-2 mast H |1 -.08 .115 1.55 .074|1 -.11 .13 1.59 .085|1 -.15 .15 1.65 .10|1 -.20 .17 1.72 .12
turn leader-3 tip L |1 -.07 .084 1.35 .033|1 -.10 .096 1.40 .04|1 -.14 .11 1.45 .05|1 -.19 .13 1.53 .065
beam main-1 broad-east H |0 3.42 0 1.02 .17 .07 .11|-.03 3.46 0 1.06 .18 .08 .12|-.06 3.51 0 1.10 .20 .09 .14|-.10 3.57 0 1.17 .22 .11 .16
beam main-2 forward-bough H |0 1.69 0 2.67 .14 .065 .10|-.03 1.73 0 2.70 .16 .075 .11|-.06 1.78 0 2.74 .18 .09 .13|-.10 1.84 0 2.80 .20 .10 .15
beam main-4 west-bough H |0 3.47 0 -.49 .16 .07 .11|-.03 3.52 0 -.54 .18 .08 .12|-.06 3.58 0 -.59 .20 .09 .14|-.10 3.65 0 -.66 .23 .11 .16
beam main-5 rear-bough L |0 1.63 0 -2.80 .14 .06 .10|-.02 1.67 0 -2.84 .16 .07 .12|-.06 1.73 0 -2.89 .18 .08 .14|-.10 1.81 0 -2.95 .21 .10 .16
sail fol-main-1 east-palm O |.15 1.91 1.36 2.41 2.31 2.22 3.69 2.74 3.12 3.16 2.47 2.94 1.91 3.09|.11 1.95 1.29 2.39 2.28 2.17 3.73 2.75 3.16 3.21 2.45 2.98 1.85 3.13|.07 2.01 1.20 2.36 2.24 2.11 3.73 2.77 3.20 3.27 2.43 3.02 1.77 3.18|.01 2.09 1.10 2.31 2.20 2.02 3.81 2.80 3.25 3.36 2.4 3.08 1.65 3.24
sail fol-main-4 west-palm V |-1.36 .44 -3.79 2.65 -2.92 2.12 -2.03 2.38 -1.60 2.91 -2.25 3.20 -2.87 2.99 -3.27 3.12|-1.41 .49 -3.77 2.66 -2.94 2.07 -1.97 2.33 -1.53 2.93 -2.22 3.25 -2.87 3.03 -3.29 3.16|-1.46 .55 -3.84 2.67 -2.97 2.01 -1.90 2.27 -1.44 2.95 -2.18 3.32 -2.88 3.08 -3.32 3.21|-1.54 .63 -3.90 2.70 -3 1.94 -1.81 2.19 -1.33 2.98 -2.13 3.41 -2.89 3.15 -3.35 3.28
crystal fol-main-2 front-palm O |-.05 2.02 2.02 3.36 1.54 3.67 .44 .19|-.11 2.08 1.98 3.41 1.49 3.61 .49 .21|-.19 2.16 1.92 3.49 1.42 3.67 .55 .23|-.29 2.26 1.84 3.58 1.32 3.68 .62 .25
crystal fol-main-5 back-palm V |-1.40 .62 2.08 3.41 -3.76 -1.65 .45 .18|-1.46 .69 2.04 3.47 -3.68 -1.59 .50 .20|-1.54 .77 1.98 3.55 -3.73 -1.51 .56 .23|-1.64 .87 1.90 3.65 -3.79 -1.42 .62 .25
crystal fol-riser-1 mid-east O |.63 2.65 2.69 4.77 .11 2.03 .58 .18|.58 2.70 2.63 4.82 .06 2.09 .64 .20|.52 2.77 2.55 4.89 -.01 2.16 .70 .23|.42 2.86 2.46 4.98 -.11 2.25 .79 .25
crystal fol-riser-3 mid-west V |-2.57 -.56 2.75 4.94 -.15 1.84 .61 .18|-2.62 -.50 2.69 4.99 -.20 1.89 .67 .20|-2.70 -.43 2.62 5.06 -.27 1.96 .74 .22|-2.79 -.33 2.52 5.15 -.36 2.05 .83 .25
crystal fol-riser-5 mid-back O |-.82 1.12 2.83 4.84 -2.81 -.64 .58 .19|-.87 1.18 2.77 4.90 -2.86 -.59 .65 .21|-.94 1.26 2.70 4.97 -2.92 -.52 .72 .23|-
crystal fol-upper-2 upper-cup O |-2.01 .41 4.12 5.68 .09 1.56 .49 .19|-2.06 .47 4.05 5.68 .05 1.61 .54 .21|-2.13 .54 3.96 5.71 -.01 1.69 .60 .23|-2.22 .63 3.85 5.75 -.10 1.79 .69 .26
turn trunk graft C |1 .23 .175 .29 .172|1 .20 .19 .29 .187|1 .16 .21 .30 .208|-
""")
s.finish(["A squat orchard fig spreads four radial scaffold limbs under scalloped leaf panels.","Ein gedrungener Feigenbaum spreizt vier radiale Gerüstäste unter geschweiften Blattplatten.","The widest leaves sit low around the open stem, beneath a smaller offset upper cup.","Die breitesten Blätter liegen tief um den freien Stamm unter einer kleineren versetzten oberen Schale."],[["Separate lobed outer plates and a fine root collar.","Getrennte gelappte Außenplatten und feiner Wurzelring.","Fig seeds.","Feigensamen."],["The long outer limbs hold the leaf fans apart.","Lange Außenäste trennen die Blattfächer.","Minor leaf veins.","Feine Blattadern."],["Four enlarged lower palms ring the crown.","Vier vergrößerte untere Fächer umgeben die Krone.","Individual fruit stalks.","Einzelne Fruchtstiele."],["Four scaffold beams support the low crown.","Vier Gerüstäste tragen die niedrige Krone.","Rear upper leaf panel and collar.","Hintere obere Blattplatte und Ring."]])
