"""🌿 A broad English oak extends four low load-bearing limbs below a tiered crown of smoky glass."""
from plant_studio import Plant
s=Plant("english-oak","oak-bark","oak-leaf-sun")
s.cut("""
turn root-plate flange D |.91 .00 1.94 .24 1.72 .86 .76|.92 .00 2 .29 1.67 .90 .78|.94 .00 2.06 .34 1.62 .94 .80|.97 .00 2.12 .40 1.57 1.00 .82
turn trunk stock H |1 -.32 .78 1.33 .61 3.11 .47|1 -.34 .80 1.39 .64 3.14 .49|1 -.36 .83 1.46 .66 3.18 .51|1 -.38 .86 1.55 .68 3.24 .54
turn trunk-upper fork-stock L |.95 -.12 .50 1.67 .40 2.95 .32|.97 -.15 .52 1.72 .42 3 .34|.99 -.19 .55 1.79 .44 3.06 .36|1 -.24 .58 1.88 .46 3.13 .38
turn leader keel H |.96 -.16 .35 2.54 .25|.98 -.20 .37 2.59 .27|1 -.25 .39 2.65 .29|1 -.32 .42 2.72 .31
turn leader-top crest-spine L |1 -.13 .27 3.20 .18 6.04 .064|1 -.18 .29 3.29 .19 6.12 .072|1 -.24 .31 3.39 .20 6.20 .081|1 -.30 .34 3.50 .22 6.33 .093
turn limb-w-low west-elbow H |.89 -.18 .55 3.03 .34 4.86 .22|.92 -.23 .58 3.10 .36 4.93 .24|.96 -.29 .62 3.20 .38 5.03 .26|1 -.37 .66 3.31 .41 5.15 .29
turn limb-e-low east-elbow H |.87 -.17 .51 2.99 .32 4.80 .21|.91 -.22 .55 3.06 .34 4.89 .23|.95 -.28 .59 3.15 .36 4.99 .25|1 -.36 .64 3.25 .39 5.12 .28
turn limb-n-low north-elbow H |.87 -.14 .48 2.63 .30 4.22 .19|.90 -.19 .52 2.70 .32 4.31 .21|.94 -.25 .56 2.79 .34 4.42 .24|.98 -.32 .60 2.89 .37 4.55 .27
turn limb-s-low south-elbow L |.88 -.15 .47 2.80 .31 4.48 .20|.91 -.20 .51 2.87 .33 4.57 .22|.95 -.27 .55 2.96 .35 4.68 .24|.99 -.33 .60 3.07 .38 4.82 .27
crystal br-w-low low-west V |-9.69 -3.32 4.78 8.78 -2.52 4.88 1.23 .15|-9.69 -3.21 4.67 8.88 -2.58 4.93 1.37 .17|-9.69 -3.09 4.55 9.02 -2.65 5.00 1.51 .20|-9.69 -2.94 4.42 9.18 -2.74 5.10 1.70 .23
crystal br-e-low low-east O |3.06 9.16 5.22 9.06 -4.19 2.46 1.18 .17|2.97 9.16 5.12 9.16 -4.25 2.53 1.31 .19|2.84 9.16 4.99 9.30 -4.33 2.62 1.46 .21|2.70 9.16 4.85 9.48 -4.44 2.73 1.63 .24
crystal br-s-low low-back V |-5.55 -.52 5.83 9.78 -7.71 -2.06 1.21 .17|-5.62 -.45 5.73 9.88 -7.71 -1.99 1.35 .19|-5.71 -.36 5.61 10.02 -7.71 -1.90 1.50 .21|-5.83 -.24 5.46 10.20 -7.67 -1.79 1.69 .24
crystal br-n-low low-front O |-.78 5.22 5.64 9.57 3.53 8.17 1.19 .16|-.86 5.30 5.52 9.66 3.45 8.17 1.34 .18|-.95 5.41 5.39 9.81 3.35 8.17 1.48 .20|-1.07 5.54 5.22 10 3.22 8.20 1.68 .23
crystal br-w-mid mid-west O |-7.59 -2.63 8.21 12.63 -5.46 -1.30 1.14 .18|-7.66 -2.55 8.08 12.74 -5.52 -1.21 1.28 .20|-7.74 -2.43 7.94 12.88 -5.60 -1.11 1.42 .22|-7.85 -2.29 7.78 13.04 -5.69 -.98 1.58 .25
crystal br-e-mid mid-east V |2.91 7.04 8.69 12.84 .64 5.70 1.13 .16|2.82 7.13 8.56 12.94 .57 5.78 1.26 .18|2.71 7.23 8.42 13.08 .48 5.88 1.40 .21|2.57 7.35 8.25 13.24 .36 6.01 1.57 .24
crystal br-nw-mid rising-front O |-5.21 -1.52 9.28 13.43 2.68 6.82 .99 .19|-5.28 -1.45 9.16 13.55 2.58 6.91 1.12 .21|-5.38 -1.33 9.02 13.70 2.45 7.01 1.25 .23|-
crystal br-se-mid rising-back V |.42 4.99 9.60 13.75 -6.63 -2.72 1.02 .17|.35 5.08 9.47 13.88 -6.72 -2.63 1.15 .19|.25 5.18 9.32 14.03 -6.83 -2.52 1.30 .22|-
crystal fol-leader-w high-west V |-6.12 -2.03 11.88 16.61 -.90 2.80 1.06 .17|-6.20 -1.94 11.75 16.70 -.98 2.90 1.19 .19|-6.29 -1.83 11.61 16.80 -1.09 3.02 1.34 .22|-6.40 -1.69 11.44 16.94 -1.22 3.18 1.51 .25
crystal fol-leader-e high-east O |2.68 5.88 12.11 16.88 -1.35 2.20 .96 .17|2.59 5.97 11.98 16.96 -1.42 2.29 1.08 .19|2.47 6.07 11.83 17.05 -1.50 2.41 1.20 .22|2.32 6.22 11.67 17.16 -1.63 2.56 1.34 .25
crystal fol-top crest O |-2.33 2.44 13.34 17.30 -2.29 2.63 1.06 .16|-2.41 2.53 13.23 17.30 -2.38 2.72 1.21 .18|-2.51 2.64 13.08 17.30 -2.49 2.84 1.37 .20|-2.64 2.77 12.91 17.33 -2.62 2.99 1.54 .23
turn limb-w-low lit-fork C |1 .61 .51 .77 .49|1 .54 .55 .77 .53|1 .45 .60 .78 .57|-
""")
s.finish(["A broad English oak extends four low load-bearing limbs below a tiered crown of smoky glass.","Eine ausladende Stieleiche streckt vier tiefe Tragäste unter einer gestuften Krone aus Rauchglas aus.","The long horizontal lower reaches spread farther than the high crown above a short thick trunk.","Die langen waagerechten unteren Äste reichen weiter als die hohe Krone über einem kurzen kräftigen Stamm."],[["Four elbows and two oblique secondary boughs separate the crown.","Vier Astknicke und zwei schräge Seitenäste gliedern die Krone.","Individual acorns.","Einzelne Eicheln."],["The broad lower boughs sit below shorter high limbs.","Breite untere Äste liegen unter kürzeren Hochästen.","Individual leaf lobes.","Einzelne Blattlappen."],["Broader panels rest above the four low elbows.","Breitere Platten sitzen über vier tiefen Astknicken.","Outer twig forks.","Äußere Zweiggabeln."],["Four low glass masses support the central crest and high shoulders.","Vier tiefe Glasmassen tragen den Mittelwipfel und die hohen Schultern.","Two interior oblique groups and fork light.","Zwei innere Schräggruppen und Gabellicht."]])
