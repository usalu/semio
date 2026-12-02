"""🌿 Four swollen pollard knuckles carry a tight brush of upright translucent shoots."""
from plant_studio import Plant
s=Plant("london-plane-pollarded","plane-bark","plane-leaf-shade")
s.cut("""
turn root-plate flange D |.91 0 1.01 .25 .79 .78 .47|.93 0 1.05 .31 .81 .83 .49|.95 0 1.10 .39 .84 .90 .52|.98 0 1.16 .49 .88 .99 .56
turn trunk stock L |1 -.26 .50 .8 .40 3.64 .29|1 -.28 .53 .86 .43 3.69 .31|1 -.31 .57 .95 .46 3.76 .34|1 -.35 .62 1.07 .50 3.85 .38
turn head pollard-junction H |1 -.12 .30 .41 .48 .83 .39 1.05 .24|1 -.16 .33 .40 .51 .85 .42 1.08 .27|1 -.22 .37 .37 .55 .88 .46 1.13 .31|1 -.30 .42 .32 .60 .92 .51 1.21 .36
turn k-e first-knuckle H@plane-bark-scarred |1 0 .19 .84 .17 1.20 .33 1.43 .23|1 -.03 .21 .81 .19 1.20 .36 1.47 .25|1 -.07 .24 .77 .21 1.20 .40 1.53 .28|1 -.12 .28 .71 .24 1.20 .45 1.61 .32
turn k-nw second-knuckle L@plane-bark-scarred |1 0 .18 .85 .16 1.25 .32 1.47 .21|1 -.03 .20 .82 .18 1.25 .35 1.51 .23|1 -.07 .23 .78 .20 1.25 .39 1.57 .26|1 -.12 .27 .72 .23 1.25 .44 1.65 .30
turn k-w third-knuckle H@plane-bark-scarred |1 0 .18 .73 .15 1.08 .31 1.30 .20|1 -.03 .20 .70 .17 1.08 .34 1.34 .22|1 -.07 .23 .66 .19 1.08 .38 1.40 .25|1 -.12 .27 .60 .22 1.08 .43 1.48 .29
turn k-s fourth-knuckle L@plane-bark-scarred |1 0 .18 .81 .17 1.16 .32 1.38 .20|1 -.03 .20 .78 .19 1.16 .35 1.42 .22|1 -.07 .23 .74 .21 1.16 .39 1.48 .25|1 -.12 .27 .68 .24 1.16 .44 1.56 .29
crystal s-ea east-brush O |.56 2.99 4.77 8.31 -1.60 1.20 .66 .18|.52 2.98 4.72 8.34 -1.64 1.25 .73 .20|.46 2.99 4.65 8.39 -1.71 1.32 .81 .23|.37 2.97 4.55 8.47 -1.80 1.42 .91 .25
crystal s-wa west-brush V |-2.68 -.48 4.82 8.26 -1.58 1.08 .63 .18|-2.68 -.43 4.77 8.30 -1.63 1.13 .70 .20|-2.68 -.37 4.69 8.36 -1.70 1.20 .78 .23|-2.68 -.28 4.59 8.43 -1.80 1.30 .88 .25
crystal s-nwa north-brush O |-2.28 .47 4.75 8.38 .44 2.08 .67 .17|-2.33 .52 4.70 8.42 .39 2.08 .74 .19|-2.40 .59 4.63 8.48 .32 2.06 .82 .22|-2.50 .69 4.53 8.55 .22 2.07 .92 .25
crystal s-sa south-brush V |-1.51 1.35 4.79 8.33 -1.96 -.45 .70 .18|-1.56 1.40 4.74 8.36 -1.95 -.40 .77 .20|-1.63 1.47 4.67 8.42 -1.93 -.33 .85 .23|-1.73 1.57 4.57 8.50 -1.90 -.23 .95 .25
crystal s-nea rear-bud O |-.48 1.90 5.38 8.17 .40 1.84 .59 .18|-.54 1.96 5.32 8.23 .35 1.84 .65 .20|-.62 2.04 5.24 8.31 .28 1.82 .74 .23|-
turn s-cb central-spire O |.94 -.45 .29 .44 .60 1.18 .51 1.98 .09|.96 -.52 .33 .41 .64 1.15 .55 1.98 .11|.98 -.61 .38 .36 .69 1.11 .60 1.98 .14|1 -.73 .45 .29 .75 1.05 .66 1.96 .18
turn head graft-ring C |1 .6 .45 .71 .44|1 .55 .49 .72 .48|1 .48 .54 .74 .53|-
""")
s.finish(["Four swollen pollard knuckles carry a tight brush of upright translucent shoots.","Vier verdickte Kopfäste tragen einen dichten Besen aufrechter durchscheinender Triebe.","The bare trunk rises to a swollen junction halfway to the short crown.","Der freie Stamm erreicht auf halber Höhe eine verdickte Gabel unter der kurzen Krone."],[["Individual scarred knuckles and graft ring.","Einzelne vernarbte Köpfe und Veredelungsring.","Bark flecks.","Borkenflecken."],["Upright shoots separate above the collar.","Aufrechte Triebe teilen sich über dem Ring.","Fine twig ends.","Feine Zweigenden."],["Four heads support the compact brush.","Vier Köpfe tragen den kompakten Besen.","Bark fissures.","Borkenrisse."],["Four outer masses frame the central spike.","Vier Außenmassen rahmen die Mittelspitze.","Secondary bud and collar.","Nebenknospe und Ring."]])
