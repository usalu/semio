"""🌿 Two pendant berry lights hang beneath the feathery crown of a slender rowan."""
from plant_studio import Plant
s=Plant("rowan","rowan-bark","rowan-leaf-sun")
s.cut("""
turn root-plate flare D |1 0 .31 .17 .23 .47 .15|1 0 .33 .20 .25 .50 .17|1 0 .37 .24 .28 .55 .20|1 0 .42 .29 .32 .61 .24
turn trunk stock L |1 -.06 .16 2.26 .12|1 -.10 .18 2.32 .14|1 -.15 .21 2.40 .17|1 -.22 .25 2.51 .20
turn leader main-stem H |1 -.14 .13 3.74 .073|1 -.18 .15 3.81 .087|1 -.24 .18 3.90 .105|1 -.31 .22 4.02 .129
beam limb-1 right-fork H |0 3.23 0 .92 .12 .056 .086|-.04 3.29 0 .94 .14 .068 .10|-.10 3.37 0 .97 .17 .085 .12|-.17 3.48 0 1.01 .20 .11 .15
beam limb-2 left-fork L |0 3.03 0 .92 .12 .052 .08|-.04 3.09 0 .94 .14 .065 .094|-.10 3.17 0 .97 .17 .083 .115|-.17 3.28 0 1.01 .20 .106 .14
crystal fol-1 right-spray O |.24 3.10 2.96 6.43 -1.26 2.06 .86 .14|.18 3.10 2.91 6.49 -1.32 2.12 .92 .17|.10 3.11 2.84 6.57 -1.40 2.20 1.00 .20|0 3.12 2.75 6.67 -1.50 2.30 1.10 .23
crystal fol-2 left-spray V |-3.10 -.24 2.92 6.39 -1.41 2.13 .82 .14|-3.10 -.18 2.87 6.45 -1.47 2.19 .89 .17|-3.11 -.10 2.80 6.53 -1.55 2.27 .97 .20|-3.12 0 2.71 6.63 -1.65 2.37 1.07 .23
crystal fol-3 back-spray O |-2.16 2.18 3.85 7.81 -2.91 -.44 1.0 .14|-2.22 2.24 3.80 7.87 -2.91 -.38 1.07 .17|-2.30 2.32 3.73 7.95 -2.92 -.30 1.16 .20|-2.40 2.42 3.64 8.05 -2.93 -.20 1.27 .23
crystal fol-4 forward-spray V |-1.93 2.42 4.22 7.89 .48 2.91 .93 .14|-1.99 2.48 4.17 7.95 .42 2.91 1.00 .17|-2.07 2.56 4.10 8.03 .34 2.92 1.08 .20|-2.17 2.66 4.01 8.13 .24 2.93 1.18 .23
crystal fol-7 upper-leaves O |-2.37 1.51 6.57 9.18 -.99 2.41 .83 .15|-2.43 1.57 6.52 9.24 -1.05 2.47 .90 .17|-2.51 1.65 6.45 9.32 -1.13 2.55 .98 .20|-2.61 1.75 6.36 9.42 -1.23 2.65 1.08 .23
crystal fol-top crest V |-1.62 1.63 8.49 10 -1.53 1.54 .51 .15|-1.68 1.69 8.44 10 -1.59 1.60 .57 .17|-1.76 1.77 8.37 10 -1.67 1.68 .64 .20|-1.86 1.87 8.28 10 -1.77 1.78 .73 .23
crystal fol-1 east-berries M@rowan-berry |1.85 2.54 3.02 3.62 1.78 2.33 .18 .14|1.81 2.58 2.98 3.66 1.74 2.37 .21 .17|1.75 2.64 2.92 3.72 1.68 2.43 .25 .20|1.67 2.72 2.84 3.80 1.60 2.51 .30 .23
crystal fol-2 west-berries M@rowan-berry |-2.57 -1.99 3.08 3.64 1.79 2.35 .17 .15|-2.61 -1.95 3.04 3.68 1.75 2.39 .20 .17|-2.67 -1.89 2.98 3.74 1.69 2.45 .24 .20|-
""")
s.finish(["Two pendant berry lights hang beneath the feathery crown of a slender rowan.","Zwei hängende Beerenlichter sitzen unter der federartigen Krone einer schlanken Eberesche.","A narrow stem and two low forks support a six-metre spread and a ten-metre tip.","Ein schlanker Stamm mit zwei niedrigen Gabeln trägt sechs Meter Spannweite und eine zehn Meter hohe Spitze."],[["Six leaf sprays and two berry clusters.","Sechs Blattschirme und zwei Beerendolden.","Individual leaflets.","Einzelne Fiederblättchen."],["A bright berry pair marks the lower branches.","Ein helles Beerenpaar markiert die unteren Äste.","Berry stalks.","Beerenstiele."],["Broad upper sprays above exposed forks.","Breite obere Schirme über freien Gabeln.","Small leaf gaps.","Kleine Blattlücken."],["Single berry marker beneath the crown.","Einzelne Beerenmarkierung unter der Krone.","Second berry cluster.","Zweite Beerendolde."]])
