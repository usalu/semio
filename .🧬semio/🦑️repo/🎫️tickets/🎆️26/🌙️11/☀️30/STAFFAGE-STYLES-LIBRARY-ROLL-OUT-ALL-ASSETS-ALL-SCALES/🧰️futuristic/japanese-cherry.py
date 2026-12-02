"""🌿 A spring cherry opens a broad glass corolla above a short forked trunk."""
from plant_studio import Plant
s=Plant("japanese-cherry","cherry-bark","cherry-leaf-sun")
s.cut("""
turn root-plate flare D |1 0 .35 .40 .20|1 0 .38 .44 .22|1 0 .42 .49 .25|1 0 .47 .55 .28
turn trunk stock H |1 -.04 .20 1.65 .15|1 -.06 .22 1.69 .17|1 -.09 .25 1.75 .19|1 -.14 .28 1.82 .22
beam sc-1a east-branch L |0 3.08 0 .34 .16 .08 .10|-.03 3.13 0 .37 .18 .09 .12|-.07 3.20 0 .40 .21 .11 .14|-.12 3.30 0 .45 .24 .13 .17
beam sc-2a front-branch H |0 2.64 0 1.51 .15 .08 .10|-.04 2.69 0 1.54 .17 .09 .12|-.08 2.76 0 1.58 .20 .11 .14|-.13 2.86 0 1.64 .23 .13 .17
beam sc-3a west-branch H |0 3.05 0 .57 .16 .08 .10|-.03 3.10 0 .60 .18 .09 .12|-.07 3.17 0 .64 .21 .11 .14|-.12 3.27 0 .70 .24 .13 .17
beam sc-5a back-branch L |0 2.77 0 -1.33 .15 .08 .10|-.04 2.82 0 -1.37 .17 .09 .12|-.08 2.89 0 -1.41 .20 .11 .14|-.13 2.99 0 -1.47 .23 .13 .17
turn up-c bridge H |1 0 .12 5.37 .052|1 -.04 .14 5.43 .064|1 -.09 .16 5.51 .081|1 -.16 .19 5.62 .10
crystal fol-1 east-petal M@cherry-blossom |1.40 4.29 4.08 7.63 -1.01 2.81 .88 .20|1.32 4.29 4.01 7.69 -1.08 2.89 .99 .22|1.21 4.29 3.92 7.77 -1.18 2.99 1.10 .24|1.07 4.30 3.80 7.88 -1.32 3.12 1.24 .26
crystal fol-2 front-petal O |-1.56 2.69 4.08 7.67 1.52 4.01 .82 .18|-1.62 2.76 4.01 7.72 1.46 4.01 .92 .20|-1.70 2.85 3.93 7.79 1.38 4.00 1.03 .23|-1.82 2.98 3.82 7.88 1.26 3.99 1.15 .25
crystal fol-3 west-petal M@cherry-blossom |-3.75 -1.16 4.08 7.63 -1.11 2.88 .85 .19|-3.75 -1.09 4.01 7.69 -1.18 2.95 .94 .21|-3.74 -.99 3.92 7.77 -1.28 3.05 1.05 .23|-3.75 -.85 3.80 7.88 -1.42 3.19 1.17 .26
crystal fol-4 shaded-bloom V |-3.55 .37 4.08 7.67 -3.45 -.10 .94 .18|-3.61 .44 4.01 7.73 -3.51 -.04 1.04 .20|-3.68 .53 3.93 7.80 -3.59 .04 1.16 .23|-
crystal fol-5 back-petal O |-.08 3.32 4.08 7.63 -3.87 -.57 .92 .19|-.15 3.39 4.01 7.69 -3.87 -.50 1.03 .21|-.25 3.49 3.92 7.77 -3.87 -.40 1.16 .23|-.39 3.63 3.80 7.88 -3.87 -.26 1.29 .26
turn fol-top blossom-crown M@cherry-blossom |1.03 -.83 .53 -.43 1.32 .22 1.18 .74 .28|1.05 -.90 .59 -.45 1.36 .22 1.22 .74 .30|1.07 -.99 .66 -.47 1.41 .22 1.27 .74 .33|1.09 -1.12 .75 -.50 1.48 .22 1.33 .74 .38
turn trunk sap-band C |1 .61 .19 .72 .18|1 .54 .21 .72 .20|1 .46 .24 .74 .23|-
""")
s.finish(["A spring cherry opens a broad glass corolla above a short forked trunk.","Eine Frühlingskirsche öffnet eine breite Glaskrone über einem kurzen gegabelten Stamm.","Pink lateral blossoms frame the central cap and the exposed fork.","Rosa Seitenblüten rahmen die Mittelkappe und die freiliegende Gabel."],[["Five outer petal groups and a sap band.","Fünf äußere Blütengruppen und ein Saftring.","Flower stamens.","Staubblätter."],["A dark rear spray sets off the bright blossoms.","Ein dunkler hinterer Trieb hebt die hellen Blüten ab.","Fine twigs.","Feine Zweige."],["Four fork arms join the broad corolla.","Vier Gabelarme tragen die breite Blütenkrone.","Small buds.","Kleine Knospen."],["Four outer petals surround the cap.","Vier Außenblüten umgeben die Kappe.","Rear shade spray and sap band.","Hinterer Schattentrieb und Saftring."]])
