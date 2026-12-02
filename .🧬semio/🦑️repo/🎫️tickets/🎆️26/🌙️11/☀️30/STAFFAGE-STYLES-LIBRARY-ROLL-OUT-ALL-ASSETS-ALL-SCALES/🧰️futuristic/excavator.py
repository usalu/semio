"""🧊 Crawler excavator with traced hydraulic pistons"""
from plant_studio import Plant
s=Plant("excavator","paint-steel","chrome","🏗️machinery")
s.cut("""
crystal undercarriage left-track D@track-steel|-2.23 2.23 -.005 .89 .79 1.49 .29 .16|-2.23 2.23 -.005 .89 .79 1.49 .32 .16|-2.23 2.23 -.005 .89 .79 1.49 .35 .16|-2.23 2.23 -.005 .89 .79 1.49 .40 .16
crystal undercarriage right-track D@track-steel|-2.23 2.23 -.005 .89 -1.49 -.79 .29 .16|-2.23 2.23 -.005 .89 -1.49 -.79 .32 .16|-2.23 2.23 -.005 .89 -1.49 -.79 .35 .16|-2.23 2.23 -.005 .89 -1.49 -.79 .40 .16
turn slew-ring turntable L|1 0 .66 .12 .66|1 0 .66 .12 .66|1 0 .66 .12 .66|1 0 .66 .12 .66
crystal upper house H|-2.26 1.44 1.06 2.12 -1.36 1.47 .24 .14|-2.26 1.44 1.06 2.12 -1.36 1.47 .24 .14|-2.26 1.44 1.06 2.12 -1.36 1.47 .24 .14|-2.26 1.44 1.06 2.12 -1.36 1.47 .24 .14
crystal upper cab V@glass|-.35 1.31 1.84 3.05 .37 1.48 .19 .16|-.35 1.31 1.84 3.05 .37 1.48 .19 .16|-.35 1.31 1.84 3.05 .37 1.48 .19 .16|-.35 1.31 1.84 3.05 .37 1.48 .19 .16
crystal counterweight ballast D|-2.83 -2.2 1.06 2.25 -1.37 1.37 .20 .17|-2.83 -2.2 1.06 2.25 -1.37 1.37 .20 .17|-2.83 -2.2 1.06 2.25 -1.37 1.37 .20 .17|-2.83 -2.2 1.06 2.25 -1.37 1.37 .20 .17
sail boom knuckle H|-.50 .38 -.05 1.79 .31 1.72 2.64 3.30 5.70 3.67 5.63 4.06 2.51 3.91|-.50 .38 -.05 1.79 .31 1.72 2.64 3.30 5.70 3.67 5.63 4.06 2.51 3.91|-.50 .38 -.05 1.79 .31 1.72 2.64 3.30 5.70 3.67 5.63 4.06 2.51 3.91|-.50 .38 -.05 1.79 .31 1.72 2.64 3.30 5.70 3.67 5.63 4.06 2.51 3.91
sail stick dipper L|-.33 .17 5.31 4.03 5.56 4.84 5.93 4.64 6.17 .97 5.86 .89|-.33 .17 5.31 4.03 5.56 4.84 5.93 4.64 6.17 .97 5.86 .89|-.33 .17 5.31 4.03 5.56 4.84 5.93 4.64 6.17 .97 5.86 .89|-.33 .17 5.31 4.03 5.56 4.84 5.93 4.64 6.17 .97 5.86 .89
sail bucket scoop D@wear-steel|-.68 .52 5.275 -.259 5.75 -.214 6.50 .22 6.61 .95 6.17 1.16 5.93 .63 5.65 .06|-.68 .52 5.275 -.259 5.75 -.214 6.50 .22 6.61 .95 6.17 1.16 5.93 .63 5.65 .06|-.68 .52 5.275 -.259 5.75 -.214 6.50 .22 6.61 .95 6.17 1.16 5.93 .63 5.65 .06|-.68 .52 5.275 -.259 5.75 -.214 6.50 .22 6.61 .95 6.17 1.16 5.93 .63 5.65 .06
turn boom-cyl boom-ram L|1 0 .105 1.58 .105|1 0 .105 1.58 .105|1 0 .105 1.58 .105|1 0 .105 1.58 .105
turn boom-rod boom-piston C|1 0 .064 1.82 .064|1 0 .064 1.82 .064|1 0 .064 1.82 .064|1 0 .064 1.82 .064
turn stick-cyl stick-ram H|1 0 .094 1.95 .094|1 0 .094 1.95 .094|1 0 .094 1.95 .094|1 0 .094 1.95 .094
turn stick-rod stick-piston C|1 0 .052 2.11 .052|1 0 .052 2.11 .052|1 0 .052 2.11 .052|1 0 .052 2.11 .052
turn bucket-cyl bucket-ram H|1 0 .082 1.48 .082|1 0 .082 1.48 .082|1 0 .082 1.48 .082|1 0 .082 1.48 .082
turn bucket-rod bucket-piston C|1 0 .051 1.64 .051|1 0 .051 1.64 .051|1 0 .051 1.64 .051|1 0 .051 1.64 .051
turn idler-link coupler L|1 0 .073 .66 .068|1 0 .073 .66 .068|1 0 .073 .66 .068|1 0 .073 .66 .068
turn bucket-link link L|1 -.02 .068 .73 .069|1 -.02 .068 .73 .069|1 -.02 .068 .73 .069|1 -.02 .068 .73 .069
""")
s.finish(["Crawler excavator with traced hydraulic pistons","Raupenbagger mit leuchtenden Kolben","The dogleg boom and descending stick put the bucket beyond the cab","Knickausleger und fallender Stiel führen den Löffel vor die Kabine"],[["Cut edges and recessed lights","Schnittkanten und Lichtfugen","Surface wear","Gebrauchsspuren"],["Grouped inset strips","Gebündelte Lichtstreifen","Small fasteners","Kleine Beschläge"],["Structural planes and principal joints","Tragflächen und Hauptfugen","Minor seams","Nebenfugen"],["Silhouette with primary light band","Silhouette mit Leitlicht","Secondary lights and joints","Nebenlichter und Fugen"]])
