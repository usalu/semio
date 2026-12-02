"""🌿 A segmented cedar pylon carries asymmetric shelves of holographic needles."""
from plant_studio import Plant
s=Plant("atlas-cedar","cedar-bark","cedar-needles-sun")
s.cut("""
turn trunk-1 lower-pylon D |1 -.80 .83 -.41 .57 .12 .46 5.72 .36|1 -.80 .84 -.32 .54 5.74 .36|1 -.80 .85 -.20 .52 5.75 .37|1 -.80 .86 -.08 .50 5.76 .38
turn trunk-2 mast H |1 -.03 .35 6.03 .27|1 -.04 .36 6.05 .28|1 -.05 .37 6.08 .29|1 -.06 .38 11.6 .23 18.5 .028
turn trunk-3 upper-mast H |1 -.02 .27 5.51 .18|1 -.03 .28 5.54 .19|1 -.04 .29 5.58 .20|-
turn leader leader H |1 -.02 .18 5.1 .11 7 .025|1 -.03 .19 5.4 .10 7 .03|1 -.04 .20 7 .035|-
turn trunk-1 flux-collar C |1 2.82 .43 2.86 .48 3.04 .48 3.08 .43|1 2.78 .43 2.84 .49 3.07 .49 3.13 .43|1 2.72 .44 2.82 .50 3.11 .50 3.20 .44|1 2.65 .44 2.79 .51 3.17 .51 3.31 .45
beam limb-w1 west-low H |0 6.0 0 1.20 .24 .105 .14|0 6.01 0 1.20 .25 .12 .15|0 6.02 0 1.20 .26 .13 .17|0 6.04 0 1.20 .28 .15 .19
beam limb-e1 east-low H |0 5.65 0 -1.60 .23 .10 .13|0 5.67 0 -1.60 .24 .11 .15|0 5.69 0 -1.60 .25 .13 .17|0 5.71 0 -1.60 .27 .15 .19
beam limb-s1 south-low D |0 2.27 0 -4.60 .20 .09 .13|0 2.28 0 -4.60 .21 .10 .14|0 2.30 0 -4.60 .23 .12 .16|0 2.32 0 -4.60 .25 .14 .18
beam limb-n1 north-low D |0 2.71 0 4.40 .20 .09 .12|0 2.73 0 4.40 .21 .10 .14|0 2.75 0 4.40 .23 .12 .16|0 2.77 0 4.40 .25 .14 .18
beam limb-w2 west-mid H |0 4.98 0 -1.4 .18 .08 .10|0 5.00 0 -1.4 .19 .09 .12|0 5.02 0 -1.4 .21 .11 .14|0 5.04 0 -1.4 .23 .13 .16
beam limb-e2 east-mid H |0 5.34 0 1.6 .18 .08 .10|0 5.36 0 1.6 .19 .09 .12|0 5.38 0 1.6 .21 .11 .14|0 5.40 0 1.6 .23 .13 .16
beam limb-s2 south-high D |0 2.79 0 -3.2 .15 .07 .09|0 2.81 0 -3.2 .16 .08 .10|0 2.83 0 -3.2 .18 .10 .12|-
beam limb-n2 north-high D |0 3.49 0 2.6 .15 .07 .09|0 3.51 0 2.6 .16 .08 .10|0 3.53 0 2.6 .18 .10 .12|-
beam limb-w3 west-high H |0 4.04 0 .6 .13 .06 .08|0 4.06 0 .6 .14 .07 .09|0 4.08 0 .6 .16 .09 .11|0 4.10 0 .6 .18 .11 .13
beam limb-e3 east-high H |0 4.22 0 -.9 .12 .05 .07|0 4.24 0 -.9 .13 .06 .08|0 4.26 0 -.9 .15 .08 .10|0 4.28 0 -.9 .17 .10 .12
turn plate-w1 west-shelf V |.85 -.58 1.7 -.27 2.84 .15 2.91 .80 1.64|.85 -.59 1.74 -.21 2.90 .81 1.70|.86 -.60 1.80 -.11 2.91 .82 1.74|.86 -.61 1.84 .01 2.92 .84 1.79
turn plate-e1 east-shelf O |1.10 -.56 1.44 -.20 2.68 .18 2.70 .78 1.38|1.10 -.57 1.50 -.16 2.70 .79 1.44|1.10 -.58 1.57 -.09 2.71 .80 1.48|1.10 -.59 1.63 .02 2.72 .82 1.53
turn plate-s1 south-shelf V |1.20 -.54 1.46 -.22 2.48 .11 2.50 .75 1.30|1.20 -.55 1.51 -.17 2.50 .76 1.36|1.20 -.56 1.56 -.08 2.51 .77 1.41|1.20 -.57 1.62 .04 2.52 .79 1.46
turn plate-n1 north-shelf O |1.15 -.54 1.54 -.19 2.59 .15 2.60 .75 1.39|1.15 -.55 1.59 -.15 2.60 .76 1.43|1.15 -.56 1.65 -.07 2.61 .77 1.48|1.15 -.57 1.71 .04 2.62 .79 1.53
turn plate-w2 lifted-west O |.90 -.52 1.39 -.17 2.38 .14 2.40 .71 1.16|.90 -.53 1.43 -.13 2.40 .73 1.22|.91 -.54 1.48 -.06 2.41 .74 1.26|.91 -.55 1.53 .05 2.43 .76 1.31
turn plate-e2 lifted-east V |1.06 -.52 1.37 -.18 2.47 .14 2.48 .71 1.28|1.06 -.53 1.43 -.12 2.48 .73 1.32|1.06 -.54 1.48 -.04 2.49 .74 1.37|1.06 -.55 1.54 .05 2.50 .76 1.42
turn plate-s2 small-south O |1.15 -.48 1.12 -.15 1.98 .11 2.0 .66 1.05|1.15 -.49 1.18 -.09 2.0 .67 1.10|1.16 -.50 1.22 .01 2.01 .68 1.15|-
turn plate-n2 small-north V |1.10 -.48 1.18 -.14 2.08 .12 2.10 .65 1.14|1.10 -.49 1.24 -.08 2.10 .66 1.18|1.11 -.50 1.29 .02 2.11 .67 1.22|-
turn plate-w3 upper-west V |.96 -.46 .99 -.13 1.76 .10 1.78 .62 .93|.96 -.47 1.03 -.07 1.78 .63 .98|.97 -.48 1.08 .01 1.79 .64 1.01|.97 -.49 1.13 .09 1.80 .66 1.05
turn plate-e3 upper-east O |1.04 -.46 .93 -.12 1.67 .10 1.70 .62 .88|1.04 -.47 .97 -.06 1.70 .63 .92|1.05 -.48 1.01 .02 1.71 .64 .97|1.05 -.49 1.06 .10 1.72 .66 1.01
turn plate-top terminal O |1.01 -.44 .67 -.10 1.25 .09 1.28 .59 .56|1.01 -.45 .71 -.04 1.28 .60 .60|1.02 -.46 .75 .03 1.29 .61 .64|1.02 -.47 .79 .09 1.30 .63 .68
""")
s.finish(["A segmented cedar pylon carries asymmetric shelves of holographic needles.","Ein gegliederter Zedernpylon trägt asymmetrische Etagen aus holografischen Nadeln.","Wide low shelves step inward toward an exposed central leader.","Breite untere Etagen verjüngen sich zur freiliegenden Mittelspitze."],[["Separate shelf keels and diagonal cantilevers.","Getrennte Etagenkiele und diagonale Kragarme.","Individual needles.","Einzelnadeln."],["Each tier becomes one chamfered shelf.","Jede Etage wird zu einem abgefasten Teller.","Upper shelf seams.","Obere Etagenfugen."],["The four low shelves retain the crown spread.","Die vier unteren Teller erhalten die Kronenbreite.","Intermediate keel bands.","Mittlere Kielbänder."],["A single mast supports the broad shelves and small cap.","Ein Mast trägt die breiten Teller und die kleine Spitze.","Two mid-height side shelves.","Zwei mittlere Seitenteller."]])
