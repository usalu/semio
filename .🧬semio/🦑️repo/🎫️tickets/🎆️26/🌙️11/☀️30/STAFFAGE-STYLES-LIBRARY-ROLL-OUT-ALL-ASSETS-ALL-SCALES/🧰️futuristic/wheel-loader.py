"""🧊 Articulated loader with a broad cutting bucket"""
from plant_studio import Plant
s=Plant("wheel-loader","paint-steel","chrome","🏗️machinery")
s.cut("""
crystal rear-frame tail D|-3.82 -.20 .49 1.71 -1.32 1.32 .33 .14|-3.82 -.20 .49 1.71 -1.32 1.32 .36 .14|-3.82 -.20 .49 1.71 -1.32 1.32 .40 .14|-3.82 -.20 .49 1.71 -1.32 1.32 .44 .14
crystal rear-frame bonnet H|-3.56 -1.76 1.41 2.20 -1.15 1.15 .24 .14|-3.56 -1.76 1.41 2.20 -1.15 1.15 .24 .14|-3.56 -1.76 1.41 2.20 -1.15 1.15 .24 .14|-3.56 -1.76 1.41 2.20 -1.15 1.15 .24 .14
crystal rear-frame cab V@glass|-1.85 -.34 1.63 3.45 -.86 .86 .23 .16|-1.85 -.34 1.63 3.45 -.86 .86 .23 .16|-1.85 -.34 1.63 3.45 -.86 .86 .23 .16|-1.85 -.34 1.63 3.45 -.86 .86 .23 .16
crystal front-frame nose H|-.13 2.30 .45 1.50 -1.00 1.00 .21 .15|-.13 2.30 .45 1.50 -1.00 1.00 .21 .15|-.13 2.30 .45 1.50 -1.00 1.00 .21 .15|-.13 2.30 .45 1.50 -1.00 1.00 .21 .15
crystal front-frame anchor L|.65 1.41 1.20 2.50 -.72 .72 .14 .14|.65 1.41 1.20 2.50 -.72 .72 .14 .14|.65 1.41 1.20 2.50 -.72 .72 .14 .14|.65 1.41 1.20 2.50 -.72 .72 .14 .14
beam lift-arm boom-near L|-.13 2.82 .55 .55 .15 .14 .15|-.13 2.82 .55 .55 .15 .14 .15|-.13 2.82 .55 .55 .15 .14 .15|-.13 2.82 .55 .55 .15 .14 .15
beam lift-arm boom-far H|-.13 2.82 -.55 -.55 .15 .14 .15|-.13 2.82 -.55 -.55 .15 .14 .15|-.13 2.82 -.55 -.55 .15 .14 .15|-.13 2.82 -.55 -.55 .15 .14 .15
sail bucket cutting D@wear-steel|-1.475 1.475 2.831 .95 3.02 .60 3.29 .529 3.62 .68 4.599 1.66 4.55 1.738 3.61 .96 3.28 1.23 3.04 1.28|-1.475 1.475 2.831 .95 3.02 .60 3.29 .529 3.62 .68 4.599 1.66 4.55 1.738 3.61 .96 3.28 1.23 3.04 1.28|-1.475 1.475 2.831 .95 3.02 .60 3.29 .529 3.62 .68 4.599 1.66 4.55 1.738 3.61 .96 3.28 1.23 3.04 1.28|-1.475 1.475 2.831 .95 3.02 .60 3.29 .529 3.62 .68 4.599 1.66 4.55 1.738 3.61 .96 3.28 1.23 3.04 1.28
turn tilt-lever bellcrank H|1 -.58 .105 .92 .10|1 -.58 .105 .92 .10|1 -.58 .105 .92 .10|1 -.58 .105 .92 .10
turn tilt-link link C|1 -.02 .07 1 .07|1 -.02 .07 1 .07|1 -.02 .07 1 .07|1 -.02 .07 1 .07
turn lift-cyl ram D|1 0 .107 1.4 .107|1 0 .107 1.4 .107|1 0 .107 1.4 .107|1 0 .107 1.4 .107
turn lift-rod rod C|1 -.43 .055 .31 .055|1 -.43 .055 .31 .055|1 -.43 .055 .31 .055|1 -.43 .055 .31 .055
turn tilt-cyl tilt D|1 0 .111 1.63 .111|1 0 .111 1.63 .111|1 0 .111 1.63 .111|1 0 .111 1.63 .111
turn tilt-rod piston C|1 -.67 .055 1.03 .055|1 -.67 .055 1.03 .055|1 -.67 .055 1.03 .055|1 -.67 .055 1.03 .055
rim wheel-r wheel-rl D@rubber|.82 1.385 .807 .31 16|.82 1.385 .807 .30 12|.82 1.385 .807 .28 12|.82 1.385 .807 .26 8
rim wheel-r wheel-rr D@rubber|-1.385 -.82 .807 .31 16|-1.385 -.82 .807 .30 12|-1.385 -.82 .807 .28 12|-1.385 -.82 .807 .26 8
rim wheel-f wheel-fl D@rubber|.82 1.385 .807 .31 16|.82 1.385 .807 .30 12|.82 1.385 .807 .28 12|.82 1.385 .807 .26 8
rim wheel-f wheel-fr D@rubber|-1.385 -.82 .807 .31 16|-1.385 -.82 .807 .30 12|-1.385 -.82 .807 .28 12|-1.385 -.82 .807 .26 8
""")
s.finish(["Articulated loader with a broad cutting bucket","Knicklader mit breiter Schaufelschneide","Twin arms pivot ahead of an enclosed high cab","Zwei Hubarme schwenken vor der hohen geschlossenen Kabine"],[["Cut edges and recessed lights","Schnittkanten und Lichtfugen","Surface wear","Gebrauchsspuren"],["Grouped inset strips","Gebündelte Lichtstreifen","Small fasteners","Kleine Beschläge"],["Structural planes and principal joints","Tragflächen und Hauptfugen","Minor seams","Nebenfugen"],["Silhouette with primary light band","Silhouette mit Leitlicht","Secondary lights and joints","Nebenlichter und Fugen"]])
