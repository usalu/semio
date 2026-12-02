"""🧊 Compact fork truck with an illuminated lifting carriage"""
from plant_studio import Plant
s=Plant("forklift","paint","hydraulic","🏗️machinery")
s.cut("""
crystal chassis base H|-1.54 .29 .14 .71 -.60 .60 .13 .14|-1.54 .29 .14 .71 -.60 .60 .15 .14|-1.54 .29 .14 .71 -.60 .60 .17 .14|-1.54 .29 .14 .71 -.60 .60 .19 .14
crystal counterweight tail D|-2.03 -1.38 .20 1.045 -.575 .575 .15 .15|-2.03 -1.38 .20 1.045 -.575 .575 .15 .15|-2.03 -1.38 .20 1.045 -.575 .575 .15 .15|-2.03 -1.38 .20 1.045 -.575 .575 .15 .15
crystal chassis seat D@interior|-1.30 -.75 .72 1.19 -.30 .30 .08 .15|-1.30 -.75 .72 1.19 -.30 .30 .08 .15|-1.30 -.75 .72 1.19 -.30 .30 .08 .15|-1.30 -.75 .72 1.19 -.30 .30 .08 .15
crystal chassis roof L|-1.49 -.15 2.19 2.325 -.57 .57 .06 .14|-1.49 -.15 2.19 2.325 -.57 .57 .06 .14|-1.49 -.15 2.19 2.325 -.57 .57 .06 .14|-1.49 -.15 2.19 2.325 -.57 .57 .06 .14
sail chassis back-post H|-.51 -.44 -1.49 .82 -1.40 .80 -1.20 2.24 -1.28 2.24|-.51 -.44 -1.49 .82 -1.40 .80 -1.20 2.24 -1.28 2.24|-.51 -.44 -1.49 .82 -1.40 .80 -1.20 2.24 -1.28 2.24|-.51 -.44 -1.49 .82 -1.40 .80 -1.20 2.24 -1.28 2.24
sail chassis front-post H|.44 .51 -.41 .71 -.33 .70 -.20 2.24 -.28 2.24|.44 .51 -.41 .71 -.33 .70 -.20 2.24 -.28 2.24|.44 .51 -.41 .71 -.33 .70 -.20 2.24 -.28 2.24|.44 .51 -.41 .71 -.33 .70 -.20 2.24 -.28 2.24
crystal mast-outer left-outer H|.034 .245 .12 2.165 -.445 -.36 .028 .13|.034 .245 .12 2.165 -.445 -.36 .028 .13|.034 .245 .12 2.165 -.445 -.36 .028 .13|.034 .245 .12 2.165 -.445 -.36 .028 .13
crystal mast-outer right-outer H|.034 .245 .12 2.165 .36 .445 .028 .13|.034 .245 .12 2.165 .36 .445 .028 .13|.034 .245 .12 2.165 .36 .445 .028 .13|.034 .245 .12 2.165 .36 .445 .028 .13
crystal mast-inner inner L|.105 .29 .16 2.225 -.331 -.275 .022 .13|.105 .29 .16 2.225 -.331 -.275 .022 .13|.105 .29 .16 2.225 -.331 -.275 .022 .13|.105 .29 .16 2.225 -.331 -.275 .022 .13
crystal mast-inner inner-right L|.105 .29 .16 2.225 .275 .331 .022 .13|.105 .29 .16 2.225 .275 .331 .022 .13|.105 .29 .16 2.225 .275 .331 .022 .13|.105 .29 .16 2.225 .275 .331 .022 .13
crystal carriage cross C|.153 .385 .18 .63 -.56 .56 .04 .13|.153 .385 .18 .63 -.56 .56 .04 .13|.153 .385 .18 .63 -.56 .56 .04 .13|.153 .385 .18 .63 -.56 .56 .04 .13
crystal forks left-tine L|.318 1.575 .02 .099 -.246 -.15 .024 .13|.318 1.575 .02 .099 -.246 -.15 .024 .13|.318 1.575 .02 .099 -.246 -.15 .024 .13|.318 1.575 .02 .099 -.246 -.15 .024 .13
crystal forks right-tine L|.318 1.575 .02 .099 .15 .246 .024 .13|.318 1.575 .02 .099 .15 .246 .024 .13|.318 1.575 .02 .099 .15 .246 .024 .13|.318 1.575 .02 .099 .15 .246 .024 .13
crystal pallet load H@goods|.43 1.63 .12 1.047 -.40 .40 .08 .12|.43 1.63 .12 1.047 -.40 .40 .08 .12|.43 1.63 .12 1.047 -.40 .40 .08 .12|.43 1.63 .12 1.047 -.40 .40 .08 .12
crystal pallet slats D@wood|.43 1.63 0 .12 -.40 .40 .028 .14|.43 1.63 0 .12 -.40 .40 .028 .14|.43 1.63 0 .12 -.40 .40 .028 .14|.43 1.63 0 .12 -.40 .40 .028 .14
rim wheel-f front-l D@rubber|.405 .60 .296 .113 12|.405 .60 .296 .113 12|.405 .60 .296 .113 10|.405 .60 .296 .113 8
rim wheel-f front-r D@rubber|-.60 -.405 .296 .113 12|-.60 -.405 .296 .113 12|-.60 -.405 .296 .113 10|-.60 -.405 .296 .113 8
rim wheel-r back-l D@rubber|.385 .56 .228 .09 12|.385 .56 .228 .09 12|.385 .56 .228 .09 10|.385 .56 .228 .09 8
rim wheel-r back-r D@rubber|-.56 -.385 .228 .09 12|-.56 -.385 .228 .09 12|-.56 -.385 .228 .09 10|-.56 -.385 .228 .09 8
""")
s.finish(["Compact fork truck with an illuminated lifting carriage","Kompaktstapler mit leuchtendem Hubschlitten","A short counterweight balances two long forward tines","Ein kurzes Gegengewicht hält zwei lange Frontzinken im Gleichgewicht"],[["Cut edges and recessed lights","Schnittkanten und Lichtfugen","Surface wear","Gebrauchsspuren"],["Grouped inset strips","Gebündelte Lichtstreifen","Small fasteners","Kleine Beschläge"],["Structural planes and principal joints","Tragflächen und Hauptfugen","Minor seams","Nebenfugen"],["Silhouette with primary light band","Silhouette mit Leitlicht","Secondary lights and joints","Nebenlichter und Fugen"]])
