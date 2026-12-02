"""🧊 Reclaimed column with coded hoist sling"""
from plant_studio import Plant
s=Plant("reclaimed-steel-column","steel-painted","polyester-sling","🧱️components")
s.cut("""
crystal base-plate heel D|0 .032 .06 .46 -.15 .15 .025 .12|0 .04 .06 .46 -.15 .15 .025 .12|0 .055 .06 .46 -.15 .15 .025 .12|0 .075 .06 .46 -.15 .15 .025 .12
crystal head-plate cap L|3.57 3.6 .14 .38 -.11 .11 .01 .15|3.56 3.6 .14 .38 -.11 .11 .01 .15|3.55 3.6 .14 .38 -.11 .11 .01 .15|3.53 3.6 .14 .38 -.11 .11 .01 .15
crystal column lower D|.032 3.58 .135 .16 -.125 .125 .014 .12|.032 3.58 .135 .165 -.125 .125 .014 .12|.032 3.58 .135 .17 -.125 .125 .014 .12|.032 3.58 .135 .18 -.125 .125 .014 .12
crystal column upper L|.032 3.58 .355 .385 -.125 .125 .014 .13|.032 3.58 .35 .385 -.125 .125 .014 .13|.032 3.58 .345 .385 -.125 .125 .014 .13|.032 3.58 .335 .385 -.125 .125 .014 .13
crystal column spine H|.032 3.58 .16 .36 -.011 .011 .018 .12|.032 3.58 .16 .36 -.016 .016 .018 .12|.032 3.58 .16 .36 -.024 .024 .018 .12|.032 3.58 .16 .36 -.036 .036 .018 .12
crystal bearer-a rest-a D@softwood-weathered|.62 .78 0 .16 -.5 .5 .024 .11|.62 .78 0 .16 -.5 .5 .024 .11|.62 .78 0 .16 -.5 .5 .024 .11|.62 .78 0 .16 -.5 .5 .024 .11
crystal bearer-b rest-b H@softwood-weathered|2.82 2.98 0 .16 -.5 .5 .024 .11|2.82 2.98 0 .16 -.5 .5 .024 .11|2.82 2.98 0 .16 -.5 .5 .024 .11|2.82 2.98 0 .16 -.5 .5 .024 .11
turn sling sling-mark C|1 -.01 .013 .9 .018 1 .01|1 -.01 .017 .9 .018 1 .01|1 -.01 .022 .9 .018 1 .01|1 -.01 .026 .9 .018 1 .01
crystal column balance M|1.62 1.76 .381 .429 -.13 .13 .016 .12|1.61 1.76 .381 .429 -.13 .13 .016 .12|1.60 1.76 .381 .429 -.13 .13 .016 .12|-
""")
s.finish(["Reclaimed column with coded hoist sling","Gebrauchte Stütze mit codierter Hebeschlinge","Twin flanges connect the anchor shoe and flush cap","Zwei Flansche verbinden Fußplatte und Kopfplatte"],[["Cut edges and recessed lights","Schnittkanten und Lichtfugen","Surface wear","Gebrauchsspuren"],["Grouped inset strips","Gebündelte Lichtstreifen","Small fasteners","Kleine Beschläge"],["Structural planes and principal joints","Tragflächen und Hauptfugen","Minor seams","Nebenfugen"],["Silhouette with primary light band","Silhouette mit Leitlicht","Secondary lights and joints","Nebenlichter und Fugen"]])
