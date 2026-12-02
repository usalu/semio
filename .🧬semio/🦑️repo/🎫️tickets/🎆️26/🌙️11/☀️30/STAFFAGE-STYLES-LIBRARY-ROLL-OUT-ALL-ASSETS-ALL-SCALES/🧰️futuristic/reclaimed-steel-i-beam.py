"""🧊 Long section on sliding saddles"""
from plant_studio import Plant
s=Plant("reclaimed-steel-i-beam","steel-rusted","softwood-weathered","🧱️components")
s.cut("""
crystal beam foot D|0 6 .10 .113 -.053 .053 .006 .12|0 6 .10 .119 -.053 .053 .006 .12|0 6 .10 .126 -.053 .053 .006 .12|0 6 .10 .136 -.053 .053 .006 .12
crystal beam crown L|0 6 .327 .34 -.053 .053 .006 .12|0 6 .322 .34 -.053 .053 .006 .12|0 6 .314 .34 -.053 .053 .006 .12|0 6 .303 .34 -.053 .053 .006 .12
crystal beam web H|.01 5.99 .111 .328 -.006 .006 .009 .14|.01 5.99 .111 .328 -.009 .009 .009 .14|.01 5.99 .111 .328 -.014 .014 .009 .14|.01 5.99 .111 .328 -.021 .021 .009 .14
crystal cleat shear C@steel-rusted|5.93 6.008 .14 .30 -.084 .084 .018 .19|5.93 6.008 .14 .30 -.084 .084 .018 .19|5.93 6.008 .14 .30 -.084 .084 .018 .19|5.93 6.008 .14 .30 -.084 .084 .018 .19
crystal bearer-a a D@softwood-weathered|1.20 1.30 0 .1 -.30 .30 .014 .13|1.20 1.30 0 .1 -.30 .30 .014 .13|1.20 1.30 0 .1 -.30 .30 .014 .13|1.20 1.30 0 .1 -.30 .30 .014 .13
crystal bearer-b b H@softwood-weathered|4.70 4.80 0 .1 -.30 .30 .014 .13|4.70 4.80 0 .1 -.30 .30 .014 .13|4.70 4.80 0 .1 -.30 .30 .014 .13|4.70 4.80 0 .1 -.30 .30 .014 .13
crystal beam inspection M@steel-rusted|.24 .52 .232 .246 -.011 .011 .004 .14|.24 .52 .232 .246 -.011 .011 .004 .14|.24 .52 .232 .246 -.011 .011 .004 .14|-
""")
s.finish(["Long section on sliding saddles","Langträger auf Gleitsätteln","A luminous shear cleat caps the narrow web","Eine leuchtende Lasche schließt den schmalen Steg ab"],[["Cut edges and recessed lights","Schnittkanten und Lichtfugen","Surface wear","Gebrauchsspuren"],["Grouped inset strips","Gebündelte Lichtstreifen","Small fasteners","Kleine Beschläge"],["Structural planes and principal joints","Tragflächen und Hauptfugen","Minor seams","Nebenfugen"],["Silhouette with primary light band","Silhouette mit Leitlicht","Secondary lights and joints","Nebenlichter und Fugen"]])
