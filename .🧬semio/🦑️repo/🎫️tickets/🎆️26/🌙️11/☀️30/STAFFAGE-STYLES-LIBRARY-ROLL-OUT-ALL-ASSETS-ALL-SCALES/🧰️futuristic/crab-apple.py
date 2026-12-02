"""🌿 A squat orchard tree carries a stepped four-arm crown and pendant magenta apples."""
from plant_studio import Plant
s=Plant("crab-apple","crab-bark","crab-leaf-sun")
s.cut("""
turn root-plate graft-foot D |1 0 .36 .16 .34 .37 .22|1 0 .38 .19 .34 .39 .23|1 0 .40 .22 .35 .41 .25|1 0 .43 .25 .37 .44 .26
turn trunk stock H |1 -.04 .231 1.12 .17|1 -.06 .244 1.15 .18|1 -.09 .26 1.17 .19|1 -.12 .28 1.22 .20
turn ld upright H |.89 -.04 .166 2.26 .113 4.64 .04|.93 -.07 .177 2.32 .122 4.69 .046|.97 -.10 .19 2.40 .13 4.75 .053|1 -.15 .21 2.51 .14 4.81 .062
turn sc-1a first-branch H |1 -.04 .15 2.37 .079|1 -.06 .16 2.41 .083|1 -.08 .17 2.45 .089|1 -.11 .19 2.51 .10
turn sc-2a second-branch H |1 -.05 .146 2.28 .076|1 -.07 .156 2.33 .081|1 -.10 .168 2.37 .089|1 -.14 .183 2.43 .097
turn sc-3a third-branch H |1 -.04 .153 2.41 .08|1 -.06 .162 2.45 .085|1 -.09 .176 2.50 .091|1 -.13 .19 2.56 .102
turn sc-4a fourth-branch H |1 -.04 .145 2.29 .075|1 -.07 .156 2.33 .082|1 -.09 .166 2.39 .089|1 -.14 .18 2.46 .099
crystal fol-1/sc-1a east-fruiting-arm O |.18 3.91 2.05 5.79 -.57 3.36 .77 .19|.14 3.90 2.01 5.83 -.61 3.37 .85 .21|.08 3.90 1.96 5.88 -.65 3.41 .94 .23|-.01 4.03 1.90 5.94 -.71 3.46 1.06 .25
crystal fol-2/sc-2a north-fruiting-arm V@crab-leaf-shade |-2.83 1.46 2.12 5.80 .55 3.77 .84 .17|-2.86 1.49 2.08 5.84 .51 3.77 .91 .19|-2.90 1.54 2.03 5.88 .46 3.77 1.02 .21|-2.94 1.61 1.96 5.94 .39 3.77 1.13 .24
crystal fol-3/sc-3a west-fruiting-arm O |-3.53 -.16 2.12 5.80 -3.12 .92 .78 .20|-3.53 -.12 2.08 5.84 -3.14 .96 .85 .21|-3.53 -.08 2.03 5.89 -3.18 1.03 .93 .23|-3.62 .01 1.96 5.95 -3.23 1.10 1.02 .25
crystal fol-4/sc-4a south-fruiting-arm V@crab-leaf-shade |-1.48 3.01 2.06 5.80 -3.70 -.84 .80 .19|-1.52 3.05 2.02 5.84 -3.69 -.80 .88 .20|-1.58 3.10 1.97 5.88 -3.69 -.74 .96 .23|-1.65 3.17 1.91 5.94 -3.68 -.67 1.06 .25
crystal fol-top/ld central-leaves O |-2.37 2.67 5.30 6.97 -2.55 2.61 .66 .17|-2.41 2.71 5.22 6.97 -2.59 2.65 .73 .20|-2.46 2.77 5.13 6.97 -2.65 2.71 .80 .22|-2.55 2.85 5.02 7.00 -2.72 2.79 .87 .25
crystal fol-1/sc-1a hanging-apple M@crab-fruit |2.78 3.24 1.91 2.45 1.05 1.52 .18 .27|2.73 3.28 1.84 2.46 1.01 1.57 .22 .28|2.68 3.34 1.77 2.48 .95 1.61 .25 .29|2.60 3.41 1.68 2.51 .90 1.67 .29 .30
crystal fol-3 second-apple M@crab-fruit |-2.83 -2.49 1.97 2.39 -1.32 -.96 .13 .21|-2.88 -2.46 1.92 2.41 -1.36 -.92 .17 .23|-|-
turn trunk graft-band C |1 .61 .208 .68 .204|1 .57 .22 .68 .217|1 .54 .233 .70 .23|-
""")
s.finish(["A squat orchard tree carries a stepped four-arm crown and pendant magenta apples.","Ein gedrungener Obstbaum trägt eine gestufte vierarmige Krone mit hängenden magentafarbenen Äpfeln.","Four curving scaffold limbs spread below a floating central cap above the short grafted stem.","Vier gebogene Leitäste breiten sich unter einer schwebenden Mittelkappe über dem kurzen veredelten Stamm aus."],[["Two separate fruit lights hang beneath the outer branches.","Zwei einzelne Fruchtlichter hängen unter den Außenästen.","Twig tips and pedicels.","Zweigspitzen und Fruchtstiele."],["The branches and two apples frame the low crown.","Äste und zwei Äpfel rahmen die niedrige Krone.","Individual orchard leaves.","Einzelne Obstbaumblätter."],["One enlarged apple anchors the eastern edge.","Ein vergrößerter Apfel markiert den östlichen Rand.","Second fruit and slender shoots.","Zweite Frucht und dünne Triebe."],["Four broad arms frame the fruit and central cap.","Vier breite Arme rahmen Frucht und Mittelkappe.","Graft ring and smaller fruit.","Veredelungsring und kleinere Frucht."]])
