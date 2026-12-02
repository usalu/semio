"""🌿 A crooked locust mast carries an open, staggered crown and suspended flower gems."""
from plant_studio import Plant
s=Plant("black-locust","locust-bark","locust-leaf-sun")
s.cut("""
turn root-plate flare D |.91 0 .76 .12 .60 .50 .31|.92 0 .78 .15 .59 .51 .32|.93 0 .80 .19 .58 .52 .33|.94 0 .83 .24 .57 .53 .35
turn trunk timber H |1 -.06 .34 1.65 .29 4.59 .24|1 -.06 .35 1.83 .30 4.60 .25|1 -.07 .36 4.61 .26|1 -.08 .37 4.62 .27
turn ld1 first-leader H |1 -.04 .25 4.54 .19|1 -.05 .26 4.55 .20|1 -.06 .27 4.56 .21|1 -.07 .28 4.57 .22
turn ld2 second-leader D |1 -.03 .19 4.24 .13|1 -.04 .20 4.25 .14|1 -.05 .21 4.26 .15|1 -.06 .22 4.27 .16
turn ld3 crown-leader H |1 -.03 .13 3.82 .06|1 -.04 .14 3.84 .07|1 -.05 .15 3.86 .08|1 -.06 .16 3.88 .09
turn trunk power-band C |1 2.66 .28 2.72 .33 2.88 .33 2.94 .28|1 2.61 .29 2.68 .34 2.93 .34 3.00 .29|1 2.55 .30 2.65 .36 3.00 .36 3.10 .30|1 2.47 .31 2.61 .38 3.08 .38 3.22 .31
beam l1-a west-elbow H |0 3.63 0 -.49 .18 .12 .13|0 3.65 0 -.49 .19 .13 .14|0 3.67 0 -.49 .21 .15 .16|0 3.69 0 -.49 .23 .17 .18
beam l1-b west-arm H |0 2.5 0 -.40 .12 .07 .09|0 2.52 0 -.40 .13 .08 .10|0 2.54 0 -.40 .15 .10 .12|0 2.56 0 -.40 .17 .12 .14
beam l2-a forward-elbow D |0 1.66 0 2.02 .17 .11 .12|0 1.68 0 2.02 .18 .12 .13|0 1.70 0 2.02 .20 .14 .15|0 1.72 0 2.02 .22 .16 .17
beam l2-b forward-arm H |0 .97 0 1.51 .11 .06 .085|0 .99 0 1.51 .12 .07 .095|0 1.01 0 1.51 .14 .09 .11|0 1.03 0 1.51 .16 .11 .13
beam l3-a back-elbow D |0 1.54 0 -2.02 .16 .10 .12|0 1.56 0 -2.02 .17 .11 .13|0 1.58 0 -2.02 .19 .13 .15|0 1.6 0 -2.02 .21 .15 .17
beam l3-b back-arm H |0 .98 0 -1.53 .10 .06 .08|0 1.00 0 -1.53 .11 .07 .09|0 1.02 0 -1.53 .13 .09 .11|0 1.04 0 -1.53 .15 .11 .13
beam l5-a broad-arm H |0 2.76 0 1.0 .16 .095 .11|0 2.78 0 1.0 .17 .11 .12|0 2.80 0 1.0 .19 .13 .14|0 2.82 0 1.0 .21 .15 .16
beam l5-b broad-tip H |0 1.88 0 -.12 .11 .055 .081|0 1.90 0 -.12 .12 .065 .09|0 1.92 0 -.12 .14 .08 .10|0 1.94 0 -.12 .16 .10 .12
beam l7-a middle-west D |0 2.48 0 .85 .12 .07 .10|0 2.50 0 .85 .13 .08 .11|0 2.52 0 .85 .15 .10 .13|-
beam l8-a middle-east H |0 2.92 0 -.72 .12 .065 .091|0 2.94 0 -.72 .13 .075 .10|0 2.96 0 -.72 .15 .09 .12|-
crystal fol-l1 left-spray O |-5.78 -1.64 8.84 12.09 -2.92 .71 .83 .21|-5.78 -1.57 8.79 12.14 -2.95 .75 .91 .23|-5.78 -1.46 8.70 12.21 -2.99 .81 1.01 .25|-5.78 -1.31 8.58 12.31 -3.04 .90 1.13 .27
crystal fol-l2 front-cascade V |.46 4.17 4.94 7.59 2.39 5.98 .72 .18|.40 4.20 4.90 7.64 2.35 5.98 .79 .20|.31 4.24 4.84 7.70 2.29 5.98 .87 .22|.20 4.29 4.76 7.78 2.21 5.98 .96 .24
crystal fol-l3 back-cascade O |.33 3.92 5.02 7.69 -5.89 -2.28 .75 .20|.28 3.95 4.96 7.74 -5.89 -2.23 .81 .22|.21 3.98 4.90 7.80 -5.89 -2.16 .90 .24|.12 4.02 4.81 7.88 -5.90 -2.08 .99 .26
crystal fol-l4 lower-west V |-4.11 -.60 7.18 9.91 2.20 5.89 .74 .19|-4.15 -.55 7.13 9.97 2.14 5.91 .80 .21|-4.19 -.48 7.07 10.04 2.07 5.93 .88 .23|-4.24 -.39 6.99 10.13 1.98 5.96 .98 .25
crystal fol-l5 outer-east O |3.18 6.91 8.02 10.64 -1.20 2.64 .77 .19|3.12 6.91 7.97 10.70 -1.24 2.68 .84 .21|3.05 6.91 7.90 10.77 -1.29 2.73 .93 .23|2.96 6.92 7.82 10.86 -1.37 2.79 1.03 .25
crystal fol-l6 mid-back V |-3.13 .31 9.77 12.37 -5.75 -2.42 .70 .19|-3.18 .36 9.72 12.43 -5.78 -2.36 .77 .21|-3.24 .42 9.64 12.50 -5.81 -2.28 .85 .23|-
crystal fol-l7 high-west O |-5.46 -1.86 11.68 14.30 -.07 3.52 .74 .18|-5.49 -1.79 11.61 14.37 -.13 3.57 .81 .20|-5.53 -1.70 11.52 14.45 -.20 3.62 .90 .22|-5.58 -1.58 11.42 14.55 -.29 3.68 .99 .24
crystal fol-l8 high-east O |2.46 5.80 12.65 15.27 -3.34 .15 .70 .19|2.39 5.84 12.59 15.34 -3.38 .20 .78 .21|2.31 5.88 12.51 15.42 -3.43 .26 .86 .23|2.20 5.94 12.42 15.52 -3.50 .34 .96 .25
crystal fol-l9 front-tip V |-.89 2.54 14.13 16.58 2.08 5.22 .69 .19|-.95 2.60 14.06 16.65 2.01 5.26 .76 .21|-1.02 2.67 13.98 16.73 1.92 5.30 .85 .23|-
crystal fol-l10 high-back V |-3.46 -.32 15.70 18.08 -3.30 -.45 .66 .19|-3.50 -.25 15.64 18.15 -3.34 -.38 .73 .21|-3.55 -.17 15.56 18.24 -3.39 -.29 .81 .23|-3.62 -.06 15.47 18.34 -3.46 -.18 .90 .25
crystal fol-l11 tip-east O |1.21 3.83 16.84 19.01 -.12 2.48 .61 .19|1.15 3.88 16.77 19.08 -.18 2.53 .68 .21|1.07 3.93 16.68 19.17 -.26 2.59 .76 .23|.98 3.99 16.58 19.27 -.36 2.67 .85 .25
crystal fol-top crest O |-.86 1.86 17.47 19.78 -1.29 1.14 .60 .20|-.90 1.90 17.42 19.78 -1.33 1.18 .66 .22|-.96 1.95 17.34 19.78 -1.38 1.23 .74 .24|-1.04 2.01 17.25 19.85 -1.44 1.30 .83 .26
turn raceme-l2 bloom M |.87 0 .055 .09 .14 .22 .095 .34 .024|.89 0 .058 .10 .15 .24 .096 .36 .028|.92 0 .062 .12 .16 .27 .098 .39 .034|.95 0 .068 .14 .18 .30 .10 .43 .040
turn raceme-l5 east-bloom M |.9 0 .048 .08 .12 .20 .08 .31 .022|.92 0 .052 .10 .13 .23 .082 .34 .026|-|-
""")
s.finish(["A crooked locust mast carries an open, staggered crown and suspended flower gems.","Ein geknickter Robinienmast trägt eine luftige gestaffelte Krone und hängende Blütensteine.","The broadest flowering sprays sit partway up the trunk, below a narrow broken crest.","Die breitesten blühenden Triebe liegen auf halber Stammhöhe unter einer schmalen unterbrochenen Spitze."],[["Separate elbow joints and two hanging racemes.","Getrennte Astknicke und zwei hängende Trauben.","Individual leaflets.","Einzelfiedern."],["Crown clusters hang at the ends of angled arms.","Kronengruppen hängen an den Enden abgewinkelter Äste.","Small lateral twigs.","Kleine Seitenzweige."],["One flower jewel remains below the near spray.","Ein Blütenstein bleibt unter dem vorderen Trieb.","Second bloom cluster.","Zweite Blütengruppe."],["The open crown and bright collar mark the forked mast.","Luftige Krone und Leuchtring kennzeichnen den gegabelten Mast.","Two inner sprays.","Zwei innere Triebe."]])
