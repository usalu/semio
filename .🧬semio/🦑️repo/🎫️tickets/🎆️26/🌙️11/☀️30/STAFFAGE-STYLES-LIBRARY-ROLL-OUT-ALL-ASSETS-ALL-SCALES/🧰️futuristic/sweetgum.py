"""🌿 A pointed sweetgum carries staggered angular leaf sprays and one sharply lobed autumn star."""
from plant_studio import Plant
s=Plant("sweetgum","sweetgum-bark","sweetgum-leaf-shade")
s.cut("""
turn root-plate flare D |1 0 .53 .47 .26|1 0 .58 .53 .29|1 0 .65 .61 .34|1 0 .74 .72 .40
turn trunk stock H |1 -.14 .28 3.40 .20|1 -.19 .31 3.50 .23|1 -.26 .35 3.64 .27|1 -.36 .41 3.83 .32
turn leader-1 trunk-line L |1 -.16 .21 3.55 .17 7.12 .105|1 -.21 .24 3.65 .19 7.24 .13|1 -.28 .28 3.80 .22 7.41 .16|1 -.38 .33 3.99 .26 7.63 .20
turn leader-3 upper-line H |1 -.17 .13 3.69 .09|1 -.22 .15 3.81 .11|1 -.29 .18 3.97 .14|1 -.39 .22 4.18 .17
turn leader-4 terminal O |.86 -.22 .35 .90 .55 2.67 .31 3.98 .045|.89 -.28 .39 .87 .60 2.63 .35 3.98 .058|.92 -.36 .44 .83 .66 2.58 .40 3.98 .074|.96 -.47 .51 .77 .74 2.51 .47 4.01 .094
beam limb-1 right-limb L |0 4.67 0 .97 .17 .068 .105|-.05 4.78 0 1.01 .19 .080 .122|-.12 4.93 0 1.07 .22 .096 .144|-.22 5.13 0 1.15 .26 .117 .172
beam limb-2 left-limb H |0 4.09 0 2.14 .165 .062 .10|-.05 4.20 0 2.19 .186 .074 .117|-.12 4.35 0 2.26 .213 .090 .139|-.22 4.55 0 2.36 .249 .111 .167
sail fol-limb-1 east-star O |.09 1.87 1.20 5.08 3.11 5.61 3.39 5.17 4.03 5.84 5.17 5.71 4.83 6.29 5.02 6.65 4.07 6.58 3.31 6.88 3.37 6.31|.04 1.92 1.11 5.04 3.04 5.57 3.33 5.13 4.03 5.81 5.16 5.68 4.87 6.30 5.06 6.69 4.07 6.62 3.27 6.93 3.30 6.33|-.03 1.99 1.00 4.98 2.95 5.51 3.25 5.07 4.03 5.77 5.17 5.64 4.92 6.32 5.11 6.75 4.07 6.68 3.21 7 3.21 6.36|-.12 2.08 .85 4.90 2.83 5.43 3.14 4.99 4.03 5.71 5.16 5.59 4.99 6.35 5.14 6.83 4.07 6.76 3.13 7.09 3.09 6.40
crystal fol-limb-2 west-star V |-4.21 -.73 5.64 7.62 .46 3.3 .61 .15|-4.21 -.66 5.58 7.70 .39 3.37 .67 .17|-4.21 -.57 5.50 7.81 .30 3.46 .75 .20|-4.21 -.45 5.39 7.95 .18 3.58 .85 .23
crystal fol-limb-3 back-star O |-.47 2.25 6.32 8.53 -4.64 -.26 .67 .15|-.54 2.32 6.26 8.61 -4.64 -.19 .74 .17|-.63 2.41 6.18 8.72 -4.64 -.10 .83 .20|-.75 2.53 6.07 8.86 -4.63 .02 .94 .23
crystal fol-limb-4 front-star V |-.32 2.80 7.19 9.40 -.02 3.95 .68 .15|-.39 2.87 7.13 9.48 -.09 3.95 .75 .17|-.48 2.96 7.05 9.59 -.18 3.95 .84 .20|-.60 3.08 6.94 9.73 -.30 3.93 .95 .23
crystal fol-limb-5 middle-shadow V |-3.68 .34 8.12 11.49 -2.04 1.09 1.03 .16|-3.75 .41 8.06 11.57 -2.11 1.16 1.11 .18|-3.84 .50 7.98 11.68 -2.20 1.25 1.21 .21|-3.96 .62 7.87 11.82 -2.32 1.37 1.33 .24
crystal fol-limb-6 middle-sun O |-.27 3.35 9.04 12.22 -1.99 .93 .93 .16|-.34 3.42 8.98 12.30 -2.06 1 .99 .18|-.43 3.51 8.90 12.41 -2.15 1.09 1.08 .21|-.55 3.63 8.79 12.55 -2.27 1.21 1.20 .24
crystal fol-limb-9 upper-colour M@sweetgum-leaf-sun |-1.24 2.12 11.90 14.06 -1.11 1.56 .67 .16|-1.31 2.19 11.84 14.14 -1.18 1.63 .74 .18|-1.40 2.28 11.76 14.25 -1.27 1.72 .83 .21|-1.52 2.40 11.65 14.39 -1.39 1.84 .94 .24
crystal fol-limb-12 top-colour O |-1.16 1.25 13.86 16.56 -.90 1.32 .74 .16|-1.23 1.32 13.80 16.64 -.97 1.39 .80 .18|-1.32 1.41 13.72 16.75 -1.06 1.48 .88 .21|-1.44 1.53 13.61 16.89 -1.18 1.60 .98 .24
""")
s.finish(["A pointed sweetgum carries staggered angular leaf sprays and one sharply lobed autumn star.","Ein spitzer Amberbaum trägt versetzte kantige Laubgruppen und einen scharf gelappten Herbststern.","The long leader extends above short upper boughs and much wider low branches.","Der lange Leittrieb ragt über kurze obere Äste und wesentlich breitere untere Zweige hinaus."],[["Lobed low spray and coloured upper leaves.","Gelappter Untertrieb und farbiges oberes Laub.","Fruit spines.","Fruchtstacheln."],["An open stepped crown surrounds the central leader.","Eine offene gestufte Krone umgibt den Leittrieb.","Bark fissures.","Borkenrisse."],["Low sprays separate in all four directions.","Untere Triebe trennen sich in vier Richtungen.","Small leaf gaps.","Kleine Blattlücken."],["The long pointed axis and broad base define the tree.","Die lange spitze Achse und breite Basis bestimmen den Baum.","Fine star veins.","Feine Sternadern."]])
