"""🧊 Salvaged truss with luminous lifting bridle"""
from plant_studio import Plant
s=Plant("reclaimed-timber-roof-truss","softwood-weathered","chain-steel","🧱️components")
s.cut("""
crystal truss tie H|0 9.4 .11 .31 -.066 .066 .047 .12|0 9.4 .11 .31 -.066 .066 .06 .12|0 9.4 .11 .31 -.066 .066 .07 .12|0 9.4 .11 .31 -.066 .066 .085 .12
beam top-chord-l left L|.09 5.05 0 0 .067 .079 .086|.09 5.05 0 0 .067 .079 .09|.09 5.05 0 0 .067 .079 .1|.09 5.05 0 0 .067 .079 .12
beam top-chord-r right H|.09 5.05 0 0 .067 .079 .086|.09 5.05 0 0 .067 .079 .09|.09 5.05 0 0 .067 .079 .1|.09 5.05 0 0 .067 .079 .12
beam web-bf bar-one D|.05 1.28 0 0 .042 .046 .056|.05 1.28 0 0 .042 .046 .065|.05 1.28 0 0 .042 .046 .074|.05 1.28 0 0 .042 .046 .084
beam web-fc bar-two H|.05 2.61 0 0 .043 .047 .055|.05 2.61 0 0 .043 .047 .066|.05 2.61 0 0 .043 .047 .075|.05 2.61 0 0 .043 .047 .083
beam web-gc bar-three H|.05 2.61 0 0 .043 .047 .055|.05 2.61 0 0 .043 .047 .066|.05 2.61 0 0 .043 .047 .075|.05 2.61 0 0 .043 .047 .083
beam web-gd bar-four D|.05 1.28 0 0 .042 .046 .056|.05 1.28 0 0 .042 .046 .065|.05 1.28 0 0 .042 .046 .074|.05 1.28 0 0 .042 .046 .084
crystal trestle-l sled-l D|1.94 2.06 0 .175 -.75 .75 .03 .13|1.94 2.06 0 .175 -.75 .75 .03 .13|1.94 2.06 0 .175 -.75 .75 .03 .13|1.94 2.06 0 .175 -.75 .75 .03 .13
crystal trestle-r sled-r D|7.34 7.46 0 .175 -.75 .75 .03 .13|7.34 7.46 0 .175 -.75 .75 .03 .13|7.34 7.46 0 .175 -.75 .75 .03 .13|7.34 7.46 0 .175 -.75 .75 .03 .13
crystal trestle-l fork-l L|1.94 2.06 .16 1.16 .084 .164 .022 .14|1.94 2.06 .16 1.16 .084 .164 .022 .14|1.94 2.06 .16 1.16 .084 .164 .022 .14|1.94 2.06 .16 1.16 .084 .164 .022 .14
crystal trestle-r fork-r L|7.34 7.46 .16 1.16 -.164 -.084 .022 .14|7.34 7.46 .16 1.16 -.164 -.084 .022 .14|7.34 7.46 .16 1.16 -.164 -.084 .022 .14|7.34 7.46 .16 1.16 -.164 -.084 .022 .14
turn chain-l chain-left C|1 0 .014 2.247 .012|1 0 .018 2.247 .012|1 0 .024 2.247 .012|1 0 .031 2.247 .012
turn chain-r chain-right O|1 0 .014 2.247 .012|1 0 .018 2.247 .012|1 0 .024 2.247 .012|1 0 .031 2.247 .012
turn master-link shackle M|1 0 .022 .12 .022|1 0 .026 .12 .022|1 0 .031 .12 .022|-
""")
s.finish(["Salvaged truss with luminous lifting bridle","Bergungsbinder mit leuchtendem Hubgeschirr","The kingless triangulated opening rests on two forked stillages","Das offene Dreieckfachwerk steht auf zwei Gabelböcken"],[["Cut edges and recessed lights","Schnittkanten und Lichtfugen","Surface wear","Gebrauchsspuren"],["Grouped inset strips","Gebündelte Lichtstreifen","Small fasteners","Kleine Beschläge"],["Structural planes and principal joints","Tragflächen und Hauptfugen","Minor seams","Nebenfugen"],["Silhouette with primary light band","Silhouette mit Leitlicht","Secondary lights and joints","Nebenlichter und Fugen"]])
