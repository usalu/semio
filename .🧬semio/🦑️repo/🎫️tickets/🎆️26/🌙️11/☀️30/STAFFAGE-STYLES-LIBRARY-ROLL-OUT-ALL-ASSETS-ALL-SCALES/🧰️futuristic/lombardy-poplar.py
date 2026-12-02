"""🌿 A Lombardy poplar draws rising lance-shaped leaves tightly around a tall segmented spindle."""
from plant_studio import Plant
s=Plant("lombardy-poplar","poplar-bark","poplar-leaf")
s.cut("""
turn root-plate buttress D |.89 0 1.39 .30 1.02 .83 .52|.91 0 1.42 .36 1.05 .88 .55|.94 0 1.46 .44 1.08 .95 .59|.98 0 1.51 .55 1.13 1.05 .65
turn trunk-1 shaft H |1 -.18 .52 2.45 .38 6.01 .29|1 -.21 .55 2.53 .41 6.09 .31|1 -.25 .59 2.64 .45 6.20 .35|1 -.30 .64 2.79 .50 6.34 .40
turn trunk-2 lower-bundle V |.94 -2.72 .36 -.78 1.13 2.49 1.41 6.24 1.20|.96 -2.82 .41 -.83 1.17 2.52 1.44 6.38 1.24|.98 -2.96 .47 -.90 1.23 2.58 1.48 6.56 1.29|1 -3.13 .54 -1.02 1.30 2.68 1.53 6.80 1.35
turn trunk-3 upper-bundle O |.97 -1.67 1.10 .65 1.36 4.12 1.30 8.29 .83|.98 -1.77 1.14 .60 1.40 4.18 1.34 8.44 .87|1 -1.91 1.19 .51 1.45 4.27 1.40 8.63 .93|1.02 -2.10 1.25 .39 1.51 4.39 1.47 8.86 1.00
turn trunk-4 crown V |.98 -.88 .84 .98 1.04 3.40 .87 5.84 .37|1 -1 .89 .92 1.08 3.45 .91 5.98 .41|1.02 -1.15 .95 .84 1.13 3.54 .96 6.15 .46|1.04 -1.36 1.02 .73 1.20 3.66 1.03 6.37 .53
turn fol-top tip C |.96 -.35 .29 .64 .42 1.69 .27 2.80 .035|.98 -.43 .33 .59 .45 1.65 .30 2.80 .044|1 -.54 .38 .53 .49 1.59 .34 2.80 .056|1.02 -.68 .44 .44 .55 1.51 .40 2.80 .072
turn fol-1e eastern-lance O |.88 -1.17 .19 .42 .65 1.88 .69 3.36 .080|.89 -1.24 .22 .39 .68 1.82 .72 3.44 .095|.91 -1.34 .26 .34 .72 1.75 .75 3.56 .115|.93 -1.47 .31 .27 .76 1.66 .79 3.73 .140
turn fol-1w western-lance V |.90 -1.18 .19 .42 .68 1.84 .69 3.53 .085|.91 -1.26 .23 .39 .71 1.79 .72 3.62 .10|.93 -1.36 .27 .34 .75 1.72 .75 3.74 .12|.95 -1.50 .32 .27 .80 1.63 .79 3.91 .15
turn fol-1n forward-lance O |1.06 -1.09 .18 .66 .58 1.83 .61 3.12 .080|1.07 -1.17 .21 .63 .61 1.78 .64 3.21 .095|1.09 -1.27 .25 .58 .64 1.71 .67 3.33 .115|1.11 -1.41 .30 .51 .69 1.62 .71 3.49 .14
turn fol-1s rear-lance V |1.05 -1.10 .19 .60 .57 1.73 .60 3.25 .081|1.06 -1.18 .22 .57 .60 1.68 .63 3.34 .097|1.08 -1.28 .26 .52 .64 1.61 .66 3.47 .12|1.10 -1.42 .31 .45 .68 1.52 .70 3.63 .145
turn fol-2e twisting-leaf O |.9 -1.10 .18 .49 .57 1.92 .51 3.38 .06|.92 -1.18 .21 .46 .60 1.86 .55 3.47 .08|.94 -1.28 .25 .42 .64 1.79 .60 3.59 .10|-
turn fol-3w high-west V |.91 -1.0 .15 .46 .49 1.58 .45 3.12 .06|.93 -1.08 .18 .43 .53 1.52 .49 3.21 .08|.95 -1.18 .22 .38 .58 1.44 .54 3.34 .10|-
turn fol-4s high-east O |.92 -.91 .13 .43 .45 1.42 .40 2.70 .05|.94 -.99 .16 .40 .49 1.36 .44 2.79 .07|-|-
""")
s.finish(["A Lombardy poplar draws rising lance-shaped leaves tightly around a tall segmented spindle.","Eine Pyramidenpappel trägt aufsteigende lanzettförmige Blätter eng um eine hohe gegliederte Spindel.","Four outward lower lances give way to a narrowing column and a fine tip.","Vier auswärts gerichtete untere Lanzen gehen in eine schmale Säule mit feiner Spitze über."],[["Seven lateral lances and a glowing leader.","Sieben Seitenlanzen und leuchtender Leittrieb.","Individual leaf stems.","Einzelne Blattstiele."],["Three upper lances climb the central sheaf.","Drei obere Lanzen steigen am Mittelbündel auf.","Fine bark seams.","Feine Borkennähte."],["The four low lance forms anchor the silhouette.","Vier tiefe Lanzen bestimmen den Umriss.","Upper east lance.","Obere Ostlanze."],["Four outer lances merge into the column above.","Vier Außenlanzen gehen oben in die Säule über.","Three smaller upper lances.","Drei kleine obere Lanzen."]])
