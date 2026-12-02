"""🧊 Walking-beam pump over a deep wellhead"""
from plant_studio import Plant
s=Plant("oil-pumpjack","painted-steel","chrome","🏗️machinery")
s.cut("""
crystal base pad D@concrete|-1.90 5.90 0 .30 -1.20 1.20 .09 .12|-1.90 5.90 0 .30 -1.20 1.20 .12 .12|-1.90 5.90 0 .30 -1.20 1.20 .16 .12|-1.90 5.90 0 .30 -1.20 1.20 .20 .12
crystal base wellhead D|-3.198 -2.80 -1.30 .72 -.26 .26 .075 .13|-3.198 -2.80 -1.30 .72 -.26 .26 .075 .13|-3.198 -2.80 -1.30 .72 -.26 .26 .075 .13|-3.198 -2.80 -1.30 .72 -.26 .26 .075 .13
crystal skid skid H|-1.6 5.60 .30 .59 -1 1 .075 .12|-1.6 5.60 .30 .59 -1 1 .075 .12|-1.6 5.60 .30 .59 -1 1 .075 .12|-1.6 5.60 .30 .59 -1 1 .075 .12
sail post derrick-a H|-.71 -.56 -1.77 .30 -1.42 .30 .16 4.35 -.11 4.48|-.71 -.56 -1.77 .30 -1.42 .30 .16 4.35 -.11 4.48|-.71 -.56 -1.77 .30 -1.42 .30 .16 4.35 -.11 4.48|-.71 -.56 -1.77 .30 -1.42 .30 .16 4.35 -.11 4.48
sail post derrick-b L|.56 .71 1.61 .3 1.28 .30 -.15 4.36 .11 4.48|.56 .71 1.61 .3 1.28 .30 -.15 4.36 .11 4.48|.56 .71 1.61 .3 1.28 .30 -.15 4.36 .11 4.48|.56 .71 1.61 .3 1.28 .30 -.15 4.36 .11 4.48
sail beam beam L|-.2 .2 -2.15 4.69 2.92 4.20 2.92 4.58 -2.06 5.23|-.2 .2 -2.15 4.69 2.92 4.20 2.92 4.58 -2.06 5.23|-.2 .2 -2.15 4.69 2.92 4.20 2.92 4.58 -2.06 5.23|-.2 .2 -2.15 4.69 2.92 4.20 2.92 4.58 -2.06 5.23
sail horsehead horse H|-.35 .35 -2.99 3.37 -2.70 3.49 -2.02 4.87 -2.21 5.42 -2.83 5.38 -3 4.45|-.35 .35 -2.99 3.37 -2.70 3.49 -2.02 4.87 -2.21 5.42 -2.83 5.38 -3 4.45|-.35 .35 -2.99 3.37 -2.70 3.49 -2.02 4.87 -2.21 5.42 -2.83 5.38 -3 4.45|-.35 .35 -2.99 3.37 -2.70 3.49 -2.02 4.87 -2.21 5.42 -2.83 5.38 -3 4.45
crystal rod rod C|-3.05 -2.95 -.035 3.365 -.063 .063 .019 .12|-3.05 -2.95 -.035 3.365 -.063 .063 .019 .12|-3.05 -2.95 -.035 3.365 -.063 .063 .019 .12|-3.05 -2.95 -.035 3.365 -.063 .063 .019 .12
crystal gearbox drive D|2 4.15 .55 2.349 -.91 .91 .23 .14|2 4.15 .55 2.349 -.91 .91 .23 .14|2 4.15 .55 2.349 -.91 .91 .23 .14|2 4.15 .55 2.349 -.91 .91 .23 .14
crystal motor motor L|4.58 5.22 .55 1.28 -.96 .26 .14 .14|4.58 5.22 .55 1.28 -.96 .26 .14 .14|4.58 5.22 .55 1.28 -.96 .26 .14 .14|4.58 5.22 .55 1.28 -.96 .26 .14 .14
crystal crank fly H|2.40 3.82 1.09 2.41 -.91 .91 .23 .16|2.40 3.82 1.09 2.41 -.91 .91 .23 .16|2.40 3.82 1.09 2.41 -.91 .91 .23 .16|2.40 3.82 1.09 2.41 -.91 .91 .23 .16
crystal pitman pitman C|2.56 2.84 1.61 4.50 .72 .91 .073 .13|2.56 2.84 1.61 4.50 .72 .91 .073 .13|2.56 2.84 1.61 4.50 .72 .91 .073 .13|2.56 2.84 1.61 4.50 .72 .91 .073 .13
crystal bridle-1 bridle C|-3.01 -2.99 3.17 3.52 -.24 .24 .006 .12|-3.01 -2.99 3.17 3.52 -.24 .24 .006 .12|-3.01 -2.99 3.17 3.52 -.24 .24 .006 .12|-3.01 -2.99 3.17 3.52 -.24 .24 .006 .12
""")
s.finish(["Walking-beam pump over a deep wellhead","Pferdekopfpumpe über tiefem Bohrkopf","The curved horsehead balances the pitman across an open A-frame","Der gekrümmte Pferdekopf balanciert das Pleuel über dem offenen Bock"],[["Cut edges and recessed lights","Schnittkanten und Lichtfugen","Surface wear","Gebrauchsspuren"],["Grouped inset strips","Gebündelte Lichtstreifen","Small fasteners","Kleine Beschläge"],["Structural planes and principal joints","Tragflächen und Hauptfugen","Minor seams","Nebenfugen"],["Silhouette with primary light band","Silhouette mit Leitlicht","Secondary lights and joints","Nebenlichter und Fugen"]])
