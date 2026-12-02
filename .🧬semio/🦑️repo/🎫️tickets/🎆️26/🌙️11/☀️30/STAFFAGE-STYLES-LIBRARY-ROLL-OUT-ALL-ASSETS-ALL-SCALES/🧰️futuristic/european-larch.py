"""🌿 An open larch spire alternates swept needle shelves around a continuous exposed spindle."""
from plant_studio import Plant
s=Plant("european-larch","larch-bark","larch-needles-sun")
s.cut("""
turn root-plate plinth D |1 0 .64 .26 .51 .71 .34|1 0 .68 .31 .54 .76 .36|1 0 .73 .38 .58 .79 .38|1 0 .80 .49 .62 .85 .40
turn trunk-1 lower-spindle H |1 -.05 .35 8 .24|1 -.08 .37 8.04 .26|1 -.13 .40 8.12 .28|1 -.18 .45 8.21 .32
turn trunk-2 middle-spindle L |1 -.08 .25 6.85 .18|1 -.12 .27 6.92 .20|1 -.18 .30 7.03 .22|1 -.25 .34 7.16 .25
turn trunk-3 upper-spindle H |1 -.07 .19 5.86 .12|1 -.12 .21 5.93 .14|1 -.17 .24 6.04 .16|1 -.24 .28 6.17 .19
turn trunk-4 neck L |1 -.06 .13 4.86 .07|1 -.10 .15 4.94 .09|1 -.16 .18 5.04 .11|1 -.23 .21 5.17 .14
turn leader needle C |1 -.08 .08 4 .022|1 -.12 .10 4 .030|1 -.17 .12 4 .043|1 -.24 .15 4 .058
turn whorl-01 lowest-swept-shelf V |.85 -1.84 4.46 -1.59 4.44 .35 .32|.85 -1.89 4.48 -1.54 4.42 .47 .36|.85 -1.97 4.50 -1.49 4.39 .61 .42|.84 -2.07 4.54 -1.40 4.35 .79 .50
sail spray-e-01 long-east-finger O |-.86 -.44 .18 6.07 4.10 5.62 4.76 5.20 3.60 5.36 .25 5.96|-.93 -.41 .16 6.11 4.08 5.65 4.76 5.17 3.55 5.32 .22 5.92|-1 -.39 .14 6.15 4.03 5.69 4.77 5.12 3.48 5.28 .19 5.87|-1.11 -.35 .12 6.21 3.98 5.72 4.76 5.08 3.39 5.22 .17 5.80
turn whorl-02 north-shelf O |1.07 -1.53 3.68 -1.31 3.61 .29 .29|1.07 -1.59 3.69 -1.26 3.57 .42 .32|1.07 -1.68 3.70 -1.19 3.52 .57 .38|1.06 -1.79 3.72 -1.10 3.45 .77 .46
turn whorl-03 fork-shelf V |.87 -1.56 3.82 -1.33 3.74 .30 .26|.87 -1.63 3.84 -1.27 3.69 .43 .30|.88 -1.72 3.86 -1.20 3.63 .59 .36|.89 -1.84 3.89 -1.10 3.55 .80 .43
turn whorl-04 bent-shelf O |1.01 -1.38 3.25 -1.16 3.20 .25 .24|1.02 -1.45 3.27 -1.10 3.15 .38 .28|1.03 -1.54 3.29 -1.02 3.09 .55 .34|-
turn whorl-05 mid-shelf V |.81 -1.47 3.40 -1.24 3.34 .24 .23|.82 -1.54 3.43 -1.18 3.29 .38 .27|.84 -1.63 3.46 -1.09 3.22 .55 .33|.86 -1.76 3.50 -.98 3.13 .79 .41
turn whorl-06 high-shelf O |1.04 -1.22 2.56 -1.02 2.51 .20 .21|1.05 -1.30 2.60 -.95 2.45 .34 .25|1.06 -1.40 2.64 -.86 2.37 .51 .31|-
turn whorl-07 high-fork V |.87 -1.25 2.42 -1.04 2.34 .18 .19|.88 -1.34 2.46 -.96 2.28 .33 .23|.90 -1.45 2.51 -.86 2.19 .51 .29|.93 -1.61 2.58 -.72 2.08 .78 .37
turn whorl-08 penultimate O |.90 -1.05 1.99 -.87 1.93 .14 .17|.92 -1.12 2.03 -.79 1.85 .29 .22|.94 -1.22 2.09 -.69 1.76 .47 .28|-
turn whorl-09 tip-tier V |.88 -.92 1.61 -.75 1.55 .13 .14|.90 -1.01 1.66 -.67 1.47 .28 .18|.92 -1.12 1.72 -.55 1.37 .46 .24|.95 -1.30 1.80 -.38 1.23 .73 .32
turn whorl-10 tip-step O |.94 -.79 1.22 -.62 1.16 .12 .11|.96 -.88 1.27 -.53 1.08 .26 .16|-|-
turn whorl-11 crown-flare O |.96 -.38 .75 -.23 .70 .26 .08|.98 -.44 .80 -.17 .65 .38 .11|1 -.56 .86 -.08 .58 .53 .16|1 -.73 .95 .05 .48 .74 .22
""")
s.finish(["An open larch spire alternates swept needle shelves around a continuous exposed spindle.","Eine offene Lärchenspitze trägt zurückgeschwungene Nadelböden um eine durchgehend freiliegende Spindel.","The asymmetric low finger reaches beyond the wide first whorl while the upper shelves taper toward a fine illuminated leader.","Der asymmetrische untere Finger reicht über den breiten ersten Quirl hinaus, die oberen Böden verjüngen sich zum leuchtenden Leittrieb."],[["Eleven narrow whorls and one swept east finger.","Elf schmale Quirle und ein gebogener Ostfinger.","Individual needle rosettes.","Einzelne Nadelrosetten."],["The spaces between shelves reveal the spindle.","Zwischenräume zwischen den Böden zeigen die Spindel.","Scattered side twigs.","Verstreute Seitenzweige."],["Ten tiers retain the broad low sweep.","Zehn Stufen behalten den breiten unteren Schwung.","One fine upper tier.","Eine feine obere Stufe."],["Seven shelves step up the lit spindle.","Sieben Böden stufen sich an der leuchtenden Spindel auf.","Four narrow intermediate whorls.","Vier schmale Zwischenquirle."]])
