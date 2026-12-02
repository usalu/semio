"""🌿 A multi-stemmed magnolia holds four broad cup-like flower masses over lower saucers."""
from plant_studio import Plant
s=Plant("saucer-magnolia","magnolia-bark","magnolia-leaf-shade")
s.cut("""
turn root-plate flare D |1 0 .50 .35 .27|1 0 .55 .40 .30|1 0 .61 .47 .34|1 0 .69 .56 .40
beam s1a first-stem H |0 3.78 0 .75 .19 .07 .13|-.04 3.86 0 .77 .21 .08 .15|-.10 3.96 0 .80 .24 .10 .18|-.18 4.10 0 .84 .28 .13 .21
beam s2a second-stem L |0 3.72 0 1.33 .18 .07 .12|-.04 3.80 0 1.37 .20 .08 .14|-.10 3.90 0 1.42 .23 .10 .17|-.18 4.04 0 1.48 .27 .13 .20
beam s3a third-stem H |0 3.76 0 -.76 .19 .07 .13|-.04 3.84 0 -.78 .21 .08 .15|-.10 3.94 0 -.81 .24 .10 .18|-.18 4.08 0 -.85 .28 .13 .21
beam s4a fourth-stem L |0 3.71 0 -1.35 .18 .07 .12|-.04 3.79 0 -1.39 .20 .08 .14|-.10 3.89 0 -1.44 .23 .10 .17|-.18 4.03 0 -1.50 .27 .13 .20
crystal fol-l1 lower-saucer V |-.28 2.64 1.42 2.94 .55 2.84 .46 .15|-.34 2.70 1.38 3.00 .49 2.90 .51 .17|-.42 2.78 1.32 3.08 .41 2.98 .57 .20|-.52 2.88 1.24 3.18 .31 3.08 .64 .23
crystal fol-l3 back-saucer O |-2.53 .42 1.43 2.94 -2.85 -.58 .47 .16|-2.59 .48 1.39 3 -2.91 -.52 .52 .18|-2.67 .56 1.33 3.08 -2.99 -.44 .58 .21|-2.77 .66 1.25 3.18 -3.09 -.34 .65 .24
crystal fol-1 east-bloom M@magnolia-tepal |-.43 3.30 3.35 6.04 -.41 2.25 .83 .18|-.49 3.30 3.30 6.04 -.47 2.31 .89 .20|-.57 3.30 3.23 6.04 -.55 2.39 .97 .23|-.67 3.32 3.14 6.06 -.65 2.49 1.06 .26
crystal fol-2 near-bloom O@magnolia-tepal |-2.32 .42 2.61 5.34 .46 3.20 .74 .17|-2.38 .48 2.56 5.40 .40 3.20 .80 .19|-2.46 .56 2.49 5.48 .32 3.20 .88 .22|-2.56 .66 2.40 5.58 .22 3.20 .97 .25
crystal fol-3 west-bloom M@magnolia-tepal |-3.20 -.45 2.61 5.32 -2.25 .41 .70 .16|-3.20 -.39 2.56 5.38 -2.31 .47 .76 .18|-3.20 -.31 2.49 5.46 -2.39 .55 .84 .21|-3.21 -.21 2.40 5.56 -2.49 .65 .94 .24
crystal fol-4 back-bloom V |-.31 2.31 2.62 5.33 -3.25 -.69 .73 .17|-.37 2.37 2.57 5.39 -3.25 -.63 .79 .19|-.45 2.45 2.50 5.47 -3.25 -.55 .87 .22|-.55 2.55 2.41 5.57 -3.26 -.45 .96 .25
""")
s.finish(["A multi-stemmed magnolia holds four broad cup-like flower masses over lower saucers.","Eine mehrstämmige Magnolie trägt vier breite becherartige Blütenmassen über unteren Schalen.","The low forks spread as wide as the six-metre flowering tip is tall.","Die niedrigen Gabeln breiten sich so weit aus wie die sechs Meter hohe Blütenspitze."],[["Four rising stems and layered tepal cups.","Vier aufsteigende Stämme und gestufte Blütenschalen.","Single stamens.","Einzelne Staubblätter."],["Bright tepal masses above lower leaf saucers.","Helle Blütenmassen über unteren Blattschalen.","Petal veins.","Blütenblattadern."],["The central gap separates the stems.","Der mittlere Zwischenraum trennt die Stämme.","Fine twigs.","Feine Zweige."],["Wide flower cups frame the forked stool.","Breite Blütenschalen rahmen den gegabelten Stock.","Small buds.","Kleine Knospen."]])
