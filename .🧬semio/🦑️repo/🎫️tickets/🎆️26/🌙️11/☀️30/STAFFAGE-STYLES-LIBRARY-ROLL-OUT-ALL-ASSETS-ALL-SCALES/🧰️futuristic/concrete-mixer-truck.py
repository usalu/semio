"""🧊 Mixer with a tilted luminous drum"""
from plant_studio import Plant
s=Plant("concrete-mixer-truck","paint-steel","drum-paint","🏗️machinery")
s.cut("""
crystal chassis ladder D|-4.5 4.50 .57 1.16 -1.02 1.02 .17 .12|-4.5 4.50 .57 1.16 -1.02 1.02 .20 .12|-4.5 4.50 .57 1.16 -1.02 1.02 .23 .12|-4.5 4.50 .57 1.16 -1.02 1.02 .27 .12
sail chassis cab H|-1.24 1.24 2.26 1.10 4.48 1.10 4.48 2.57 4.09 3.65 2.40 3.65 2.22 3.37|-1.24 1.24 2.26 1.10 4.48 1.10 4.48 2.57 4.09 3.65 2.40 3.65 2.22 3.37|-1.24 1.24 2.26 1.10 4.48 1.10 4.48 2.57 4.09 3.65 2.40 3.65 2.22 3.37|-1.24 1.24 2.26 1.10 4.48 1.10 4.48 2.57 4.09 3.65 2.40 3.65 2.22 3.37
sail chassis glass V@glass|-1.257 1.257 2.43 2.47 4.32 2.47 4.04 3.44 2.53 3.44|-1.257 1.257 2.43 2.47 4.32 2.47 4.04 3.44 2.53 3.44|-1.257 1.257 2.43 2.47 4.32 2.47 4.04 3.44 2.53 3.44|-1.257 1.257 2.43 2.47 4.32 2.47 4.04 3.44 2.53 3.44
crystal chassis bumper L|4.28 4.51 .55 1.02 -1.275 1.275 .083 .15|4.28 4.51 .55 1.02 -1.275 1.275 .083 .15|4.28 4.51 .55 1.02 -1.275 1.275 .083 .15|4.28 4.51 .55 1.02 -1.275 1.275 .083 .15
turn drum-spiral drum-vessel L|1 -.07 .42 .48 .90 1.58 1.153 2.49 1.14 4.18 .84 5.55 .40|1 -.07 .42 .48 .90 1.58 1.153 2.49 1.14 4.18 .84 5.55 .40|1 -.07 .42 .48 .90 1.58 1.153 2.49 1.14 4.18 .84 5.55 .40|1 -.07 .42 .48 .90 1.58 1.153 2.49 1.14 4.18 .84 5.55 .40
turn drum-spiral band C|1 1.73 1.155 1.87 1.15|1 1.73 1.155 1.94 1.15|1 1.73 1.155 2.01 1.15|1 1.73 1.155 2.08 1.15
turn drum mouth H|1 5.39 .38 5.66 .355|1 5.39 .38 5.66 .355|1 5.39 .38 5.66 .355|1 5.39 .38 5.66 .355
crystal chute-swivel pivot H|-4.19 -3.72 1.21 2.02 -.26 .26 .06 .14|-4.19 -3.72 1.21 2.02 -.26 .26 .06 .14|-4.19 -3.72 1.21 2.02 -.26 .26 .06 .14|-4.19 -3.72 1.21 2.02 -.26 .26 .06 .14
beam chute channel O|0 1.29 0 0 .28 .23 .07|0 1.29 0 0 .28 .23 .08|0 1.29 0 0 .28 .23 .09|0 1.29 0 0 .28 .23 .1
beam chute-ext extension L|-.072 .85 0 0 .24 .21 .055|-.072 .85 0 0 .24 .21 .055|-.072 .85 0 0 .24 .21 .055|-.072 .85 0 0 .24 .21 .055
rim wheel-1-l tire-1l D@rubber|-.18 .18 .52 .22 12|-.18 .18 .52 .21 12|-.18 .18 .52 .19 10|-.18 .18 .52 .16 8
rim wheel-1-r tire-1r D@rubber|-.18 .18 .52 .22 12|-.18 .18 .52 .21 12|-.18 .18 .52 .19 10|-.18 .18 .52 .16 8
rim wheel-2-l tire-2l D@rubber|-.18 .18 .52 .22 12|-.18 .18 .52 .21 12|-.18 .18 .52 .19 10|-.18 .18 .52 .16 8
rim wheel-2-r tire-2r D@rubber|-.18 .18 .52 .22 12|-.18 .18 .52 .21 12|-.18 .18 .52 .19 10|-.18 .18 .52 .16 8
rim wheel-3-l tire-3l D@rubber|-.30 .30 .52 .22 12|-.30 .30 .52 .21 12|-.30 .30 .52 .19 10|-.30 .30 .52 .16 8
rim wheel-3-r tire-3r D@rubber|-.30 .30 .52 .22 12|-.30 .30 .52 .21 12|-.30 .30 .52 .19 10|-.30 .30 .52 .16 8
rim wheel-4-l tire-4l D@rubber|-.30 .30 .52 .22 12|-.30 .30 .52 .21 12|-.30 .30 .52 .19 10|-.30 .30 .52 .16 8
rim wheel-4-r tire-4r D@rubber|-.30 .30 .52 .22 12|-.30 .30 .52 .21 12|-.30 .30 .52 .19 10|-.30 .30 .52 .16 8
""")
s.finish(["Mixer with a tilted luminous drum","Fahrmischer mit geneigter Leuchttrommel","Four axle pairs support a tapered vessel and rear chute","Vier Achspaare tragen die konische Trommel und Heckrutsche"],[["Cut edges and recessed lights","Schnittkanten und Lichtfugen","Surface wear","Gebrauchsspuren"],["Grouped inset strips","Gebündelte Lichtstreifen","Small fasteners","Kleine Beschläge"],["Structural planes and principal joints","Tragflächen und Hauptfugen","Minor seams","Nebenfugen"],["Silhouette with primary light band","Silhouette mit Leitlicht","Secondary lights and joints","Nebenlichter und Fugen"]])
