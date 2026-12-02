"""🌿 A Japanese maple spreads three shallow glass tiers beneath a magenta cap."""
from plant_studio import Plant
s=Plant("japanese-maple","maple-bark","maple-leaf-shade")
s.cut("""
turn root-plate flare D |.94 0 .43 .24 .28 .40 .15|.96 0 .45 .26 .30 .43 .17|.98 0 .48 .29 .32 .47 .19|1 0 .52 .33 .35 .53 .22
turn stem-c central-stem H |1 -.04 .12 2.80 .07|1 -.06 .14 2.84 .08|1 -.09 .16 2.90 .10|1 -.13 .19 2.98 .12
turn stem-w west-stem H |1 -.03 .11 2.39 .060|1 -.06 .13 2.43 .071|1 -.09 .15 2.49 .084|1 -.14 .18 2.56 .10
turn stem-e east-stem L |1 -.03 .11 2.57 .059|1 -.06 .13 2.61 .070|1 -.09 .15 2.67 .084|1 -.14 .18 2.75 .10
turn stem-c-top crest-stem L |1 -.05 .07 1.07 .028|1 -.08 .08 1.11 .034|1 -.12 .10 1.16 .044|1 -.17 .12 1.24 .057
crystal fol-t1w lower-west V |-2.84 .77 1.56 2.16 -2.73 2.70 .28 .19|-2.80 .82 1.53 2.18 -2.70 2.70 .30 .21|-2.80 .90 1.48 2.22 -2.70 2.70 .34 .23|-2.80 1.00 1.40 2.27 -2.69 2.70 .39 .26
crystal fol-t1e lower-east O |-.64 2.88 1.63 2.24 -2.43 2.49 .27 .18|-.70 2.85 1.60 2.26 -2.47 2.54 .30 .20|-.78 2.85 1.55 2.30 -2.53 2.60 .34 .23|-.89 2.85 1.48 2.35 -2.60 2.68 .38 .25
crystal fol-t2w middle-west O |-2.42 .52 2.43 2.91 -2.28 2.19 .22 .17|-2.46 .58 2.40 2.94 -2.32 2.23 .26 .19|-2.52 .66 2.36 2.98 -2.38 2.29 .30 .22|-2.60 .76 2.30 3.04 -2.47 2.38 .35 .25
crystal fol-t2e middle-east V |-.45 2.48 2.29 2.85 -2.12 2.42 .25 .18|-.51 2.53 2.26 2.88 -2.16 2.46 .28 .20|-.59 2.59 2.21 2.92 -2.22 2.53 .32 .23|-.70 2.68 2.15 2.98 -2.30 2.61 .36 .25
crystal fol-t3w upper-west V |-1.88 .62 3.02 3.53 -1.63 1.88 .23 .17|-1.93 .68 2.99 3.56 -1.67 1.93 .26 .19|-2.00 .76 2.95 3.60 -1.73 2.00 .30 .22|-
crystal fol-t3e upper-east O |-.51 2.08 2.98 3.54 -1.91 1.46 .24 .18|-.57 2.13 2.95 3.57 -1.96 1.50 .27 .20|-.65 2.20 2.90 3.61 -2.03 1.56 .31 .23|-.76 2.29 2.83 3.67 -2.12 1.64 .36 .25
turn fol-top roof M |.97 -.365 .77 -.14 1.38 .13 1.18 .599 .26|.98 -.39 .82 -.15 1.40 .13 1.21 .599 .29|1 -.42 .88 -.16 1.43 .13 1.25 .599 .33|1.02 -.47 .96 -.18 1.47 .13 1.30 .599 .38
turn t1w illuminated-junction C |1 .12 .10 .23 .098|1 .09 .12 .24 .118|1 .05 .14 .26 .137|-
""")
s.finish(["A Japanese maple spreads three shallow glass tiers beneath a magenta cap.","Ein Fächerahorn breitet drei flache Glasetagen unter einer magentafarbenen Kappe aus.","Three stems divide below the broad low shelf and the smaller upper tiers.","Drei Stämme teilen sich unter dem breiten unteren Boden und den kleineren oberen Etagen."],[["Paired side fans and an illuminated lower joint.","Gepaarte Seitenfächer und beleuchtetes unteres Gelenk.","Leaf teeth.","Blattzähne."],["The stacked fans preserve horizontal gaps.","Zwischen den gestapelten Fächern bleiben waagerechte Lücken.","Leaf veins.","Blattadern."],["The lower shelves stay wider than the cap.","Die unteren Böden bleiben breiter als die Kappe.","Twig tips.","Zweigspitzen."],["One raised plate bridges the upper tier.","Eine erhöhte Platte verbindet die obere Etage.","West upper fan and joint marker.","Oberer Westfächer und Gelenkmarke."]])
