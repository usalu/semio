"""🌿 Widely spaced needle shelves make an irregular parasol above the long bare Scots pine trunk."""
from plant_studio import Plant
s=Plant("scots-pine","pine-bark-lower","pine-needles-shade")
s.cut("""
turn root-plate flare D |1 0 .66 .42 .32|1 0 .70 .49 .36|1 0 .76 .58 .41|1 0 .85 .70 .48
turn trunk-1 lower-mast H |1 -.08 .34 7.19 .24|1 -.13 .38 7.3 .27|1 -.20 .43 7.45 .31|1 -.30 .50 7.64 .37
turn trunk-2 russet-mast L@pine-bark-upper |1 -.19 .25 6.26 .18|1 -.24 .28 6.38 .20|1 -.31 .32 6.54 .23|1 -.41 .38 6.75 .28
turn trunk-3 high-mast H |1 -.17 .19 5.72 .10|1 -.22 .22 5.84 .12|1 -.29 .26 6.00 .15|1 -.39 .31 6.21 .19
beam limb-w3 left-bough H |0 3.13 0 1.64 .16 .07 .11|-.05 3.21 0 1.68 .18 .08 .13|-.12 3.32 0 1.73 .21 .10 .16|-.21 3.47 0 1.8 .25 .13 .20
beam limb-e3 right-bough H |0 3.56 0 -1.93 .16 .07 .11|-.05 3.64 0 -1.97 .18 .08 .13|-.12 3.75 0 -2.02 .21 .10 .16|-.21 3.90 0 -2.09 .25 .13 .20
crystal pl-w3 first-shelf V |-5.79 -.91 13.13 14.93 -.73 3.26 .55 .13|-5.83 -.85 13.08 14.99 -.79 3.32 .61 .16|-5.87 -.77 13.01 15.07 -.87 3.40 .68 .19|-5.90 -.67 12.92 15.17 -.97 3.50 .77 .22
crystal pl-e3 second-shelf O |.92 6.05 14.13 15.95 -3.47 .37 .56 .14|.86 6.07 14.08 16.01 -3.53 .43 .62 .17|.78 6.08 14.01 16.09 -3.61 .51 .69 .20|.68 6.09 13.92 16.19 -3.71 .61 .78 .23
crystal pl-w1 west-table O |-5.95 -.80 16.63 18.59 -3.95 .19 .61 .15|-5.95 -.74 16.58 18.65 -3.95 .25 .67 .17|-5.94 -.66 16.51 18.73 -3.95 .33 .74 .20|-5.95 -.56 16.42 18.83 -3.95 .43 .83 .23
crystal pl-e1 east-table V |.87 6.11 17.62 19.54 .08 3.93 .60 .14|.81 6.11 17.57 19.60 .02 3.93 .66 .17|.73 6.10 17.50 19.68 -.06 3.93 .73 .20|.63 6.11 17.41 19.78 -.16 3.92 .82 .23
crystal pl-w2 west-tip V |-4.23 .24 18.67 20.63 -.27 3.55 .59 .14|-4.29 .30 18.62 20.69 -.33 3.61 .65 .17|-4.37 .38 18.55 20.77 -.41 3.69 .72 .20|-4.47 .48 18.46 20.87 -.51 3.79 .81 .23
crystal pl-e2 east-tip O |.19 4.59 19.59 21.56 -3.61 -.16 .60 .15|.13 4.65 19.54 21.62 -3.67 -.10 .66 .18|.05 4.73 19.47 21.70 -3.75 -.02 .73 .21|-.05 4.83 19.38 21.80 -3.85 .08 .82 .24
crystal pl-top parasol C@pine-needles-sun |-2.27 2.05 20.33 22.18 -1.99 2.02 .55 .14|-2.33 2.11 20.28 22.18 -2.05 2.08 .61 .17|-2.41 2.19 20.21 22.18 -2.13 2.16 .68 .20|-2.51 2.29 20.12 22.15 -2.23 2.26 .77 .23
""")
s.finish(["Widely spaced needle shelves make an irregular parasol above the long bare Scots pine trunk.","Weit auseinanderliegende Nadelplatten bilden einen unregelmäßigen Schirm über dem langen freien Kiefernstamm.","The first boughs rise beyond half the height of the twenty-two-metre tree.","Die ersten Äste sitzen oberhalb der halben Höhe des zweiundzwanzig Meter hohen Baums."],[["Seven spreading canopy shelves above the mast.","Sieben ausladende Kronenplatten über dem Stamm.","Individual needles.","Einzelne Nadeln."],["The light upper bark separates two trunk sections.","Die helle obere Rinde trennt zwei Stammabschnitte.","Bark scales.","Borkenschuppen."],["Staggered shelves preserve the asymmetric crown.","Versetzte Platten erhalten die asymmetrische Krone.","Twig ends.","Zweigenden."],["A long shaft supports a high angular parasol.","Ein langer Schaft trägt einen hohen kantigen Schirm.","Small bough gaps.","Kleine Astlücken."]])
