"""🌿 A low evergreen yew carries a tiered dark skirt and one raised translucent hood."""
from plant_studio import Plant
s=Plant("english-yew","yew-bark","yew-needles-shade")
s.cut("""
turn root-plate lignotuber D |.91 0 .99 .19 .94 .48 .59|.93 0 1.02 .24 .92 .51 .61|.95 0 1.05 .28 .90 .55 .63|.98 0 1.09 .33 .89 .61 .66
turn trunk stock H |1 -.04 .58 .64 .44 2.17 .31|1 -.06 .61 .70 .46 2.21 .33|1 -.09 .64 .78 .48 2.25 .35|1 -.12 .68 .86 .50 2.31 .38
turn leader mast L |1 0 .18 6.3 .08|1 -.04 .20 6.4 .09|1 -.08 .23 6.5 .11|1 -.12 .26 6.6 .13
turn limb-1 right-tine H |1 0 .23 3.14 .09|1 -.03 .26 3.2 .11|1 -.05 .29 3.3 .13|-
turn limb-3 left-tine H |1 0 .24 3.4 .10|1 -.03 .27 3.46 .12|1 -.06 .30 3.5 .14|-
crystal mass-1-outer east-skirt V |.87 5.57 2.23 6.83 -1.45 3.03 1.24 .18|.81 5.57 2.17 6.9 -1.5 3.08 1.38 .20|.72 5.57 2.09 7.0 -1.58 3.16 1.51 .23|.59 5.57 1.98 7.13 -1.69 3.28 1.7 .26
crystal mass-2-outer front-skirt O |-1.98 2.78 2.04 6.38 .65 5.62 1.17 .17|-2.04 2.85 1.98 6.46 .59 5.62 1.30 .19|-2.13 2.94 1.89 6.57 .51 5.62 1.44 .22|-2.25 3.06 1.78 6.70 .38 5.62 1.61 .25
crystal mass-3-outer west-skirt V |-5.18 -.58 1.99 6.38 -1.16 3.48 1.20 .18|-5.18 -.51 1.92 6.46 -1.21 3.54 1.35 .20|-5.18 -.43 1.84 6.56 -1.29 3.62 1.48 .22|-5.18 -.30 1.73 6.70 -1.40 3.73 1.65 .25
crystal mass-4-outer back-skirt V |-4.33 .11 2.26 7.05 -5.13 -.40 1.22 .17|-4.39 .18 2.20 7.13 -5.13 -.34 1.36 .19|-4.47 .27 2.12 7.23 -5.13 -.26 1.51 .22|-4.58 .39 2.01 7.37 -5.13 -.15 1.67 .25
crystal mass-5-outer side-skirt O |-1.07 3.77 1.87 6.28 -4.80 -.44 1.15 .18|-1.12 3.84 1.81 6.36 -4.85 -.38 1.29 .20|-1.2 3.93 1.73 6.46 -4.90 -.3 1.44 .22|-
crystal mass-2-upper middle-lantern O |-2.45 2.51 5.05 9.65 -1.08 4.01 1.22 .19|-2.52 2.58 4.98 9.73 -1.14 4.06 1.36 .21|-2.61 2.69 4.89 9.84 -1.22 4.13 1.54 .23|-2.76 2.83 4.75 9.98 -1.34 4.22 1.73 .26
crystal mass-4-upper rear-lantern V |-3.26 2.15 5.44 9.72 -3.84 .97 1.31 .18|-3.33 2.22 5.37 9.8 -3.91 1.04 1.46 .20|-3.42 2.31 5.28 9.91 -4.00 1.14 1.62 .22|-3.54 2.45 5.15 10.05 -4.12 1.28 1.81 .25
crystal mass-top hood O |-2.43 2.98 7.83 12.23 -2.45 2.28 1.40 .19|-2.49 3.05 7.75 12.23 -2.51 2.34 1.55 .21|-2.57 3.14 7.64 12.23 -2.59 2.43 1.71 .23|-2.69 3.28 7.49 12.23 -2.70 2.56 1.91 .26
turn trunk collar C |1 .72 .45 .82 .45|1 .66 .48 .82 .48|1 .59 .52 .83 .52|-
""")
s.finish(["A low evergreen yew carries a tiered dark skirt and one raised translucent hood.","Eine tief verzweigte Eibe trägt einen gestuften dunklen Saum und eine erhöhte durchscheinende Haube.","Five low boughs gather around a short thick trunk under the upright central crown.","Fünf tiefe Äste gruppieren sich um einen kurzen kräftigen Stamm unter der aufrechten Mittelkrone."],[["Separate outer skirts and bark ring.","Getrennte Außensäume und Borkenring.","Individual needles.","Einzelnadeln."],["Two upper lanterns rise above the low skirt.","Zwei obere Laternen ragen über den tiefen Saum.","Small needle tips.","Kleine Nadelspitzen."],["Wider crown panels leave a short exposed stock.","Breitere Kronenplatten lassen einen kurzen Stamm frei.","Fine twig ends.","Feine Zweigenden."],["Four low forms carry the middle and upper tiers.","Vier tiefe Formen tragen die mittlere und obere Stufe.","Fork tines and bark ring.","Gabelzinken und Borkenring."]])
