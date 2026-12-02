"""🧊 Stone step stack under a signal clamp"""
from plant_studio import Plant
s=Plant("reclaimed-stone-steps","granite","clamp-steel","🧱️components")
s.cut("""
crystal bearers rest-front D@softwood|-.05 1.25 0 .1 -.45 -.31 .023 .15|-.05 1.25 0 .1 -.45 -.31 .023 .15|-.05 1.25 0 .1 -.45 -.31 .023 .15|-.05 1.25 0 .1 -.45 -.31 .023 .15
crystal bearers rest-back D@softwood|-.05 1.25 0 .1 .31 .45 .023 .15|-.05 1.25 0 .1 .31 .45 .023 .15|-.05 1.25 0 .1 .31 .45 .023 .15|-.05 1.25 0 .1 .31 .45 .023 .15
crystal battens crossbar L@softwood|.28 .37 .25 .33 -.60 .60 .018 .11|.28 .37 .25 .33 -.60 .60 .018 .11|.28 .37 .25 .33 -.60 .60 .018 .11|.28 .37 .25 .33 -.60 .60 .018 .11
crystal battens crossbar-two L@softwood|.97 1.06 .25 .33 -.60 .60 .018 .11|.97 1.06 .25 .33 -.60 .60 .018 .11|.97 1.06 .25 .33 -.60 .60 .018 .11|.97 1.06 .25 .33 -.60 .60 .018 .11
crystal step-1 one L|0 .35 .10 .25 -.62 .60 .026 .10|0 .35 .10 .25 -.62 .60 .035 .10|0 .35 .10 .25 -.62 .60 .044 .10|0 .35 .10 .25 -.62 .60 .055 .10
crystal step-2 two H|.40 .75 .10 .25 -.62 .60 .03 .12|.40 .75 .10 .25 -.62 .60 .036 .12|.40 .75 .10 .25 -.62 .60 .045 .12|.40 .75 .10 .25 -.62 .60 .055 .12
crystal step-3 three L|.80 1.15 .10 .25 -.62 .60 .027 .11|.80 1.15 .10 .25 -.62 .60 .036 .11|.80 1.15 .10 .25 -.62 .60 .046 .11|.80 1.15 .10 .25 -.62 .60 .054 .11
crystal step-4 four D|-.045 1.175 .33 .48 -.60 -.25 .035 .12|-.045 1.175 .33 .48 -.60 -.25 .04 .12|-.045 1.175 .33 .48 -.60 -.25 .05 .12|-.045 1.175 .33 .48 -.60 -.25 .06 .12
crystal step-5 five H|-.025 1.195 .33 .48 .25 .60 .032 .12|-.025 1.195 .33 .48 .25 .60 .04 .12|-.025 1.195 .33 .48 .25 .60 .05 .12|-.025 1.195 .33 .48 .25 .60 .06 .12
crystal clamp jaw O|.5 .65 .375 .56 .21 .645 .032 .12|.5 .65 .375 .56 .21 .65 .032 .12|.5 .65 .375 .56 .21 .66 .032 .12|.5 .65 .375 .56 .21 .67 .032 .12
sail clamp scissor C|.39 .455 .5 .51 .635 .51 .61 .73 .645 1.045 .594 1.212 .54 1.207 .515 1.05 .56 .74|.39 .455 .5 .51 .635 .51 .61 .73 .645 1.045 .594 1.212 .54 1.207 .515 1.05 .56 .74|.39 .455 .5 .51 .635 .51 .61 .73 .645 1.045 .594 1.212 .54 1.207 .515 1.05 .56 .74|.39 .455 .5 .51 .635 .51 .61 .73 .645 1.045 .594 1.212 .54 1.207 .515 1.05 .56 .74
sail foundation plinth D@foundation-concrete|-.6 .60 1.9 0 3.10 0 3.1 .60 2.82 .60 2.82 .45 2.52 .45 2.52 .30 2.21 .30 2.21 .15 1.90 .15|-.6 .60 1.9 0 3.10 0 3.1 .60 2.82 .60 2.82 .45 2.52 .45 2.52 .30 2.21 .30 2.21 .15 1.90 .15|-.6 .60 1.9 0 3.10 0 3.1 .60 2.82 .60 2.82 .45 2.52 .45 2.52 .30 2.21 .30 2.21 .15 1.90 .15|-.6 .60 1.9 0 3.10 0 3.1 .60 2.82 .60 2.82 .45 2.52 .45 2.52 .30 2.21 .30 2.21 .15 1.90 .15
""")
s.finish(["Stone step stack under a signal clamp","Blockstufenstapel unter einer Signalzange","Five crossed stone blocks face a stepped footing","Fünf gekreuzte Steinblöcke stehen vor einem Stufenfundament"],[["Cut edges and recessed lights","Schnittkanten und Lichtfugen","Surface wear","Gebrauchsspuren"],["Grouped inset strips","Gebündelte Lichtstreifen","Small fasteners","Kleine Beschläge"],["Structural planes and principal joints","Tragflächen und Hauptfugen","Minor seams","Nebenfugen"],["Silhouette with primary light band","Silhouette mit Leitlicht","Secondary lights and joints","Nebenlichter und Fugen"]])
