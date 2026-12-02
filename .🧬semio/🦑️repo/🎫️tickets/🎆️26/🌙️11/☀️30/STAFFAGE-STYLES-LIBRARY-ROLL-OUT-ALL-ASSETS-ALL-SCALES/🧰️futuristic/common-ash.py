"""🌿 A broad ash crown splits into three rising holographic leaders above a bare lower pylon."""
from plant_studio import Plant
s=Plant("common-ash","ash-bark","ash-leaf-sun")
s.cut("""
sail root-plate flared-foot D |-.66 .67 -.69 0 .70 0 .54 .18 .27 .45 -.26 .45 -.52 .23|-.67 .68 -.70 0 .71 0 .54 .20 .28 .46 -.27 .46 -.52 .25|-.68 .69 -.71 0 .72 0 .54 .23 .29 .47 -.28 .47 -.52 .28|-.69 .70 -.72 0 .73 0 .54 .27 .30 .48 -.29 .48 -.52 .31
turn trunk central-column H |1 -.18 .49 .66 .44 5.12 .31|1 -.18 .50 .74 .43 5.13 .32|1 -.18 .51 .86 .42 5.14 .33|1 -.18 .52 1.01 .41 5.15 .34
turn s1 first-bifurcation H |1 -.08 .31 4.52 .24|1 -.09 .32 4.54 .25|1 -.10 .33 4.56 .26|1 -.11 .34 4.59 .27
turn trunk collar C |1 2.45 .37 2.52 .43 2.71 .43 2.78 .37|1 2.39 .38 2.48 .45 2.77 .45 2.86 .38|1 2.31 .39 2.43 .47 2.84 .47 2.96 .39|1 2.22 .40 2.37 .50 2.93 .50 3.08 .40
beam lead-a central-leader H |0 6.15 0 .59 .24 .14 .18|0 6.17 0 .59 .26 .15 .19|0 6.19 0 .59 .28 .17 .21|0 6.22 0 .59 .31 .19 .23
beam lead-b west-leader D |0 5.46 0 .99 .23 .13 .17|0 5.48 0 .99 .25 .14 .18|0 5.50 0 .99 .27 .16 .20|0 5.53 0 .99 .30 .18 .22
beam lead-c back-leader H |0 4.80 0 -1.84 .22 .12 .16|0 4.82 0 -1.84 .24 .13 .17|0 4.84 0 -1.84 .26 .15 .19|0 4.87 0 -1.84 .29 .17 .21
beam t1-1 near-fork H |0 2.20 0 2.65 .19 .1 .14|0 2.22 0 2.65 .20 .11 .15|0 2.24 0 2.65 .22 .13 .17|0 2.27 0 2.65 .24 .15 .19
beam t1-2 west-fork H |0 3.63 0 -.48 .20 .11 .15|0 3.65 0 -.48 .21 .12 .16|0 3.67 0 -.48 .23 .14 .18|0 3.70 0 -.48 .25 .16 .20
beam t1-3 back-fork D |0 2.52 0 -2.30 .18 .10 .13|0 2.54 0 -2.30 .19 .11 .14|0 2.56 0 -2.30 .21 .13 .16|-
crystal t1-2-b hanging-west V |-8.31 -2.04 7.30 13.41 -3.09 3.80 1.62 .20|-8.32 -1.97 7.20 13.50 -3.14 3.85 1.76 .22|-8.31 -1.87 7.06 13.62 -3.21 3.92 1.91 .24|-8.30 -1.74 6.89 13.77 -3.31 4.02 2.09 .26
crystal t1-3-b hanging-back V |-.96 3.98 7.79 11.69 -6.48 -2.03 1.12 .18|-1.02 4.03 7.70 11.78 -6.51 -1.96 1.24 .20|-1.10 4.09 7.58 11.90 -6.55 -1.87 1.37 .22|-
crystal t2-1-b broad-near O |-6.97 .92 8.11 15.41 1.92 7.02 1.79 .21|-7.04 .98 8.00 15.51 1.86 7.03 1.93 .23|-7.11 1.07 7.86 15.64 1.78 7.02 2.08 .25|-7.19 1.19 7.69 15.81 1.68 7.02 2.25 .27
crystal t2-3-b broad-east O |2.31 7.44 7.70 15.20 -3.91 3.81 1.48 .19|2.23 7.45 7.61 15.30 -3.99 3.88 1.60 .21|2.13 7.45 7.49 15.43 -4.10 3.97 1.74 .23|2.00 7.45 7.34 15.60 -4.24 4.09 1.90 .25
crystal t2-2-b low-back O |-6.40 .05 8.24 15.11 -7.29 -1.66 1.54 .20|-6.46 .12 8.15 15.21 -7.32 -1.59 1.67 .22|-6.54 .22 8.03 15.34 -7.35 -1.50 1.82 .24|-6.64 .35 7.88 15.50 -7.39 -1.39 1.98 .26
crystal lead-a-1 high-front V |-.43 5.69 13.32 19.46 -.17 6.12 1.34 .21|-.49 5.75 13.21 19.56 -.24 6.17 1.47 .23|-.58 5.83 13.07 19.69 -.34 6.24 1.62 .25|-
crystal lead-a-2 high-east O |1.31 6.92 15.10 22.97 -4.73 3.56 1.53 .19|1.22 6.98 14.99 23.07 -4.80 3.62 1.68 .21|1.10 7.06 14.85 23.19 -4.89 3.70 1.84 .23|.94 7.17 14.67 23.34 -5.01 3.81 2.02 .25
crystal lead-b-1 high-west V |-8.23 -1.10 13.10 19.38 -5.02 4.18 1.66 .20|-8.26 -1.00 12.98 19.49 -5.09 4.25 1.81 .22|-8.28 -.87 12.83 19.64 -5.18 4.35 1.98 .24|-8.29 -.70 12.65 19.81 -5.30 4.48 2.16 .26
crystal lead-b-3 west-crown O |-7.12 -2.48 17.30 24.36 -3.38 5.10 1.38 .20|-7.17 -2.41 17.20 24.45 -3.44 5.17 1.52 .22|-7.23 -2.32 17.08 24.55 -3.52 5.26 1.67 .24|-7.30 -2.20 16.92 24.69 -3.63 5.38 1.84 .26
crystal lead-c-3 back-crown V |-1.15 4.04 15.54 24.43 -7.40 -2.19 1.48 .19|-1.22 4.11 15.44 24.52 -7.39 -2.12 1.62 .21|-1.31 4.20 15.30 24.65 -7.40 -2.03 1.78 .23|-1.43 4.31 15.13 24.80 -7.39 -1.92 1.96 .25
crystal lead-a-b tallest-crown O |-.88 4.42 20.60 25.60 -1.13 2.17 1.20 .19|-.96 4.49 20.50 25.60 -1.19 2.24 1.33 .21|-1.07 4.58 20.36 25.60 -1.28 2.34 1.48 .23|-1.21 4.69 20.18 25.61 -1.39 2.47 1.64 .25
crystal lead-b-2 loose-front O |-3.8 -.42 19.60 22.70 4.27 6.90 .79 .18|-3.86 -.35 19.54 22.77 4.20 6.95 .87 .20|-|-
""")
s.finish(["A broad ash crown splits into three rising holographic leaders above a bare lower pylon.","Eine breite Eschenkrone gabelt sich über einem freien unteren Pylon in drei aufsteigende holografische Leittriebe.","The lowest wide branches spread well below the three separate high crown tips.","Die tiefsten breiten Äste setzen deutlich unter den drei getrennten Kronenspitzen an."],[["Separate outer fragments and fork arms.","Getrennte Außensplitter und Gabelarme.","Small ash keys.","Kleine Eschenfrüchte."],["The three leaders rise between broad lower clusters.","Drei Leittriebe steigen zwischen breiten unteren Gruppen auf.","Fine branch joints.","Feine Astgelenke."],["The three terminal clusters stay distinct.","Die drei Endgruppen bleiben getrennt.","Loose forward shard.","Freier vorderer Splitter."],["The main fork and upper leaders define the crown.","Hauptgabel und obere Leittriebe kennzeichnen die Krone.","Two interior masses.","Zwei innere Massen."]])
