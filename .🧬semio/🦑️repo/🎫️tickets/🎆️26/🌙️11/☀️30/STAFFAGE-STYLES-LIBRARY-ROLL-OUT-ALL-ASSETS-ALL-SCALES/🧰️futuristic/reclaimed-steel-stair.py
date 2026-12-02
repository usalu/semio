"""🧊 Demountable stair with illuminated grab rail"""
from plant_studio import Plant
s=Plant("reclaimed-steel-stair","steel-stringer","handrail-yellow","🧱️components")
s.cut("""
crystal stringer-l near H|-.054 4.70 .09 .30 .38 .48 .056 .14|-.054 4.70 .09 .30 .37 .48 .056 .14|-.054 4.70 .09 .30 .36 .48 .056 .14|-.054 4.70 .09 .30 .35 .48 .056 .14
crystal stringer-r far D|-.054 4.70 .09 .30 -.48 -.38 .056 .14|-.054 4.70 .09 .30 -.48 -.37 .056 .14|-.054 4.70 .09 .30 -.48 -.36 .056 .14|-.054 4.70 .09 .30 -.48 -.35 .056 .14
crystal flight tread-lower L|.25 1.21 .205 .284 -.405 .405 .044 .12|.25 1.21 .205 .284 -.405 .405 .044 .12|.25 1.21 .205 .284 -.405 .405 .044 .12|.25 1.21 .205 .284 -.405 .405 .044 .12
crystal flight tread-middle H|1.36 2.38 .20 .282 -.405 .405 .05 .12|1.36 2.38 .20 .282 -.405 .405 .05 .12|1.36 2.38 .20 .282 -.405 .405 .05 .12|1.36 2.38 .20 .282 -.405 .405 .05 .12
crystal flight tread-upper L|2.54 3.57 .20 .284 -.405 .405 .05 .12|2.54 3.57 .20 .284 -.405 .405 .05 .12|2.54 3.57 .20 .284 -.405 .405 .05 .12|2.54 3.57 .20 .284 -.405 .405 .05 .12
crystal flight landing H|3.72 4.56 .205 .283 -.405 .405 .04 .13|3.72 4.56 .205 .283 -.405 .405 .04 .13|3.72 4.56 .205 .283 -.405 .405 .04 .13|3.72 4.56 .205 .283 -.405 .405 .04 .13
crystal bearer-low bearer-low D@bearer-softwood|.91 1.045 0 .11 -.55 .55 .02 .14|.91 1.045 0 .11 -.55 .55 .02 .14|.91 1.045 0 .11 -.55 .55 .02 .14|.91 1.045 0 .11 -.55 .55 .02 .14
crystal bearer-high bearer-high D@bearer-softwood|3.68 3.81 0 .11 -.55 .55 .02 .14|3.68 3.81 0 .11 -.55 .55 .02 .14|3.68 3.81 0 .11 -.55 .55 .02 .14|3.68 3.81 0 .11 -.55 .55 .02 .14
sail handrail hand-line C|.46 .51 .25 .34 .28 .29 2.18 1.05 4.898 1.07 4.86 1.122 2.15 1.122|.46 .51 .25 .34 .28 .29 2.18 1.05 4.898 1.07 4.86 1.122 2.15 1.122|.46 .51 .25 .34 .28 .29 2.18 1.05 4.898 1.07 4.86 1.122 2.15 1.122|.46 .51 .25 .34 .28 .29 2.18 1.05 4.898 1.07 4.86 1.122 2.15 1.122
crystal handrail stanchion L|2.13 2.2 .20 1.09 .456 .51 .014 .16|2.13 2.2 .20 1.09 .456 .51 .014 .16|2.13 2.2 .20 1.09 .456 .51 .014 .16|2.13 2.2 .20 1.09 .456 .51 .014 .16
crystal handrail post-end H|4.47 4.54 .2 1.1 .456 .51 .012 .13|4.47 4.54 .2 1.1 .456 .51 .012 .13|4.47 4.54 .2 1.1 .456 .51 .012 .13|4.47 4.54 .2 1.1 .456 .51 .012 .13
turn sling-lb near-lift M@chain-steel|1 0 .014 2.46 .014|1 0 .018 2.46 .014|1 0 .022 2.46 .014|1 0 .03 2.46 .014
turn sling-rb far-lift O@chain-steel|1 0 .013 2.47 .013|1 0 .017 2.47 .013|1 0 .021 2.47 .013|-
""")
s.finish(["Demountable stair with illuminated grab rail","Ausbaulauf mit leuchtendem Handlauf","Paired channels cradle tread plates over transport skids","Zwei Wangen halten Trittbleche über Transportkufen"],[["Cut edges and recessed lights","Schnittkanten und Lichtfugen","Surface wear","Gebrauchsspuren"],["Grouped inset strips","Gebündelte Lichtstreifen","Small fasteners","Kleine Beschläge"],["Structural planes and principal joints","Tragflächen und Hauptfugen","Minor seams","Nebenfugen"],["Silhouette with primary light band","Silhouette mit Leitlicht","Secondary lights and joints","Nebenlichter und Fugen"]])
